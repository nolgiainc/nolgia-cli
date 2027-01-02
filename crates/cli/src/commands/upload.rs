//! One local file to storage: the PUT between `POST /assets/uploads` and
//! `POST /assets/uploads/{id}/complete`.
//!
//! The file is read from disk as it goes, so its size never has to fit in
//! memory. A large file goes up in parts through a resumable session
//! (NOL-2669): after a dropped connection storage says what it already holds,
//! and only the rest is sent.
//!
//! The upload URL carries its own authorization. It is never printed, and the
//! API token is never sent to it.

use std::fs::File;
use std::io::{IsTerminal, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::{Response, StatusCode, header};

use super::dit::offload::human_bytes;

/// From this size on the CLI asks for a resumable session. The website uses
/// the same size.
pub(crate) const RESUMABLE_FROM_BYTES: u64 = 32 * 1024 * 1024;

/// What a stream reads from disk at a time.
const READ_BYTES: u64 = 1024 * 1024;

/// How the parts are sent, and how long the CLI keeps trying.
struct Parts {
    /// Storage wants a multiple of 256 KiB for every part but the last.
    part_bytes: u64,
    /// A part that takes longer counts as a dropped connection. What arrived
    /// of it stays.
    part_timeout: Duration,
    /// Tries in a row that bring nothing new before the CLI gives up.
    tries: u32,
    /// The wait before the first new try. It doubles up to `longest_pause`.
    first_pause: Duration,
    longest_pause: Duration,
}

impl Default for Parts {
    /// About nine minutes of trying without any progress.
    fn default() -> Self {
        Self {
            part_bytes: RESUMABLE_FROM_BYTES,
            part_timeout: Duration::from_secs(600),
            tries: 14,
            first_pause: Duration::from_secs(1),
            longest_pause: Duration::from_secs(60),
        }
    }
}

impl Parts {
    fn pause(&self, tries: u32) -> Duration {
        self.first_pause
            .saturating_mul(1 << tries.saturating_sub(1).min(16))
            .min(self.longest_pause)
    }
}

/// Where the bytes go, as the API answered.
pub(crate) struct Destination<'a> {
    pub url: &'a str,
    pub content_type: &'a str,
    pub resumable: bool,
}

/// Sends `size` bytes of `path`. `show_progress` is for a person who watches:
/// it writes to stderr, and only when that is a terminal.
pub(crate) async fn send_file(
    path: &Path,
    size: u64,
    to: Destination<'_>,
    show_progress: bool,
) -> Result<()> {
    // No redirects: storage's "308 Resume Incomplete" is an answer, not one.
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .context("preparing the upload")?;
    if to.resumable {
        let parts = Parts::default();
        let mut progress = Progress::new(path, size, show_progress);
        let sent = send_in_parts(&client, path, size, to.url, &parts, &mut progress).await;
        progress.finish();
        sent
    } else {
        send_at_once(&client, path, size, to).await
    }
}

/// The whole file in one PUT, for small files and for a storage that made no
/// session.
async fn send_at_once(
    client: &reqwest::Client,
    path: &Path,
    size: u64,
    to: Destination<'_>,
) -> Result<()> {
    let file = open(path)?;
    let chunks = futures_util::stream::unfold(file.take(size), |mut file| async move {
        let mut chunk = Vec::new();
        match file.by_ref().take(READ_BYTES).read_to_end(&mut chunk) {
            Ok(0) => None,
            Ok(_) => Some((Ok(chunk), file)),
            Err(err) => Some((Err(err), file)),
        }
    });
    let response = client
        .put(to.url)
        .header(header::CONTENT_TYPE, to.content_type)
        .header(header::CONTENT_LENGTH, size)
        .body(reqwest::Body::wrap_stream(chunks))
        .send()
        .await
        .map_err(reqwest::Error::without_url)
        .with_context(|| format!("uploading {} to storage", path.display()))?;
    if !response.status().is_success() {
        return Err(refused(response).await);
    }
    Ok(())
}

/// What storage answered about a resumable session.
enum Stored {
    /// Every byte arrived.
    All,
    /// The first `n` bytes arrived.
    First(u64),
    /// No usable answer. Worth asking again.
    Unknown(String),
}

