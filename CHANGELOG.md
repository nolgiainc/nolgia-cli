# Changelog

Release notes for the Nolgia CLI. Each `## vX.Y.Z` section becomes the body of
the matching GitHub release.

## Unreleased

Every change on `main` since v0.3.8, with the pull request it came in. Rename
this section to the version when a release is cut.

- **Large files upload in parts and go on after a dropped connection.**
  `assets upload`, and every `gen` flag that takes a local file, sends a file
  of 32 MiB or more in parts. After a drop it asks what has arrived and sends
  only the rest. The file is no longer read into memory: a 2 GB clip took
  2,057 MB before and takes 55 MB now. In a terminal the command shows how far
  it is (NOL-2669).
- **Images over 10 MB upload.** They stopped with `longer than 14000000
  characters` before. The limit is now the server's: 100 MiB (NOL-2669).
- **`compositions add-file` puts a Library file into a composition,** such as a
  3D model (`.glb`) of up to 300 MiB. The bundled skills name both and are
  1.11.5 (NOL-2669, NOL-2740).
- **`compositions create` says when a timeline page is too big.** The server
  takes an `index.html` of up to 24 MiB. Above that the command now stops with
  `index.html is too large to upload` before it sends the file. Nothing else
  about the command changed (#577).
- **The Rust client (`nolgia-client`) knows 16 more routes.** They have no
  command of their own yet. `nolgia api` reaches them, with this release or an
  older one.
  - The Sound Library: search it, read one sound, save one to your Library
    (#549).
  - Songs: make one from an audio file with its lyrics timed word by word,
    read it, correct the lyrics (#562), list them (#577).
  - Lyric videos: save, list, read, change and delete them, and ask for a
    download (#577).
  - Multicam: list your runs (#577).
  - Film looks: list them, and get a link to a look's file (#563).
- **New fields in the Rust client.**
  - An API error can name the field that was wrong and the reason (#564).
  - An upload can ask to be resumable, a composition file can come from a
    library asset, a transcript can carry each word with its time, and Multicam
    takes items to keep the same across shots (#577).
  - The credit balance can say that the free retry of a first video is still
    ahead (#556) and where a new account stands with its free start (#577). A
    running trial can offer to start the plan today (#577).
  - The film finish has more controls (#547, #550, #551, #553, #557, #572), a
    film look names its family (#568), and a preset's question can depend on
    what is attached (#546).
- **The API's descriptions are up to date with the server** (#552, #554, #555,
  #558, #559, #565, #566, #569, #570, #571, #573, #575, #576, #581, #582, #583,
  #584, #585, #586). No command changed.
- **`dit` makes its SHA-512 sums with `sha2` 0.11.1** (was 0.10.9). The sums are
  the same as before (#439).
- For people who work on this repository: `AGENTS.md` has standing rules for
  agent runs (#561).
- The README describes `--cost-only` as it has worked since v0.3.8 and the
  `auto` image model since v0.3.6, and its command index lists `compositions`
  and `render`.

## v0.3.8

- **Every `gen video --cost-only` is the server's figure, with or without
  a clip.** A request with no clip is now priced by the same free quote
  (`POST /jobs/cost`), so a tier the catalog row over-states is printed at
  its charge: Seedance 2.5 at 4k for 5 s prints 174 credits (the catalog
  row says 202; the server makes 4k as an upscale from 1080p). A
  background removal (`--model remove-background-video`) is quoted on its
  own route the same way. The catalog's figure stays only as the fallback
  when the server cannot answer, or when a local file would have to be
  uploaded, and the line says so.
- **`gen video --cost-only` prints the server's exact figure for a run
  carrying video.** A request with `--video-ref` (reference, edit or extend,
  one clip or several) is now priced by the server's free quote
  (`POST /jobs/cost`: nothing is submitted, reserved or charged) on the
  body the run would send, so the number is the one charged, with no
  `at most`: two 5 s clips on a 5 s 720p Seedance 2.5 render print 125
  credits, where the catalog could only say 156 at most. The line ends
  `server quote`, with the server's warnings under it. When the route
  cannot answer (unreachable, a server error, not signed in), or a local
  `--input`, `--end-frame` or `--audio-ref` would have to be uploaded,
  the catalog's figure is printed as before and the line says it is not
  the server's and why. The server refusing the request is an error in its
  words, as the run would be. Requests without video are quoted from the
  catalog as before.
- **`gen image --cost-only`.** The server's quote for the request the run
  would send (model or `auto`, `--quality`, `--render-quality`, references,
  mask, character and outfit). With `auto` (the default) it names the
  model NOLGIA picks: `11 credits (auto picks gpt-image-2.6-flare, server
  quote)`. Asset UUIDs are quoted as sent. A quote uploads nothing: a local
  `--input` or `--reference` is counted unseen (`local files counted
  unseen`), and where its shape can change the price (`auto` with no
  `--aspect-ratio`, an upscale tier the picture may already meet) or it is
  a `--mask`, the quote asks for its asset id (`nolgia assets upload`)
  instead of printing a figure that could be low.
- **`gen audio --cost-only`**, the server's quote for the request.

## v0.3.7

- **`gen video --cost-only` prices a run with a reference video at the
  rate it is charged.** A request with `--video-ref` on a model that
  publishes `video_input_credits` (Seedance 2.5 today) is now quoted at
  that rate for the tier (the model's own with no `--quality`), as the
  website does: 78 credits for 5 s at 720p, where the CLI said 66 and the
  job was charged 78. The line says `with reference video`.
  - **The clip's length counts the way the API counts it.** An edit is
    priced at its source's length to the nearest second. A reference run
    over one clip is priced at the render's length, since only that part
    is sent and billed. An extend, or several clips, longer than the
    render is priced at their counted length and the line says
    `at most`, because the charge can be lower.
  - A model without `video_input_credits` is quoted exactly as before.

## v0.3.6

- **`gen image` defaults to `auto`.** With no `--model`, it now asks the
  API to pick, the same as the website, instead of `flux-3-image` (owner
  decision 2026-11-18). The API sends words in the picture and most other
  prompts to GPT Image 2.6 Flare (11 credits), a photo of people or a
  picture made from `--input`/`--reference` images to Seedream 5.5 (2
  credits, plus 1 for each started three images), and a `--mask` edit to GPT Image 2.5 Flare (8 credits). Whatever
  the picked model cannot make as asked (a ratio, a tier, several pictures)
  goes to one that can. The job and `--json` name the model picked.
  - **Any model still runs when named.** `--model flux-3-image` keeps FLUX 3
    Image at 3 credits.
  - **`--expand-to` is unchanged.** With no `--model`, or with
    `--model flux-3-image` or `--model flux-pro` from an older script, it
    still outpaints with `flux-expand`.
  - `INSTALL_FOR_AGENTS.md` and the bundled `nolgia-platform` skill name the
    new default (bundled skills 1.11.4).
- The OpenAPI spec re-vendored up to #538 (the image defaults that changed
  on the API on 2026-11-18: character sheets and Keep editing on Seedream
  5.5, Auto on GPT Image 2.6 Flare).

## v0.3.5

- **`jobs cancel --help` no longer says a canceled job is never delivered.**
  Since 2026-11-13 the API delivers a canceled video the provider had already
  finished and billed for, and charges it once. The help, the README and the
  client's `cancel_job` note now say: "If it had already finished at the
  provider, it may still use its credits, and its result may still be added
  to your library." The command still prints the server's own sentence as
  written; the server's four sentences for a cancel that waits on the
  provider now end "If it had already finished, it may still use its
  credits." (nolgia-api, 2026-11-13).
- **`billing credits` prints what can be spent now.** Its last line read
  `total: N`, and `total` counts free credits that wait for a card, which no
  request can spend yet: an account with 349 such credits and no card on file
  read `total: 349` and its next request was refused. The line now reads
  `available now: N`, the API's `spendable_now` (nolgia-api, 2026-11-13), so
  that account reads `available now: 0`. When free credits wait for a card,
  the API's own sentence about them follows, as written, then the page where
  the card is added. `--json` is the API's answer unchanged and now carries
  `spendable_now` and `free_credits_waiting`. Against an API that does not
  send `spendable_now`, the line stays `total: N`.
- **A Veo id is quoted and checked as the server runs it.** Veo is no longer
  offered (owner, 2026-11-07), and the catalog no longer lists `veo-3.1`,
  `veo-3.1-fast` or `veo-3.1-lite`. The API still takes them: it runs the
  request on `omni-1.2-flash` at the matching tier and price, adds "In a
  single continuous shot." to the prompt, and says so in a warning.
  - `gen video --cost-only` used to refuse these ids as "not in the
    catalog". It now quotes them on `omni-1.2-flash` and prints the server's
    warning on the next line.
  - The quality and reference prechecks use `omni-1.2-flash`'s tiers and
    limits.
  - `models get veo-3.1` names the successor.
  - The `gen video` help no longer lists Veo.
- **The bundled skills name Gemini Omni 1.2 Flash** (skills 1.11.3).
  `nolgia-platform`'s video table now lists `omni-1.2-flash` and
  `omni-1.2-flash-edit` with their lengths, prices and references, and drops
  `veo-3.1-lite`. It says Veo ids run on `omni-1.2-flash` with a warning, and
  that the 1.1 models stay selectable until December 3, 2026.
  `nolgia-video-prompting` says the same. Run `nolgia skills install --force`
  to replace an installed copy.

## v0.3.4

- **`render keep-me` on a green or blue screen takes `--matte` too.** With
  the person's cut-out, the screen is keyed inside it, so only the person
  stays (stands, walls and the floor past the screen go too), and a clip
  with no screen is keyed from the cut-out alone instead of failing
  (nolgia-api, 2026-11-06). The help says so.
- **`render keep-me --match`** grades the person toward the background's
  light: their own pixels, brightness and colour only, while the background
  keeps its own look. It is off unless you pass it, so they stay exactly as
  filmed. Before, the CLI never sent `match`, and the API moved the
  background onto the person's light by default.
- **`gen image` defaults to `flux-3-image`.** With no `--model`, it now
  asks for FLUX 3 Image (3 credits at its 1k default) instead of
  `flux-pro`, because the older FLUX models (`flux-pro`, `flux-ultra`,
  `flux-schnell` and the FLUX 2 family) left the public catalog on
  2026-11-03 (nolgia-api #1461). The new default takes `--input` and
  `--reference` images (up to 10), which `flux-pro` refused.
  - **The older ids still run.** `--model flux-pro` (or any other older
    FLUX id) works at its own price; it is only gone from the lists.
  - **Two differences from `flux-pro`.** FLUX 3 has no 3:1 or 1:3
    `--aspect-ratio`, and it makes one image per request.
  - **`--expand-to` is unchanged.** With no `--model`, or with
    `--model flux-pro` from an older script, it still outpaints with
    `flux-expand`.
  - The README, `INSTALL_FOR_AGENTS.md`, the client crate's examples and
    the bundled `nolgia-platform` skill name the new default.
- **`gen image` help names GPT Image 2.6.** OpenAI's GPT Image 2.6
  Sunburst and Flare (`gpt-image-2.6-sunburst`, `gpt-image-2.6-flare`)
  joined the catalog on 2026-11-04 (nolgia-api #1471). `--render-quality`
  now says `xhigh` and `max` exist on GPT Image 2.5 and 2.6, and `--mask`
  says it works on GPT Image 2.5 and GPT Image 2 but not on 2.6 yet. No
  default changes: `gen image` with no `--model` still asks for
  `flux-3-image`.
- **`nolgia render keep-me` (alias `green-screen`) keeps a real person
  exactly as filmed** (`POST /renders/green-screen`, free): `--clip`,
  `--backdrop green|blue|white|other`, `--matte`, `--fill-subject` (the grey
  stand-in a model sees), `--background`, `--background-from-clip`,
  `--subject-filled`, `--world-cleaned`, `--subject exact|match`,
  `--match-level subtle|medium|strong`, `--name`, `--project`, `--wait`.
- **`gen video --video-task reference|edit|extend`, `--edit-target` and
  `--edit-target-change`.** A protected edit delivers the source clip
  everywhere but the one thing named.
- **`gen image --reference`** (repeatable, up to 14, after `--input`; each
  model's own cap is the server's), and `gen video --element` up to 30.
  `--quality` help says Nano Banana renders 2K and 4K natively.
- **`gen image` and `gen video --outfit <NAME>`** (with `--character-id`):
  the saved outfit's photos ride beside the face. `gen video
  --character-voice on|off`.
- **`gen audio --stability <0-1>` and `--seed <n>`** for ElevenLabs voices.
  Omitted, neither is sent.
- **`gen 3d` asks for PBR materials by default** on a textured
  `hunyuan3d-v3` request (`--no-pbr` for the plain model), and
  `--cost-only` uses the server's quote (`POST /jobs/cost`), so it shows
  what is charged.
- **`gen video --seed` and `--negative-prompt` help** points at
  `video.seed` and `video.negative_prompt_supported` on the model, and says
  only Omni takes a negative prompt today.
- **The bundled skills are 1.11.2** (`nolgia-platform`,
  `nolgia-video-prompting`, `nolgia-ugc-ads`; run `nolgia skills install
  --force` to replace an older copy): takes with people in motion to the
  standard the owner's blind pick passed; native 1080p for hero people
  shots; a video's `signed_url` is the model's original; `veo-3.1` and
  `veo-3.1-fast` render on `omni-1.1-flash` (`veo-3.1-lite` stays);
  `wan-3.0` opens at 1080p and takes references; how to keep a real person
  as filmed.
- **The OpenAPI spec is re-vendored** from nolgia-api main as of
  2026-11-06.

## v0.3.3

- **The bundled film skill is current.** `nolgia-video-prompting` goes from
  the old 1.1.0 copy to 1.10.1, matching nolgiainc/nolgia-skills.
  Run `nolgia skills install --force` to replace a copy you installed
  before. What it now teaches an agent:
  - **A LOOK block before the first still.** Every film, commercial, music
    video or trailer writes one and pastes it into every still and take
    prompt. Camera, lens, moves and grade read as a director of
    photography's spec in real film terms: the camera and format, the lens
    and T-stop, the move (dolly, Steadicam, handheld), the named lighting
    setup (low key, Rembrandt, top light, motivated practicals) and the
    stock or grade. Palette spread and bits per pixel are warnings, never
    targets.
  - **Light written as its effect, with no gear named.** The prompt says
    what the light does and where it comes from, not which fixture,
    modifier or grip makes it.
  - **Rules for each model.** The long structured prompt is for
    `seedance-2.5`; Kling and Wan get short prompts. Keyframes ride as
    elements on Seedance and H3, `kling-v4` takes a start frame beside its
    elements, and `wan-3.0` a start frame only. Kling has no multi-shot
    flag, and Seedance 2.0 follows "Shot N" beats instead of timestamps.
  - **People speak on `seedance-2.5`** at 720p (21:9 for films), with one
    5 to 8 second voice reference per speaker, a voice lock and a script
    that says "only these N lines".
  - **Sung shots on `minimax-h3`** at 768p, with the song slice as the
    audio reference. H3 is used only for a shot that needs song lip sync.
  - **What the distilled films do.** Camera moves and lighting setups are
    ranked by what NOLGIA's studied films actually use, fine grain is
    written into takes, stills are made with the model suited to the job,
    and the list of things to avoid is longer (a CGI look, morphing,
    flicker, extra limbs).
  - References instead of keyframes: 2 to 5 references per take, each with
    its job, plus a written first frame; one cast sheet per role made with
    `--aura false`; an empty location plate for each camera direction.
- **`nolgia-platform` skill:** a new section on driving a desktop app
  through its NOLGIA plugin (`nolgia api GET /bridge/sessions`,
  `POST /bridge/commands`, waiting for the result), and the current model
  lanes.
- All three bundled skills now share version 1.10.1, as in nolgia-skills.
  The `nolgia-ugc-ads` text is unchanged.
- **Refreshed API spec.** The client is built from today's nolgia-api
  contract.
  - Long prompts get through. Up to v0.3.2 the CLI refused any prompt over
    4,000 characters before sending it. Prompts up to 32,000 characters now
    reach the API, which applies each model's own limit (its
    `max_prompt_chars` in `nolgia api GET /models`).
  - `gen video --aspect-ratio` accepts `2:1` on the models that list it.
  - The Aura setting (`aura`) is documented on image sets as well as single
    images.
  - New API routes, reachable with `nolgia api`: 9:16 reframe renders
    (`GET /renders/reframe/quote`, `POST /renders/reframe`) and follow-subject
    plans (`/compositions/{id}/follow-plans`). Assets carry a `shape`.

Tested on Linux: the full test suite, clippy and fmt.

## v0.3.2

- **`nolgia dit` fixes from the first macOS run.**
  - A DIT report is never overwritten. Two reports made in the same second
    (an offload's own report, then `report --verify`) used to share
    `DIT-REPORT-<time>.md`, and the second replaced the first. The second now
    takes the next free name, `DIT-REPORT-<time>-2.md`, and so on. The same
    goes for `--out`, the undo-rename scripts and a retired rename map.
  - Point `offload` at a folder that holds only cards (`cards/` with `A001/`
    and `B001/` in it) and each card is copied as its own card, into
    `<shoot>/A001` and `<shoot>/B001`, instead of one card named `cards`. The
    plan lists it in `split_sources` and the text says so. A folder with cards
    beside other files is still copied whole, with a note, and a source named
    with `--card` is never split.
  - The plan's notes (OS files left out, a folder copied whole) now show in
    the text output too.

Tested on Linux: the test suite, and the macOS run's steps repeated with
synthetic Sony and Canon cards.

## v0.3.1

- **`nolgia dit` fixes from the first real offloads.**
  - `verify` and `report --verify` work on a shoot folder, checking every
    card folder in it against its own ASC MHL history (or `_DIT/<card>.manifest.tsv`).
    With `--record`, each card gets its own new generation.
  - `status` takes the destination as well as its shoot folder, and says
    `finished` instead of `stopped` when the offload completed.
  - Running a finished offload again no longer adds a second "original"
    ASC MHL generation for copies an earlier run made, and its summary says
    there was nothing new to copy. The MB/s figure counts only what this run
    copied.
  - After a rename, `manifest` on a card folder now records the new names
    as renames (`<previousPath>`, found by their hashes, as the reference
    `ascmhl create --detect_renaming` does), and files that match the
    history as `verified`. Before, the renamed shoot failed `verify` with
    every old name missing. `manifest` exits 68 when a file differs from the
    history or is missing, and `undo` reminds you to run it again.
  - The DIT report goes in every destination's shoot folder, not only the
    first.
  - `inventory` reads plain MP4 and MOV on its own (duration, size, frame
    rate, codec, audio channels), so it no longer needs ffprobe for them.
    Its summary shows footage length, sizes, frame rates and codecs, notes
    when times come from the files' modified times, and `--files` lists
    each file with its `source`.

Tested on Windows, Linux and macOS (Apple silicon).

## v0.3.0

- **`nolgia dit`: NOLGIA does your DIT.** It copies camera cards to one to
  three drives and reads every copy back to prove it matches the card. It
  runs on your own computer, with no login and nothing uploaded.
  - **`offload`** copies cards and verifies every copy.
    - The cards are only ever read. Nothing at a destination is ever
      replaced: a different file already there stops the offload before
      anything is copied, and an identical one counts as done.
    - Each file is hashed as it streams to every destination (xxh64, plus MD5
      or SHA-1 with `--hash xxh64,md5`), then read back from disk and
      compared.
    - Each card gets an ASC MHL history (`ascmhl/`), which Silverstack,
      ShotPut, Hedge and the reference `ascmhl` tool verify. A TSV and a DIT
      report go in `_DIT/`.
    - An interrupted offload (Ctrl-C, exit 130) resumes when you run the same
      command again.
  - **`verify`** re-checks a copy against its ASC MHL or TSV manifest and exits
    68 naming every file that changed or is missing.
  - **`inventory`** lists the media by camera: dates, durations, frame rates,
    resolution, gamma (S-Log3 ...) and lenses. It reads Sony XAVC sidecars,
    EXIF and Canon CR3 natively, and warns when two cameras' clocks look a
    whole number of hours apart.
  - **`rename`** names files by shoot, date, time and camera, keeping the
    camera's own name. It is a dry run until `--apply`, with a lookup sheet
    written before every rename. **`undo`** restores the original names.
  - **`report`** writes the DIT report as Markdown and JSON. **`status`**
    shows a running offload's progress.
  - The NOLGIA plugins for Premiere Pro, After Effects, Illustrator and
    DaVinci Resolve run these through a new `dit` command, and ask you to
    approve before anything is copied or renamed.
- Tested on Windows and Linux; macOS not yet run.

## v0.2.35

- **Background removal runs from the CLI, with no prompt.** `nolgia gen image
  --model remove-background --input <image>` no longer demands `--prompt`
  (the API refuses one there), and neither do the image enhancers.
  `nolgia gen video --model remove-background-video --input <clip>` submits to
  the background-removal route and returns a WebM with an alpha channel;
  `--input` takes a video asset UUID, a local file or an https URL, and
  `--cost-only` quotes the clip's stored length. Which models take no prompt
  comes from the catalog (`remove_background`, `image_enhance`), and
  `nolgia models list` marks them `remove background` and `enhance`.
- **Identity scores are shown.** After `gen image` with
  `--face-reference-asset-id` or `--character-id` (and `gen video` with
  `--character-id`), text output reports the Aura identity score, whether it
  passed the 0.60 gate and any automatic re-roll; `--json` carries the same
  fields on `asset`.
- **`--out` uses the real file type.** When the extension you give names a
  different format than the server delivered (nano-banana-2.1 returns JPEG,
  so `--out still.png`), the file is saved under the right extension
  (`still.jpg`) and the CLI says so. `assets get --out` reports the path it
  wrote. A failed download is now an error instead of a saved error page.
- **A single reference video sets the clip length.** With one `--video-ref`
  on a subject-reference model such as `seedance-2.5` and no
  `--duration-seconds`, the clip renders the reference's length, counted to
  the nearest whole second as the API counts it (a 5.25 s reference renders
  5 s) and fitted to the model's range, and the CLI prints the length it
  chose. Several references, or a reference whose length is not stored, keep
  the server default, with a warning.
- **`--video-ref` takes up to 10 clips**, the request's own limit (it was
  capped at 3); each model's limit still comes from the catalog, and
  seedance-2.5 takes 10.
- **API spec refreshed.** The Rust client's types are regenerated from the
  current spec, including nano-banana-2.1, the 8:1 and 1:8 image aspect
  ratios, and the background-removal route above. These are additions;
  nothing you already wrote changes.
- **`nolgia-client` is deprecated as a public Rust client.** Use the official
  Rust SDK, the `nolgia` crate (`cargo add nolgia`). `nolgia-client` keeps
  being published because the CLI depends on it; nothing about the CLI changes.

## v0.2.34

- **Personal access tokens expire, and `nolgia pat` shows when.** `nolgia pat
  create --expires-in-days <1..365>` sets a token's lifetime; without it the
  server gives new tokens 365 days (until now the API ignored the setting and
  every token lived forever). `nolgia pat create` prints the expiry under the
  new token, and `nolgia pat list` ends each line with `expires <date>`,
  `EXPIRED <date>` (the token is refused; revoke it and create a new one) or
  `expires never` for a token created before tokens expired, which keeps
  working and is worth rotating. An expired token is refused with the same
  401 as a revoked one.
- **API spec refreshed.** The Rust client's types are regenerated from the
  current spec: besides the PAT expiry fields above, it gains Multicam
  (turning one locked-off take into every chosen camera angle plus a
  highlight edit), the platform's on-demand quality check for a stored video,
  copying one of NOLGIA's own examples into your Library
  (`POST /samples/{slug}/use`), and a model's `video_input_credits` price
  field for a reference-video render billed at its own rate. Nothing you
  already wrote changes: these are additions.

## v0.2.33

- **`nolgia jobs cancel <JOB_ID>` really stops a job.** Until now nothing in
  the CLI could: Ctrl-C and a wait timeout stop only the watching, while the
  provider keeps rendering and the credits are spent. The command cancels the
  job on the server, which stops it at the model provider where the provider
  allows it and never delivers it, then prints what happened to the credits in
  the server's own words: refunded, partly refunded, charged, or `pending`
  until the provider answers (`nolgia jobs get <JOB_ID>` shows how it
  settled). `--json` prints the canceled job. A finished job, a job outside
  your library and a role that may not cancel each exit `1` with what to do
  next. Every "the job is still running" report (exit 75) and the
  submit-time line now name the command.
- **`canceled` reads as its own ending, not a failure.** `status`, `jobs get`
  and `wait` print the cancel sentence and credits for a canceled job. A `gen`
  or `restore` wait whose job is canceled no longer claims the job is still
  running and "will be billed once": it says the job was canceled, exits `1`,
  and under `--json` prints the canceled job.
- **Rust client: `JobHandle::cancel_job()` cancels the job on the server.** It
  returns the canceled job (its `cancellation` says what the provider did and
  what was refunded) and ends a pending `result()` with the new
  `ErrorCode::Canceled`, carrying the server's sentence; a finished job is
  refused with `ErrorCode::JobNotCancellable` and the wait carries on.
  `ClientExt::cancel_job_with_body(id)` does the same without a handle (the
  generated `cancel_job` builder sends a POST the production load balancer
  refuses with `411`). A wait on a job canceled anywhere else now fails with
  `Canceled` instead of `JobFailed`.
- **Deprecated: `JobHandle::cancel()`.** It never canceled anything: it stops
  only the local wait while the job keeps running and is billed. It still
  behaves exactly as before, with a warning pointing at `cancel_job()`.
- **Face check consent for a character's photos.** NOLGIA now compares the
  faces in a character's photos with the images and videos you make only when
  the person in the photos has agreed to it. `nolgia characters create` and
  `nolgia characters update` take `--face-check-consent`: it prints the consent
  wording and a link to the Privacy Policy, then asks you to type `yes`. A run
  without a terminal never assumes the answer: it needs `--yes`, which still
  prints the wording. On `create` the consent needs at least one
  `--reference-asset-id`.
  `nolgia characters update <ID> --withdraw-face-check-consent` turns the
  check off again; the photos stay as references either way. An agent cannot
  give this consent for you (exit `77`). `characters list`, `get`, `create`
  and `update` now say after each character whether the face check is on,
  off, or off and waiting for consent.
- **The Rust client matches today's API contract.** Its types are regenerated
  from the current spec. Besides job cancel and a character's face check, it
  gains the account deletion preview and request, and a video asset's
  `original`: the provider's full-quality file, where the platform re-encoded
  the video so every browser can play it. Nothing you already wrote changes:
  these are additions.

## v0.2.32

- **The Rust client matches today's API contract.** Its types are regenerated
  from the current spec, so a model's published price now carries its display
  name, its maker, a one-line summary and its capability blocks. Nothing you
  already wrote changes: these are additions.

## v0.2.31

- **`cargo add nolgia-client` now runs the whole quickstart, download and all.**
  The crate can fetch a finished asset itself: `client.download(url, path)`
  saves it to disk and `client.download_bytes(url)` returns it in memory, so a
  first Rust program no longer needs an HTTP crate of its own. The download
  streams through a sibling `<path>.part` and is renamed into place only once
  the last byte arrives, so an interrupted video leaves no truncated file that
  looks finished. Your bearer token is sent only when the URL is on the same
  origin as the API — an `asset.signed_url` points at storage and carries its
  own credential, so it is fetched anonymously — and a URL's query string never
  reaches an error message. An expired signed URL now says it expired.
- **An `async fn main` that compiles the first time.** `use nolgia_client::tokio;`
  with `#[tokio::main]` is the short form; `#[nolgia_client::rt::main(crate =
  "nolgia_client::tokio")]` needs no `use` at all, and `rt::block_on` runs one
  future from a synchronous `fn main`. All three are documented on
  `nolgia_client::rt`, along with why the bare `#[nolgia_client::rt::main]`
  cannot work.

## v0.2.30

- **The Linux binaries now run everywhere.** They are statically linked musl
  builds that depend on no system library, so the CLI starts on Debian 12,
  Ubuntu 22.04, Alpine and slim container images — previously it installed and
  then failed with `libdbus-1.so.3: cannot open shared object file` or a glibc
  version error. They ship under `nolgia-<arch>-unknown-linux-musl` and keep the
  historical `-gnu` names as the same bytes. The OS keyring is not compiled into
  them; the default `0600` token file is unchanged, and asking for
  `NOLGIA_TOKEN_STORE=keyring` now says so plainly instead of failing obscurely.
  CI starts every Linux build inside `debian:bookworm-slim`, so this cannot
  regress unnoticed.

## v0.2.29

- **Supported platforms, stated plainly.** macOS binaries are universal and run
  everywhere. Linux binaries require **glibc 2.38 or newer** and the system
  `libdbus-1.so.3` library, so they do not run on Debian 12, Ubuntu 22.04 or
  slim container images; use `cargo install nolgia-cli` there for now.
  The installer no longer reports success when the binary it installed cannot
  start — it prints the loader error and exits non-zero — and a re-run over a
  binary that cannot execute now repairs the install instead of ending
  silently. Static Linux builds that depend on nothing are coming next.
- **A Rust project needs only `cargo add nolgia-client`.** The crate now
  re-exports the async runtime (`nolgia_client::tokio`, plus
  `nolgia_client::rt::block_on` for a synchronous `main`) and `serde_json`
  (`nolgia_client::json!`), and `nolgia_client::client()` builds an
  authenticated client from `NOLGIA_TOKEN`. The first example compiles with no
  second dependency, and a missing token says exactly how to fix it.
- **Install reliably on minimal Debian systems.** Looking up the latest release
  no longer stops the installer with `curl: (23) Failed writing body`.
- **Verify installer downloads.** Releases publish `SHA256SUMS` for all five
  binaries; the installer checks your download with an available SHA-256 tool
  and refuses a mismatch. Older releases without sums still install with a note.
- **Use the CLI immediately after installation.** Every successful installer run,
  including a no-op reinstall, ends with an `export PATH="<PREFIX>:$PATH"` line
  you can run in your current shell.

- **Select response fields and choose an output format.** Use repeatable
  `--field` paths such as `asset.signed_url` or `items[0].id`, and choose pretty
  JSON, aligned tables, or bare values with `--output json|table|value`.
- **Send any API request with `nolgia api`.** Reuse your CLI authentication,
  provide JSON inline, from a file, or on stdin, and select fields from responses.
- **Discover commands with `--help-json`.** Read the full visible command tree,
  flags, aliases, and environment variable names as machine-readable JSON.
- **Inspect a job with `nolgia jobs get <JOB_ID>`.** It reports the same job
  details and moderation information as `nolgia status`.
- **Re-run `nolgia skills install` safely.** Missing packs install, identical
  packs remain unchanged, and differing copies are skipped while the remaining
  packs continue. Use `--force` to replace a differing copy; each pack and the
  summary report what happened.

- **`nolgia gen 3d`** turns one to four photos into a 3D model (GLB).
  Repeat `--input <PATH_OR_UUID>` in front, back, left, right order, or use
  `--image-url`. `--model hunyuan3d-v3` (the server default) costs 21 credits
  textured, `--no-texture` costs 13, `--pbr` adds 9, and extra views add 9 once.
  `--draft` or `--model trellis` costs 2 credits and takes one image.
  `--cost-only` estimates from the live catalog; `--out` downloads to the exact
  path. Supports `--project-id`, repeatable `--tag`, `--no-wait`, and `--timeout`.
- **`.glb` uploads:** `nolgia assets upload model.glb` uses signed uploads with
  `model/gltf-binary` (up to 200 MiB).

## v0.2.28

- **Content-filter blocks read as such, with exit code 65.** When the
  provider's content filter refuses a generation, `gen image|video|audio` and
  `restore video` now print "Blocked by the content filter", the provider's
  reason and what happened to the credits (refunded, charged, or not recorded,
  read from the job's `failure.credits_refunded`), and exit 65 instead of
  reporting the finished job as still running. `wait` and `status` print the
  same message in text mode and keep exit 0; `--json` output carries the job's
  new `failure` object.

- **`nolgia products`** lists, imports, shows and deletes products imported from
  a store link. `import <URL>` fetches a public product page once and stores up
  to eight product images. `--project-id` files them into a project.

- **`nolgia render blocks`** assembles ordered clip and narration pairs into
  one finished video, server side. Each `--pair <video_id>:<audio_id>` is one
  fixed-length block (`--block-seconds`, default 10): a short narration take
  is centered in its block, a longer one is sped up without changing its pitch
  up to 1.25x, and anything longer is refused with the block and both asset ids
  named. Clips are trimmed or hold their last frame to fill the block, and
  their own sound is dropped unless `--keep-video-audio`. `--aspect` picks
  16:9, 9:16 or 1:1, `--name` and `--project` file the result, and `--wait`
  prints the finished video URL. Renders cost no credits.

  Waiting on a render now keeps the handle the way waiting on a job does: if
  the wait times out, is interrupted, or cannot finish for any local reason,
  the render id and the command to check it are printed and the exit status is
  75 (work is live), not a bare failure. This applies to
  `nolgia compositions render --wait` too. A render the server reports as
  failed is still an ordinary failure.

- **`nolgia org switch` and `nolgia org create`** now refuse before any request
  with exit status 77 when an agent runs them, on the NOLGIA Agent's pod,
  with an agent turn credential, or with a declared Hermes surface. Either
  command moves the owner's workspace everywhere at once. The owner switches
  or creates from the account menu on nolgia.ai. Read-only `org` commands are
  unchanged.

## v0.2.27

- **Linux arm64 and Windows arm64 binaries.** The release workflow now builds
  `nolgia-aarch64-unknown-linux-gnu` and `nolgia-aarch64-pc-windows-msvc.exe`
  on native arm64 runners next to the existing targets. `install.sh` picks the
  Linux arm64 binary on `aarch64`/`arm64` machines (and names the Windows
  arm64 `.exe` on Windows), and the npm wrapper downloads the matching asset on
  `linux/arm64` and `win32/arm64`. A release that predates a platform's build
  now fails the installer with a clear message instead of a bare curl error.
  The release workflow can also be dispatched, and runs on pull requests that
  change it, as a dry run that builds every target and publishes nothing.

- **`nolgia jobs list`** lists your jobs newest first, one line each (id,
  status, modality, model, created), filtered with `--status`
  (queued/running/succeeded/failed/canceled) and `--modality`
  (image/video/audio), paged with `--limit` and `--cursor`. `--json` prints
  the whole page, including `total` and `next_cursor`.

- **`nolgia voices list [--model <id>]`** prints the voice ids each
  text-to-speech model publishes in the live catalog, with their labels, so
  `gen audio --voice` no longer means reading `models get` output.

- **`gen image --expand-to <RATIO>`** outpaints the `--input` image to a new
  aspect ratio on `flux-expand`: the source pixels are kept and new content
  is painted into the added margins, so a 16:9 still becomes a 9:16 story
  without regenerating it. `--prompt` is optional there and steers what the
  new area contains; the ratio is checked against the model's catalog entry
  before anything is uploaded.

- **Bundled skills refreshed** (`nolgia skills install`): every pack now says
  when to use it and when not to, the model advice matches the live catalog
  (Seedance 2.5 as the video default, HeyGen Avatar IV for lip sync, voices
  and outpainting), and the MCP endpoint is `https://mcp.nolgia.ai/mcp`. The
  same packs are published as the public NOLGIA skills repository,
  https://github.com/nolgiainc/nolgia-skills.

- **`nolgia motions list`** prints the camera-move library the API serves on
  `GET /motions`: twenty named moves (push-in, pull-back, orbit left and
  right, crane up and down, truck, tracking, zoom, dolly zoom, pan, tilt,
  rack focus, handheld, parallax, drone fly-through, locked off), each with
  a one-line description; `--json` carries every strength's exact prompt
  fragment. **`gen video --motion <id>`** names one on a request, with
  `--motion-strength subtle|medium|strong` (medium when omitted). The server
  appends the move's sentence to your prompt and never replaces it, so the
  prompt is sent exactly as typed; a strength without a move is refused
  before any request is made.

## v0.2.26

- **`nolgia auth login` is easier to follow.** The approval link now comes
  first, since it is what people click, and the CLI opens it in your default
  browser when one is available (`--no-browser` skips that; a machine with no
  opener or no display simply falls back to the printed link). The code sits
  on its own line for the type-it-in case, and on macOS, Windows and a Linux
  desktop it is also placed on the clipboard with the platform's own tool, so
  no new dependency ships for it. While the command waits it shows one status
  line, `Waiting for you to approve in the browser... (expires in M:SS)`,
  redrawn in place on a terminal and printed once when the output is a pipe
  or a log. Approval ends on a single line, `Connected as <email>`, looked up
  the same way `auth status` does; a code that runs out fails with a message
  that says so and how to get a new one. `--json` now keeps stdout for the
  JSON result and moves the narration to stderr. `auth status` is unchanged.

- **`gen image --render-quality`** picks how much detail the model spends
  drawing the image, on the GPT Image models. It is a second axis and not a
  rename of `--quality`: `--quality` is the native/2k/4k upscale ladder, which
  re-renders the finished image larger, while this changes how the picture is
  drawn in the first place. They compose, so `--quality 4k --render-quality
  max` is a real request that pays for both.

  `auto` (the default, and what an omitted flag sends: nothing) is the model's
  own choice at the base rate. `low`, `medium` and `high` spend less and cost
  the same, so they buy speed rather than savings. `xhigh` and `max` add
  credits PER IMAGE, and the CLI prints the adder before it submits rather than
  after you are billed. Both exist only on the GPT Image 2.5 models; asking an
  older id for one is refused by name, with the values it does take, before any
  request goes out.

  `nolgia models get <model>` now prints the ladder with each value's adder, as
  its own block — a quality tier's credits are the whole price of a render, an
  adder is what it puts on top, and one list would invite adding them wrong.

- **`gen image` can edit part of a picture.** `--input` names the image to
  edit (a local file or an asset UUID, sent as `reference_asset_ids` so the
  server re-signs it after a queue backlog) and `--mask` names a PNG whose
  transparent areas are the only pixels the model may repaint. Everything the
  mask leaves opaque is preserved. Only the GPT Image family takes one, and
  the CLI checks the catalog's `inpaint mask` flag before submitting rather
  than after; the mask's format, alpha channel and dimensions are checked on
  the bytes before either file is uploaded, so a mistake costs neither an
  upload nor a round trip. A masked edit costs exactly what an ordinary
  generation on the same model costs.

  `--input` on `gen image` was previously declared and silently ignored.

- **`gen video --audio-ref` reaches lip sync.** It takes an audio asset UUID
  or a local file (uploaded first) and rides as `audio_asset_ids`, which is
  what `heygen-avatar-iv` needs: one portrait as `--input` plus the voice
  track it speaks. The clip is billed on that track's stored duration, so the
  API accepts only an asset it can measure and derives the length itself —
  leave `--duration-seconds` off. A model that takes no reference audio, and a
  lip sync model given none, are both refused by name before the request.
  (#168)

- **`gen video` no longer defaults to a dead route.** With no `--model`, a
  video request went to `fal-ai/kling-video/v3/text-to-video`, whose provider
  account has been empty since 2026-08-30, and surfaced as an upstream
  timeout because the CLI forwards model ids verbatim by design. The default
  is now `seedance-2.5`, the same id the API's own default moved to. The
  bundled `nolgia-platform`, `nolgia-ugc-ads` and `nolgia-video-prompting`
  skills move their Kling routing examples to `minimax-h3`. Kling ids typed
  explicitly are still passed through unchanged.

- **The generated API client is refreshed against the current platform
  contract.** The `nolgia-client` crate now covers the MCP OAuth surface
  (`/.well-known/oauth-authorization-server`, dynamic client registration at
  `/oauth/register`, the authorization request, page and decision endpoints
  under `/oauth/authorize`, token exchange at `/oauth/token` and revocation at
  `/oauth/revoke`), the public model price list at `/pricing/models`, preset
  page editing at `/presets/{slug}/page`, preset launch attribution for
  admins, and the color preset list. Two of those operations accept both a
  form body and a JSON body; the code generator cannot express that yet, so
  `crates/client/build.rs` narrows them to JSON at codegen time while the
  vendored spec stays byte-identical to the published one. Every change is
  additive, so a v0.2.25 client keeps working against the same API.

## v0.2.25

- **The generated API client is refreshed against the current platform
  contract.** No command or flag changed in this release, so the binary
  behaves exactly as v0.2.24 did; what moves is the typed surface the
  `nolgia-client` crate exposes, which had fallen eight spec re-vendors
  behind what the API actually serves. Newly covered: durable share links
  (list, create and revoke a public link for an asset or a render, resolve
  one by token, and read the link-preview metadata a share page needs;
  tokens are stored hashed, so the plaintext token is returned only once, on
  the create response), the credit transaction ledger and its usage summary
  (per-entry wallet, balance after, and model, preset, job, session or member
  attribution, plus totals by day and by kind over a date range), thumbs-up
  and thumbs-down feedback on an agent message, the agent `model_switch`
  state so a brain change still in flight is visible while it runs, motion
  keyframe validation via `POST /motion:validate` (the timeline-motion twin
  of what `nolgia masks validate` already does for masks), and the preset
  page fields `long_description`, `use_cases`, `model_ids` and worked
  `examples`. Every addition is additive: no existing field was removed, and
  nothing became newly required, so a v0.2.24 binary keeps working against
  the same API.
- **`nolgia models list --json` and `nolgia models get --json` now carry the
  per-model prompt caps.** A video model publishes `video.max_prompt_chars`,
  the longest prompt its provider accepts, measured on the prompt the
  provider actually receives after a `--character-id` continuity description
  and any `--shot` segments are folded in; an image model publishes
  `image.negative_prompt_max_length`. Both are absent when only the shared
  request-contract maximum applies. A request over a published cap is
  refused with a `400` naming the limit and your length before any credit
  hold is taken, so an agent that reads these can size a prompt up front
  instead of paying a round trip to discover it. Human output is unchanged.
- **`nolgia-client` builds clean under `-D warnings` again.** The code
  generator emits an unused numeric-default helper for any float property
  carrying a non-zero default, and the motion keyframe anchor is the first
  such property to reach the vendored spec, so a strict build of the crate
  failed on dead code it never wrote. Generated code is now allowed to carry
  it, at the single point the generated module is included and nowhere else
  in the workspace.

## v0.2.24

- **`nolgia compositions`** — assemble clips into a Studio timeline and render
  one finished video, the step the film/agent pipeline was missing (`gen`
  makes clips and `projects` groups them into a folder, but neither sequences
  a timeline or exports a single cut). `create --name <n> --clip <id> --clip
  <id> [--project <id>] [--render] [--wait]` resolves each clip's duration from
  its asset, authors a renderer-honored `index.html` timeline (one media
  element per clip, back to back, `asset:<uuid>` refs, each clip's audio kept
  unless `--mute`; canvas via `--width`/`--height`, default 1920x1080),
  uploads it, and with `--render --wait` renders it and resolves the finished
  MP4 asset. `render <composition_id> [--wait]` renders an existing
  composition; `status <render_id>` shows one render's status; `list`/`get`
  browse compositions. Renders have no server long-poll, so `--wait` is a
  client-side poll over `GET /renders/{id}` with `--timeout`/`--poll-interval`,
  and the render id prints on submit so a timeout never loses in-flight work.
  The bundled `nolgia-platform`, `nolgia-ugc-ads`, and `nolgia-video-prompting`
  skills now teach the assemble-and-render step and require a succeeded render
  (a named finished asset) before a video is reported done — a project folder
  of clips is not a deliverable.
- **`nolgia org` (alias `nolgia workspace`)**: organization workspace commands
  for Team and Enterprise plans. `list` shows every organization you belong
  to with your role and the active one marked; `status` shows the active
  context (or "Personal space") plus the effective plan, with seats and seat
  limit in an organization; `switch <slug|id|personal>` moves the server-side
  active context (`PUT /me/active-organization`), so the web app, MCP and
  every PAT follow it, and refuses an organization you are not a member of;
  `create <name> [--slug]` starts a team organization you own; `members`,
  `invite <email> --role <admin|billing|member|viewer>` and `credits` address
  the active organization or the one named by `--org <slug|id>` /
  `NOLGIA_ORG` without switching context. `invite` prints the accept link
  exactly once and never writes the invite token anywhere else. Every
  subcommand supports `--json`. Help text states the credit rule: in an
  organization context generations spend the organization's shared pool
  (device login and PATs alike); in the personal space a PAT still draws only
  from the API top-up pool.
- **`nolgia auth status`** gains an `Organization:` line (active organization
  and role, or "Personal space") and an `organization` field in `--json`.
  With `--json` the command now emits a single JSON document; it used to
  print a text line before it.

- **`nolgia masks`** — per-clip timeline masks (Premiere-style Opacity masks)
  for Studio compositions. `validate <MASK>` runs the platform's mask
  sanitizer over inline JSON, `@path/to/mask.json`, or `-` (stdin) via the
  public `POST /masks:validate` and prints the canonical sparse mask the
  renderer would draw — or `null`, saying whether that is the identity (the
  overlay's explicit CLEAR) or an undrawable mask — followed by one
  `<path>: <message>` line per clamped, dropped, or undrawable field;
  `--strict` exits 1 when there is any problem, so agents can use it as a
  lint gate before a composition push. `--json` prints the raw
  `MaskValidation`. `example rectangle|ellipse|polygon` prints a
  contract-true starter mask offline (no login, no request) to paste into a
  `data-mask` attribute or an overlay `mask` field.
- Re-vendored the OpenAPI spec with the nolgia-api timeline-mask contract
  (`/masks:validate`, `Mask`, `MaskShape`, `MaskPoint`, `MaskProblem`,
  `MaskValidateRequest`, `MaskValidation` schemas, `Masks` tag).

## v0.2.23

- **`nolgia ability install` works again.** Every install from a released CLI
  failed with a bare `411 Length Required`: the OpenAPI operation declares no
  request body, so the generated client sent a bodyless POST with no
  `Content-Length` header, and the production load balancer rejects that
  before the API ever sees the request. The CLI now sends an explicit empty
  JSON object (`{}`) — a sized body, so the header is emitted — and install
  refusals (not entitled, unknown slug, already installed) now render the
  server's own explanation instead of an opaque HTTP dump.
- **New `--character-id` on `nolgia gen video`.** Binds the clip to one of
  your characters (`nolgia characters list`): the character's primary
  reference is attached as an element reference (taking the next `@Image`
  slot after any `--element` images) and its canonical description rides
  into the prompt verbatim, keeping the character consistent between a still
  and a clip. Needs a model with room for one more element reference
  (`nolgia models get <model>`).
- **New `--face-reference-asset-id`, `--aura`, and `--character-id` on
  `nolgia gen image`.** A face reference conditions the render on the face
  in one of your image assets and is subject to the ArcFace identity
  acceptance gate once the scoring runtime is enabled. `--aura true|false`
  opts the render in or out of Aura, the character engine; omit the flag for
  the server's default — ON for prompts that read as a person subject on
  compatible models, OFF otherwise — and an explicit `false` always wins.
  `--character-id` renders a stored character (its primary reference becomes
  the face reference, its canonical description joins the prompt); it cannot
  be combined with `--face-reference-asset-id`, exactly as the API refuses
  two competing identities rather than silently picking one.

## v0.2.22

- **New `--source-width` / `--source-height`, and Topaz restores need them.**
  The `topaz-*` engines derive the output frame from the source's own aspect
  ratio, so the API refuses to guess a 16:9 frame — guessing would both reshape
  the footage and misprice the job. It reads the geometry from the asset's
  stored metadata when it is there, but many assets do not carry it, and until
  now the CLI had no way to supply it: `nolgia restore video --model topaz-*`
  on such an asset failed with `source_width and source_height are required`
  and no flag to answer it. A declared pair also WINS over stored metadata, so
  this is how to correct an asset whose dimensions were never backfilled.
  Optional on `seedvr2-restore`. The two must be given together — one without
  the other cannot describe a frame, and the parser refuses it before any
  request or upload happens.

## v0.2.21

- **The twelve Topaz master upscalers join `nolgia restore video`.** Same
  command, same flags: `--model topaz-proteus` (general live action),
  `topaz-rhea` (texture), `topaz-iris` (faces), `topaz-nyx` (denoise plus
  detail), `topaz-theia` (fine detail), `topaz-artemis` (high-quality
  restore), `topaz-gaia` (CG and animation), `topaz-dione` (interlaced), or
  the generative `topaz-starlight-fast`, `topaz-starlight`, `topaz-wonder`,
  `topaz-hyperion`. `--quality` gains a `4320p` (8K) rung on the eight classic
  engines and on `topaz-starlight-fast`; the generative trio tops out at
  2160p. Tiers and per-tier credit rates are per-model — read them from
  `nolgia models get <model>` — and the API is the one that refuses a tier a
  model does not publish, so the CLI never rejects a combination the platform
  would have run. `--noise-scale` remains a `seedvr2-restore` control; the
  Topaz engines take the engine choice and the tier as their whole input.
- **New `--source-fps`, and it is required on every `topaz-*` engine.** Those
  engines bill per output frame, so a 60 fps clip costs twice a 30 fps clip of
  the same length, and their rates price the 30 fps basis exactly with no
  headroom to absorb an undeclared faster source. The server refuses to guess a
  rate it cannot measure, so a `topaz-*` restore without this flag is rejected
  rather than under-reserved. Values at or below 30 bill at the 30 fps basis,
  so declaring a slower rate never buys a discount; above 60 is refused.
  Optional on `seedvr2-restore`.

## v0.2.20

- **New `nolgia restore video`: the AI footage-restorer lane.** Re-renders
  existing footage with de-noise, de-haze, detail recovery and up-res to a
  target resolution tier (`--quality 720p|1080p|1440p|2160p`, default 1080p on
  `seedvr2-restore`). `--input` takes a video asset UUID, a local file
  (uploaded first), or a raw https URL; URL and local-file sources need
  `--duration-seconds` (it prices the job, and a fresh upload's duration is
  probed asynchronously, so it is not known at submit time; existing assets
  bill from stored metadata). Every client-side check runs before a local file
  is uploaded, so a rejected option cannot cost an upload. `--noise-scale`
  tunes detail injection. Restore models take no prompt, and `--model` forwards
  any id verbatim (the NOL-439 rule), so future restore drivers work without a
  CLI re-release.
- `nolgia models list`/`get` now mark restore-lane models with `restore` in
  their capability column, so the lane is visible without `--json`.
- A duplicate-submission (`409`) recovery block now names the command that
  submitted (`nolgia restore video ... --idempotency-key <new-value>`) instead
  of always suggesting `nolgia gen ...`.
- **`gen video --cost-only` now reflects the audio flag.** Video models whose
  provider charges extra for a soundtrack carry an `audio_surcharge` on
  `GET /models`; asking for a silent clip with `--generate-audio false` is
  charged `credits - audio_surcharge`. The estimate now subtracts the surcharge
  from the per-baseline rate *before* duration scaling, matching the server's
  order of operations, so a quoted silent clip matches what is actually billed.
  Audio is on by default, so default quotes are unchanged; Kling v3 is the only
  family carrying a nonzero surcharge today (720p 32 credits with audio vs 21
  silent, 1080p 42 vs 28, 4k 158 vs 110).
- Re-vendored the OpenAPI spec so the generated client carries `audio_surcharge`
  on `ModelCost` and `QualityOption`.

## v0.2.19

- **`gen video/image/audio --model` now accepts any model id and lets the API
  validate it.** The `--model` args used to validate against the generated,
  closed `{Video,Image,Audio}Model` enums, which only track the vendored
  OpenAPI spec — and the spec reaches users only through a release. So any model
  the API added after the last released binary was cut was rejected at argument
  parsing, even though the raw API accepted it (NOL-439):

  ```
  error: invalid value 'flux-3-video' for '--model <MODEL>': invalid value
  ```

  while `POST /generate/video {model: flux-3-video}` succeeded. The request-body
  model selectors are now relaxed to plain strings at codegen and the `--model`
  args are typed as `String`, so the id is forwarded verbatim and validated
  server-side. A model the server rejects still fails legibly via the API's RFC
  7807 response. This fixes the whole class: adopting a future model no longer
  needs a CLI re-release.

- Re-vendored the OpenAPI spec from nolgia-api (#85–#93).

## v0.2.18

- **A job the server accepted is never lost again — and a wait timeout no
  longer reads as a failure.** These were the two behaviours that made a human
  re-run a generation and pay for it twice (NOL-344 cost 84 credits exactly
  this way).

  Previously, if anything went wrong after a submission had already succeeded,
  the CLI printed a transport error and **no job id** — so the command looked
  like it had failed *before* submitting, and re-running was the natural
  response. And a `408` from `GET /jobs/{id}/wait`, which only means the
  server's long-poll window closed while the job kept running, surfaced as:

  ```
  Error: waiting for generation job

  Caused by:
      Unexpected Response: Response { url: "…/wait?timeout_seconds=300", status: 408, … }
  ```

  Nothing had failed, but the word `Error:` is the strongest possible prompt to
  try again.

  Four endings now deliver the same fact — *work is live under this id, follow
  it, do not re-submit*:

  ```
  still running after 300s — job 60893909-3123-42bd-b04f-ed946b136c0f
    Nothing failed. The server's long-poll window closed while the job was
    still running — the job was not cancelled and is still being worked on.
    It will be billed once, whether or not you keep waiting. Re-running this
    command would start a second job.
      nolgia wait 60893909-…    # keep waiting for it
      nolgia status 60893909-…  # check it once
  ```

  - `gen` now prints the job id on stderr the moment the server accepts it,
    before any waiting begins. This is the robust half: an error path can only
    speak if the process lives long enough to reach it, and in the incident it
    did not. The line is already in the operator's scrollback even if the CLI
    is killed outright or the pipe is torn down.
  - Ctrl-C after submission, and any other post-submission failure, report the
    job id and how to follow it instead of a bare error.
  - A duplicate submission — refused by the API with `409` since NOL-344 — is
    rendered as the job that already exists, restating the API's advice as
    commands a shell can actually run (the server says "check it with
    `GET /jobs/{id}`", which is true and unusable at a prompt).
  - `gen audio` refusals go through the RFC 7807 handler like `image` and
    `video` already did; they previously surfaced as raw `Unexpected Response`
    debug dumps. `nolgia status` likewise no longer dumps a raw response on a
    404.

  **New exit code `75`** (sysexits `EX_TEMPFAIL`) means "a job is live; do not
  re-run" and is used for all four cases above. It replaces exit `1` *only*
  there; every other failure still exits `1` with the same `Error:` text as
  before. This also makes the situation machine-readable for the first time:
  a `408` was previously indistinguishable from a genuine failure, which is
  why nolgia-agent's CLI backend could not implement the "keep polling"
  contract its SDK backend has always had. Under `--json`, stdout carries a
  document (`job_id`, `outcome`, `billed_twice`, `follow_up`) while the human
  block goes to stderr, so a program's stdout stays parseable.

- **`--idempotency-key` (also `NOLGIA_IDEMPOTENCY_KEY`).** The API's duplicate
  guard fingerprints the request body, so a *deliberate* second take of an
  identical prompt is refused too; the documented escape hatch is an
  `Idempotency-Key` header, which the CLI previously had no way to send — the
  header is accepted by the API but is not declared in the OpenAPI spec, so the
  generated client emits no parameter for it. Passing a fresh key runs an
  identical request again on purpose; reusing one collapses a client's own
  retries into a single job.

## v0.2.17

- **The model catalog no longer fails to parse because the API added a value
  this CLI has never heard of.** Generated response types treated every
  OpenAPI `enum` as a closed set, so a single unrecognised value failed the
  whole payload:

  ```
  unknown variant `3:1`, expected one of `16:9`, `9:16`, `1:1`, …
  ```

  `models list`, `models get`, `gen video --cost-only` and every capability
  precheck fetch `GET /models` before doing anything else, so one unknown
  aspect ratio took out jobs that never mentioned an aspect ratio — a startup
  failure rather than a submission failure. This is the third occurrence of
  the same shape (NOL-48, NOL-69, NOL-351); the first two were fixed by
  re-vendoring the spec, which repairs only binaries built afterwards and has
  never prevented the next one.

  Enums the client only ever *receives* are now generated as plain strings, so
  an unknown value parses and is preserved verbatim — a ratio this build
  cannot offer is still a ratio it can list. Enums the client *sends* are
  unchanged and still validated client-side, so `--aspect-ratio` still names
  every accepted value on a miss.

  Behaviour change: `nolgia models get <id>` prints `modality: video` rather
  than `modality: Video`, matching `models list` and the `--json` output. JSON
  output is otherwise unchanged — the same wire strings, at the same keys.

## v0.2.16

- **`--shot` no longer submits a contradictory `duration_seconds`, which was
  400-ing every multi-shot job.** `duration_seconds` is declared `default: 5`
  in the OpenAPI spec — a description of what the *server* does when the field
  is absent. The generated client materialized that default into a
  non-`Option` field with no `skip_serializing_if`, so every request carried
  `duration_seconds: 5` whether or not the caller asked for it, and the CLI had
  no way to express "absent" at all. Any job whose `--shot` durations summed to
  something other than 5 was rejected:

  ```
  400 duration_seconds (5) must equal the sum of shot durations (10) — or omit it
  ```

  That is every multi-shot job at the film pipeline's default 12s batch, so the
  `short-film` preset — featured on the landing rail — could not run and had
  never once completed. `--cost-only` was unaffected (it sums the shots
  locally), which is why the defect never surfaced during estimation.

  The client now omits `duration_seconds` entirely unless the caller passed
  `--duration-seconds`, letting the server derive the length: the shot sum when
  shots are given, its own 5s default when they are not. Passing
  `--duration-seconds` alongside `--shot` is still allowed when it *equals* the
  shot sum (the API accepts that, and the nolgia-agent film pipeline relies on
  it); a value that contradicts the shots is now refused client-side, naming
  both numbers, before any asset upload or API call happens (NOL-342).

- **`nolgia gen image` can now request an aspect ratio.** `gen video` has had
  `--aspect-ratio` all along; `gen image` had no way to ask for anything but
  the model's native default, and putting "vertical 9:16" in the prompt does
  not work (flux-pro returned 512x512, gpt-image-2 returned 1024x1024). The
  three vertical UGC presets therefore had to generate square and crop in
  ffmpeg, discarding ~44% of the frame, handing the composition to whoever
  wrote the crop, and — on a 512x512 source — yielding a 288x512 image that
  Kling rejects outright with `Image pixel is invalid`.

  `--aspect-ratio` maps to the API's `aspect_ratio` field, whose vocabulary is
  ratios (`9:16`, `16:9`, `1:1`, …), *not* the `image_size` aliases
  (`portrait_16_9`). The two are different knobs; the API prefers
  `aspect_ratio` and validates it per-model, while `image_size` only expresses
  the 16:9/4:3/1:1 families.

  Bad values fail fast with a useful message instead of a server 400. A value
  outside the enum lists every real ratio and points out the alias confusion; a
  ratio the selected model does not publish is caught before the request is
  sent and lists that model's actual options, taken from `image.aspect_ratios`
  on `GET /models` — the same list the API validates against. `nolgia models
  get <model>` and `models list` now show that list, which they previously
  rendered nothing of for image models (NOL-345).

## v0.2.15

- **Security: `--help` no longer prints the values of the environment
  variables it reads.** clap's default rendering for an `env`-backed argument
  shows the *resolved value* of the variable, so on any machine with
  `NOLGIA_TOKEN` exported, `nolgia --help` printed the token inline in its
  options block (`--token <TOKEN>  [env: NOLGIA_TOKEN=...]`). Help output is
  the least-guarded text in a system — it lands in terminal scrollback, CI
  logs, agent transcripts, screenshots and bug reports — so this defeated the
  rest of the CLI's secret handling. Both env-backed globals (`--token` /
  `NOLGIA_TOKEN` and `--api-url` / `NOLGIA_API_URL`) now carry
  `hide_env_values`: help still names the variable, so the flag stays
  discoverable, but never shows what it holds (NOL-317).

  Two regression guards ship with the fix. A structural test walks the entire
  clap command tree and fails if *any* env-backed argument — including ones
  added in future, anywhere in the tree — is missing `hide_env_values`. A
  black-box test renders the real binary's help with both variables set to
  sentinel values and asserts neither value appears.

  Anyone who ran `nolgia --help` with a real token exported on a released
  build up to and including v0.2.14 should treat that token as disclosed and
  rotate it.

- **Housekeeping: version metadata now matches the tag.** The v0.2.13 and
  v0.2.14 tags were cut on trees whose manifests still read 0.2.12, so their
  npm publish step failed the tag/version check and neither crates.io nor npm
  ever received them; the binaries attached to those two GitHub releases also
  self-report `0.2.12`. This release carries the correct version in every
  manifest, so it is the first publish since v0.2.12 to reach crates.io and
  npm — and it includes the vendored-spec work that was intended for v0.2.13
  and v0.2.14 (MiniMax models, model-specific image aspect ratios, color
  presets, `start_frame_required`).

## v0.2.12

- **`nolgia assets upload` now accepts video and audio, not just images.**
  Previously the command only handled `png`/`jpeg`/`webp` via the base64
  `POST /assets` path, so an agent or preset workflow could never deliver its
  final stitched master — the finished MP4 stayed pod-local while only the
  component clips reached the Library (NOL-109). Video (`mp4`/`mov`/`webm`) and
  audio (`mp3`/`wav`/`ogg`/`m4a`) now upload through the signed-upload flow
  (`POST /assets/uploads` → direct PUT to storage → `POST
  /assets/uploads/{id}/complete`), so the bytes stream straight to storage
  without the base64 JSON size limit. Images keep their existing base64 path
  unchanged; unknown extensions fail fast with the supported list.

## v0.2.11

- **Fix: `models list` / `models get` against the live API.** nolgia-api#158
  added an `image` capabilities field to `GET /models`; released CLIs rejected
  the whole catalog with `unknown field 'image'` because their vendored spec
  predated it. This release ships the current spec (including the new
  `image.aspect_ratios` capability surface).
- **Hardening: unknown response fields no longer break the CLI.** The
  generated client used to compile `additionalProperties: false` into
  `deny_unknown_fields`, so every additive API field broke released binaries.
  Codegen now strips that strictness from response deserialization — future
  additive fields are ignored instead of fatal. Covered by a regression test
  that parses a catalog payload carrying unknown fields at every level.

## v0.2.10

- **`nolgia color-presets`** — the built-in color-grade preset looks for
  Studio compositions. `list` prints the catalog (slug, name, description;
  `--json` includes the manifest version), and `cube <slug> [-o FILE]`
  downloads a preset's 33-point `.cube` LUT (stdout by default, so it pipes
  straight into grading tools). Both endpoints are public — no login needed —
  and unknown slugs surface the server's 404 detail verbatim.
- Re-vendored the OpenAPI spec with the nolgia-api color-grade contract
  (`/color-presets`, `/color-presets/{slug}/cube`, `ColorPreset*` schemas).

## v0.2.9

- **`gen image|video|audio --project-id <uuid>`** files the generated asset
  into a project directly at submit time (`nolgia projects list` for ids),
  and `assets upload` gains the same flag.

## v0.2.8

### Fixed

- **`nolgia ability install` now uses POST (was PUT).** The 0.2.7 binary sent
  a `PUT` with an empty body, which the API rejected (411/405), so ability
  install was broken. Re-vendored the OpenAPI spec so the generated client
  uses `POST` for the install endpoint.

### Added

- **Quality tiers**: `gen video` and `gen image` gain `--quality` for
  model-specific resolution tiers (e.g. `720p`/`1080p`/`4k` on Seedance 2.0
  Pro; premium tiers cost more). `gen video --cost-only` prices the selected
  tier, and unknown tiers fail fast with the model's available tiers and
  per-tier credits (premium marked) from the live catalog.
- **Reference-to-video (Seedance 2.0 Pro)**: `gen video` gains `--video-ref`
  (reference video asset id, up to 3; MP4/MOV, 480p–720p, 2–15s and 50MB
  combined), `--element` (element/reference image asset id, up to 9),
  `--bitrate standard|high`, and `--end-frame` (image asset UUID or local
  file; requires `--input`) for start+end frame pinning. Reference/quality
  flags are pre-validated against the model's published capabilities where
  cheap, and server-side capability 400s are surfaced verbatim.
- **`assets frame <id> [--at SECONDS|--last] [--out FILE]`** extracts a still
  frame from a video asset as a new image asset (omit `--at` for the last
  frame — handy as the `--input` of a follow-up clip).
- **`models list`/`get` show quality tiers and reference capabilities**
  (per-tier credits with default/premium markers, start/end frame support,
  video/element/audio reference caps, bitrate modes).
- **No more keychain password prompts**: login tokens now default to a
  `0600` file at `~/.config/nolgia/tokens.json` (like `gh`/`gcloud`)
  instead of the OS keyring. On macOS, keychain items are ACL'd to the
  exact binary that created them, so every upgrade/reinstall re-triggered
  a "nolgia wants to use your login keychain" password prompt on every
  command. Existing keyring tokens are migrated with a single one-time
  read (the keyring item is left in place). `NOLGIA_TOKEN_STORE=keyring`
  restores the old behavior; `NOLGIA_TOKEN_STORE=file` skips even the
  one-time migration read.
- **Installer never needs a password**: `install.sh` now defaults to
  `~/.local/bin` (falling back to `~/bin`) instead of preferring
  `/usr/local/bin`, appends the `export PATH=...` line to your shell
  profile when the install dir is not on `PATH` (off-PATH installs looked
  "not installed" to tooling, causing endless re-install prompts), and is
  idempotent — re-running with the requested version already installed is
  a no-op with no download. `--system` opts in to `/usr/local/bin`.
- **`projects create`/`update` gain `--auto-tag`** (repeatable, up to 10) so
  new assets carrying a matching tag are auto-added to the project. `update`
  also gains `--clear-auto-tags` to empty the set. This resyncs the vendored
  OpenAPI spec with the current nolgia-api contract, which added `auto_tags`.
- **`assets tag --clear` fix**: the regenerated client drops empty arrays on
  serialization, so `--clear` now sends `{"tags": []}` via a raw request helper
  (`ClientExt::clear_asset_tags`) to actually clear the tag set server-side.
- **Spec drift is now gated in CI.** A `spec-check` job fails the build if
  `crates/client/openapi.yaml` drifts from the canonical nolgia-api contract
  (fetched from the public docs endpoint). A `revendor-spec` workflow
  (repository_dispatch `openapi-updated` + manual + nightly) re-vendors the
  spec and opens a PR when it changes. `build.rs` no longer silently prefers a
  sibling `nolgia-api` checkout — that dev convenience is now opt-in via
  `NOLGIA_USE_SIBLING_SPEC=1`, so CI always uses the vendored spec.

## v0.2.7

- **`nolgia skill` renamed to `nolgia ability`** — the marketplace command for
  Hermes agents (`list`, `show`, `installed`, `install`, `uninstall`, `sync`,
  `init`, `pack`, `publish`) now lives under `nolgia ability`, mirroring the
  API's `/abilities` surface. The old `nolgia skill` command is **removed** with
  no alias. The generated API client targets `/abilities` and `Ability*` types.
- Ability packages use **`ability.json`** as the manifest — `ability init`
  scaffolds it, and `ability pack`/`ability publish` read and emit it. The synced
  install marker is now `.nolgia-ability.json`. (The on-disk install root stays
  `$HERMES_HOME/skills/` and per-package instructions stay in `SKILL.md`, for
  compatibility with existing agent pods.)
- Unrelated: `nolgia skills` (the bundled AI-agent SKILL.md packs) is a separate
  feature and is unchanged.

## v0.2.6

- **Skill authoring in the CLI** — `nolgia skill init <slug>` scaffolds an
  authoring directory (skill.json manifest, SKILL.md template, `payload/`
  for code), and `nolgia skill pack <dir>` validates the manifest and
  assembles the exact package layout `skill publish` consumes. Both work
  offline; the loop is init -> pack -> publish.
- Optional `python_requirements` manifest field (pip requirement strings)
  is validated by `skill pack` and passed through to the marketplace on
  publish.

## v0.2.5

- npm and crates.io publishing move to OIDC Trusted Publishing: releases
  publish tokenlessly (with npm build provenance), and the `NPM_TOKEN`
  and `CARGO_REGISTRY_TOKEN` secrets are retired.
- Repository moved to the `nolgiainc` GitHub org. Install URLs, the
  Homebrew tap (`nolgiainc/nolgia`), and the release/update endpoints now
  point at `nolgiainc`; old `nolgiacorp` URLs redirect.

## v0.2.4

- `characters` and `projects` commands, and asset tagging (`assets tag`).

## v0.2.3

- Full package documentation on the npm registry page for `@nolgia/cli`
- The crates.io publish step now skips versions that are already
  uploaded, so partial releases can be re-run safely
- First crates.io publish of the `nolgia-cli` binary crate (the name
  had a reuse cooldown during the v0.2.2 release)

## v0.2.2

- **New install paths** — `npm install -g @nolgia/cli` and a shell installer
  (`curl -fsSL https://raw.githubusercontent.com/nolgiainc/nolgia-cli/main/install.sh | bash`)
  alongside Homebrew, crates.io, and prebuilt binaries.
- **Daily update check** — the CLI prints a once-a-day upgrade hint matched
  to how it was installed (suppressed for `--json`, pipes, CI, agents, and
  `NOLGIA_NO_UPDATE_CHECK`).
- **Image-input capability** — `nolgia models list|get` now surface which
  video models accept a start image (`gen video --input`).

## v0.2.1

- **`nolgia assets upload <file>`** — upload a png/jpeg/webp once and get a
  reusable asset id for `gen video --input <uuid>` (no more re-uploading
  references per generation).
- **`nolgia gen audio --voice <id>`** — pick a TTS voice (discover them via
  `nolgia models get <model>`).
- The nolgia-agent film pipeline now drives the platform exclusively
  through this CLI.

## v0.2.0

The multi-shot and agents release.

- **Multi-shot video** — repeatable `--shot "SECONDS:PROMPT|AUDIO"` (up to 8)
  turns one generation into a cut sequence; the platform composes it and
  derives the clip duration. Best on Seedance v2 Pro with
  `--generate-audio true` for a native soundtrack.
- **Full video controls** — `--aspect-ratio`, `--duration-seconds`, `--seed`,
  `--negative-prompt`, `--generate-audio`; `--input` now accepts a local
  image (auto-uploaded) or the UUID of any previous asset for reusable
  character/product references.
- **Live model catalog** — `nolgia models list|get`: models, capabilities,
  and credit pricing straight from the server; new models appear without a
  CLI update.
- **Know the cost first** — `nolgia gen video ... --cost-only` prints the
  credit estimate without creating a job.
- **Agent skills** — the binary bundles SKILL.md packs that teach AI agents
  the platform: `nolgia skills list|show|install` (targets: Claude Code
  user/project, hermes, custom dir).
- **Agent-aware** — requests carry an `X-Nolgia-Surface` header
  (claude-code / codex / hermes / cli, override with `NOLGIA_SURFACE`);
  `nolgia auth token` prints the active bearer for scripts.
- **Shell completions** — `nolgia completion bash|zsh|fish|powershell`.
- CI now runs tests/clippy/fmt on every pull request.

## v0.1.1

First public release — available via Homebrew (`brew tap nolgiainc/nolgia`),
crates.io (`cargo install nolgia-cli`), and prebuilt binaries.

- **Sign in from the terminal** — `nolgia auth login` runs a browser
  device-code flow; tokens live in your system keyring and refresh
  automatically. Personal Access Tokens (`nolgia pat create`) cover scripts,
  CI, and agents.
- **Generate media** — `nolgia gen image|audio|video` with model selection,
  image-to-video via `--input`, and `--out` to save results locally.
- **Track and manage work** — `nolgia status` / `nolgia wait` for jobs;
  `nolgia assets list|get|delete` for your library.
- **Billing at a glance** — `nolgia billing subscription`, credit pool
  balances with `nolgia billing credits`, and a Stripe portal deep-link.
- **Script-friendly** — every command supports `--json`.

## v0.1.0

Initial tagged build (GitHub Releases binaries only).