async fn send_in_parts(
    client: &reqwest::Client,
    path: &Path,
    size: u64,
    url: &str,
    parts: &Parts,
    progress: &mut Progress,
) -> Result<()> {
    let mut file = open(path)?;
    let mut held = 0_u64;
    let mut tries = 0_u32;
    // After trouble the first step is to ask, because part of a part may have
    // arrived.
    let mut ask = false;
    loop {
        let request = if ask || held == size {
            client
                .put(url)
                .header(header::CONTENT_LENGTH, 0)
                .header(header::CONTENT_RANGE, format!("bytes */{size}"))
                .timeout(Duration::from_secs(60))
        } else {
            let length = parts.part_bytes.min(size - held);
            let part = read_part(&mut file, held, length)
                .with_context(|| format!("reading {}", path.display()))?;
            client
                .put(url)
                .header(
                    header::CONTENT_RANGE,
                    format!("bytes {held}-{}/{size}", held + length - 1),
                )
                .timeout(parts.part_timeout)
                .body(part)
        };
        let stored = match request.send().await {
            Ok(response) => read_answer(response, size).await?,
            Err(err) => Stored::Unknown(plain_error(&err)),
        };
        let problem = match stored {
            Stored::All => return Ok(()),
            Stored::First(now) if now > held => {
                held = now;
                tries = 0;
                ask = false;
                progress.at(held);
                continue;
            }
            // An answer, and nothing new in it. After a question that is
            // normal: send from there. It still counts as a try.
            Stored::First(now) => {
                held = now;
                if ask {
                    ask = false;
                    continue;
                }
                "storage took none of the last part".to_owned()
            }
            Stored::Unknown(problem) => problem,
        };
        ask = true;
        tries += 1;
        if tries > parts.tries {
            anyhow::bail!(
                "uploading {} stopped at {} of {}: {problem}. Run the command again when the \
                 connection is back. It starts the file from the beginning",
                path.display(),
                human_bytes(held),
                human_bytes(size),
            );
        }
        let pause = parts.pause(tries);
        progress.say(&format!(
            "upload interrupted at {} of {} ({problem}); trying again in {} s",
            human_bytes(held),
            human_bytes(size),
            pause.as_secs_f32().ceil(),
        ));
        tokio::time::sleep(pause).await;
    }
}

/// Reads one answer of a resumable session, for a part and for a question.
async fn read_answer(response: Response, size: u64) -> Result<Stored> {
    let status = response.status();
    match status {
        StatusCode::OK | StatusCode::CREATED => Ok(Stored::All),
        StatusCode::PERMANENT_REDIRECT => {
            let Some(range) = response.headers().get(header::RANGE) else {
                return Ok(Stored::First(0));
            };
            let held = range
                .to_str()
                .ok()
                .and_then(|range| range.strip_prefix("bytes=0-"))
                .and_then(|last| last.parse::<u64>().ok())
                .map(|last| last.saturating_add(1))
                .filter(|held| *held <= size)
                .context("storage gave an answer the CLI cannot read")?;
            Ok(Stored::First(held))
        }
        StatusCode::NOT_FOUND | StatusCode::GONE => anyhow::bail!(
            "storage has ended this upload ({status}). Run the command again to start a new one"
        ),
        StatusCode::REQUEST_TIMEOUT | StatusCode::TOO_MANY_REQUESTS => {
            Ok(Stored::Unknown(format!("storage answered {status}")))
        }
        status if status.is_server_error() => {
            Ok(Stored::Unknown(format!("storage answered {status}")))
        }
        _ => Err(refused(response).await),
    }
}

async fn refused(response: Response) -> anyhow::Error {
    let status = response.status();
    let detail = response.text().await.unwrap_or_default();
    anyhow::anyhow!("signed upload PUT to storage failed ({status}): {detail}")
}

/// The reason in words, without the URL, which is a key to the upload.
fn plain_error(err: &reqwest::Error) -> String {
    if err.is_timeout() {
        "storage did not answer in time".to_owned()
    } else if err.is_connect() {
        "no connection to storage".to_owned()
    } else {
        "the connection dropped".to_owned()
    }
}

fn open(path: &Path) -> Result<File> {
    File::open(path).with_context(|| format!("reading {}", path.display()))
}

fn read_part(file: &mut File, from: u64, length: u64) -> std::io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(from))?;
    let mut part = vec![0; usize::try_from(length).map_err(std::io::Error::other)?];
    file.read_exact(&mut part)?;
    Ok(part)
}

/// One line on stderr that a person can watch. Interruptions are written in
/// every mode, so a log shows why an upload took long.
struct Progress {
    name: String,
    size: u64,
    live: bool,
    line: usize,
}

impl Progress {
    fn new(path: &Path, size: u64, show: bool) -> Self {
        let name = path.file_name().unwrap_or(path.as_os_str());
        Self {
            name: name.to_string_lossy().into_owned(),
            size,
            live: show && std::io::stderr().is_terminal(),
            line: 0,
        }
    }

    fn at(&mut self, held: u64) {
        if !self.live {
            return;
        }
        let text = format!(
            "uploading {}: {} of {} ({} %)",
            self.name,
            human_bytes(held),
            human_bytes(self.size),
            held.saturating_mul(100) / self.size.max(1),
        );
        let old = self.line;
        eprint!("\r{text:<old$}");
        let _ = std::io::stderr().flush();
        self.line = text.chars().count();
    }

    fn say(&mut self, text: &str) {
        self.finish();
        eprintln!("{text}");
    }

    /// Ends the live line, so the next text starts on a line of its own.
    fn finish(&mut self) {
        if self.line > 0 {
            eprintln!();
            self.line = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};

    const KIB: u64 = 1024;
    const PART: u64 = 512 * KIB;
    const SIZE: u64 = 3 * PART + 77;

    /// What the stand-in does with the next part. After the list is used up it
    /// takes every part whole.
    #[derive(Clone, Copy)]
    enum Next {
        /// Keeps half of the part, in blocks of 256 KiB, and hangs up.
        DropHalfway,
        /// Keeps the part and hangs up before it answers.
        LoseTheAnswer,
        /// Keeps nothing and answers this status.
        Answer(u16),
    }

    #[derive(Default)]
    struct Seen {
        stored: Vec<u8>,
        requests: Vec<String>,
        plan: Vec<Next>,
        always: Option<u16>,
    }

    /// A storage session by Google's own rules for resumable uploads. It can
    /// drop the line, which wiremock cannot.
    fn storage(size: u64, plan: Vec<Next>, always: Option<u16>) -> (String, Arc<Mutex<Seen>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/session?key=SECRET",
            listener.local_addr().unwrap()
        );
        let seen = Arc::new(Mutex::new(Seen {
            plan,
            always,
            ..Seen::default()
        }));
        let shared = Arc::clone(&seen);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                serve(stream.unwrap(), size, &shared);
            }
        });
        (url, seen)
    }

    fn serve(mut stream: TcpStream, size: u64, seen: &Mutex<Seen>) {
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let (mut length, mut range, mut content_type) = (0_usize, String::new(), String::new());
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 2 {
            let (name, value) = line.split_once(": ").unwrap_or((line.trim(), ""));
            match name.to_ascii_lowercase().as_str() {
                "content-length" => length = value.trim().parse().unwrap(),
                "content-range" => range = value.trim().to_owned(),
                "content-type" => content_type = value.trim().to_owned(),
                "authorization" => panic!("the API token must not reach storage"),
                _ => {}
            }
            line.clear();
        }
        let mut seen = seen.lock().unwrap();
        seen.requests.push(if range.is_empty() {
            format!("{content_type} {length}")
        } else {
            range.clone()
        });
        let mut keep = length;
        let mut status = None;
        let mut hang_up = false;
        if length > 0 && !seen.plan.is_empty() {
            match seen.plan.remove(0) {
                Next::DropHalfway => {
                    keep = length / 2 / 262_144 * 262_144;
                    hang_up = true;
                }
                Next::LoseTheAnswer => hang_up = true,
                Next::Answer(code) => status = Some(code),
            }
        }
        if let Some(code) = seen.always.or(status) {
            keep = 0;
            status = Some(code);
        }
        if length > 0 && keep > 0 && !range.is_empty() {
            let first = range["bytes ".len()..].split('-').next().unwrap();
            assert_eq!(first, seen.stored.len().to_string(), "a gap or an overlap");
            assert!(
                (length as u64).is_multiple_of(256 * KIB)
                    || seen.stored.len() + length == size as usize,
                "a part that is not the last must be a multiple of 256 KiB"
            );
        }
        let mut body = vec![0; if hang_up { keep } else { length }];
        reader.read_exact(&mut body).unwrap();
        body.truncate(keep);
        seen.stored.extend(body);
        if hang_up {
            let _ = stream.shutdown(std::net::Shutdown::Both);
            return;
        }
        let held = seen.stored.len() as u64;
        let (status, range) = match status {
            Some(code) => (code, String::new()),
            None if held == size => (200, String::new()),
            None if held == 0 => (308, String::new()),
            None => (308, format!("Range: bytes=0-{}\r\n", held - 1)),
        };
        let _ = write!(
            stream,
            "HTTP/1.1 {status} X\r\n{range}Content-Length: 0\r\nConnection: close\r\n\r\n"
        );
    }

    fn a_file(size: u64) -> (tempfile::TempDir, std::path::PathBuf, Vec<u8>) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("clip.mov");
        let bytes: Vec<u8> = (0..size).map(|i| (i * 31 % 251) as u8).collect();
        std::fs::write(&path, &bytes).unwrap();
        (dir, path, bytes)
    }

    async fn send(plan: Vec<Next>, always: Option<u16>) -> (Result<()>, Vec<String>, bool) {
        let (_dir, path, bytes) = a_file(SIZE);
        let (url, seen) = storage(SIZE, plan, always);
        let parts = Parts {
            part_bytes: PART,
            tries: 3,
            first_pause: Duration::from_millis(1),
            longest_pause: Duration::from_millis(2),
            ..Parts::default()
        };
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        let mut progress = Progress::new(&path, SIZE, false);
        let result = send_in_parts(&client, &path, SIZE, &url, &parts, &mut progress).await;
        let seen = seen.lock().unwrap();
        (result, seen.requests.clone(), seen.stored == bytes)
    }

    #[tokio::test]
    async fn a_file_goes_up_in_parts() {
        let (result, requests, same) = send(vec![], None).await;
        result.unwrap();
        assert!(same);
        assert_eq!(
            requests,
            [
                "bytes 0-524287/1572941",
                "bytes 524288-1048575/1572941",
                "bytes 1048576-1572863/1572941",
                "bytes 1572864-1572940/1572941",
            ]
        );
    }

    #[tokio::test]
    async fn after_a_drop_only_the_rest_is_sent() {
        let (result, requests, same) = send(vec![Next::DropHalfway, Next::DropHalfway], None).await;
        result.unwrap();
        assert!(same);
        assert_eq!(
            requests[..4],
            [
                "bytes 0-524287/1572941",
                "bytes */1572941",
                "bytes 262144-786431/1572941",
                "bytes */1572941",
            ]
        );
    }

    #[tokio::test]
    async fn a_lost_last_answer_is_asked_for_and_not_sent_again() {
        let (_dir, path, bytes) = a_file(PART);
        let (url, seen) = storage(PART, vec![Next::LoseTheAnswer], None);
        let parts = Parts {
            part_bytes: PART,
            first_pause: Duration::from_millis(1),
            ..Parts::default()
        };
        let client = reqwest::Client::new();
        let mut progress = Progress::new(&path, PART, false);
        send_in_parts(&client, &path, PART, &url, &parts, &mut progress)
            .await
            .unwrap();
        let seen = seen.lock().unwrap();
        assert!(seen.stored == bytes);
        assert_eq!(seen.requests, ["bytes 0-524287/524288", "bytes */524288"]);
    }

    #[tokio::test]
    async fn a_busy_storage_is_tried_again() {
        let plan = vec![Next::Answer(503), Next::Answer(429), Next::Answer(408)];
        let (result, _, same) = send(plan, None).await;
        result.unwrap();
        assert!(same);
    }

    #[tokio::test]
    async fn it_gives_up_when_nothing_moves_and_keeps_the_url_to_itself() {
        let (result, requests, _) = send(vec![], Some(503)).await;
        let error = format!("{:#}", result.unwrap_err());
        assert!(error.contains("stopped at 0 B of 1.6 MB"), "{error}");
        assert!(error.contains("503"), "{error}");
        assert!(!error.contains("SECRET"), "{error}");
        assert_eq!(requests.len(), 4, "the first try and three more");
    }

    #[tokio::test]
    async fn an_ended_session_and_a_refusal_stop_at_once() {
        for (status, words) in [
            (404, "ended this upload"),
            (410, "ended this upload"),
            (403, "403"),
        ] {
            let (result, requests, _) = send(vec![], Some(status)).await;
            let error = format!("{:#}", result.unwrap_err());
            assert!(error.contains(words), "{error}");
            assert_eq!(requests.len(), 1);
        }
    }

    #[tokio::test]
    async fn without_a_session_the_file_is_streamed_in_one_put() {
        let size = 2 * READ_BYTES + 5;
        let (_dir, path, bytes) = a_file(size);
        let (url, seen) = storage(size, vec![], None);
        let to = Destination {
            url: &url,
            content_type: "video/quicktime",
            resumable: false,
        };
        send_file(&path, size, to, false).await.unwrap();
        let seen = seen.lock().unwrap();
        assert!(seen.stored == bytes);
        assert_eq!(seen.requests, [format!("video/quicktime {size}")]);
    }

    #[tokio::test]
    async fn no_connection_says_so_without_the_url() {
        let (_dir, path, _) = a_file(10);
        let to = Destination {
            url: "http://127.0.0.1:1/session?key=SECRET",
            content_type: "video/mp4",
            resumable: false,
        };
        let error = format!("{:#}", send_file(&path, 10, to, false).await.unwrap_err());
        assert!(error.contains("uploading"), "{error}");
        assert!(!error.contains("SECRET"), "{error}");
    }

    #[test]
    fn the_wait_doubles_up_to_a_minute() {
        let parts = Parts::default();
        let waits: Vec<u64> = (1..=parts.tries)
            .map(|n| parts.pause(n).as_secs())
            .collect();
        assert_eq!(waits[..7], [1, 2, 4, 8, 16, 32, 60]);
        assert_eq!(waits.iter().sum::<u64>(), 543);
        assert_eq!(parts.part_bytes % (256 * KIB), 0);
    }
}
