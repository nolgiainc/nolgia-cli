---
name: nolgia-platform
description: "Generate images, video, audio, and 3D models on the NOLGIA platform with the `nolgia` CLI or the NOLGIA MCP server (https://mcp.nolgia.ai/mcp): auth, model choice from the live catalog, async jobs, reference images, outpainting, voices, credits, and failure recovery. Use when: the user asks for AI-generated media and NOLGIA is available, e.g. 'generate an image', 'make a video', 'animate this photo', 'extend this image to 9:16', 'make a voiceover', 'check my jobs', or 'assemble these clips into one video', or 'do my DIT / offload and verify these cards / rename the footage'. NOT for: directing craft and multi-shot planning (use nolgia-video-prompting), vertical UGC ad production (use nolgia-ugc-ads), or editing media locally without the platform."
version: 1.11.5
author: NOLGIA
license: MIT
metadata:
  tags: [nolgia, video-generation, image-generation, audio-generation, cli, mcp]
  related_skills: [nolgia-video-prompting, nolgia-ugc-ads]
---

# NOLGIA Platform

NOLGIA generates images, video (with native audio), audio/TTS, and 3D models through
one API. Two ways in from an agent:

- **CLI** (this skill's default): `nolgia`. Add `--json` for machine
  output. Install one of: `brew install nolgiainc/nolgia/nolgia`,
  `npm install -g @nolgia/cli`,
  `curl -fsSL https://raw.githubusercontent.com/nolgiainc/nolgia-cli/main/install.sh | bash`,
  or `cargo install nolgia-cli`.
- **MCP**: `https://mcp.nolgia.ai/mcp` (Streamable HTTP, `Authorization:
  Bearer <token>`). Tools `nolgia_text_to_image`, `nolgia_image_to_image`,
  `nolgia_text_to_video`, `nolgia_image_to_video`, `nolgia_text_to_audio`,
  `nolgia_list_models`, `nolgia_list_jobs`, `nolgia_list_assets`,
  `nolgia_get_asset`, `nolgia_get_account`, plus characters, projects and
  presets. The same catalog and rules as the CLI flags below.

## Auth

```bash
export NOLGIA_TOKEN=nol_...   # PAT from nolgia.ai/settings/api-tokens (spends API credits)
nolgia auth status            # verify: prints "email (tier)"
# interactive alternative: nolgia auth login  (device flow)
```

`NOLGIA_API_URL=https://api.stg.nolgia.ai` targets staging: use it for
experiments, production for deliverables.

## The catalog is the source of truth

Never guess a model id, a ratio, a tier or a price. Read them live:

```bash
nolgia models list --modality video      # ids, durations, ratios, credits
nolgia models get seedance-2.5           # one model: tiers, references, ratios
nolgia voices list --model <tts model>   # voice ids for --voice
```

## Generate

```bash
# Image (prints the signed URL; --out saves it, renamed to the real format
# when the extension is wrong, e.g. .png -> .jpg). Default model: auto (NOLGIA
# picks, as on the website: words and most pictures on GPT Image 2.6 Flare, 11
# credits; a photo of people or a picture made from --input images on Seedream
# 5.5, 2 plus 1 per started three images; a --mask on GPT Image 2.5 Flare, 8).
# The job names the pick.
nolgia gen image --prompt "isometric server room, dramatic lighting" --out img.png

# 3D (GLB): 1 to 4 photos; --draft costs 2 credits. Estimate with --cost-only.
nolgia gen 3d --input front.png --out model.glb

# Video (async job; waits by default, --no-wait returns the job id).
# Default model: seedance-2.5.
nolgia gen video --prompt "drone shot over a rocky coastline at dawn" \
  --duration-seconds 10 --aspect-ratio 16:9 --out clip.mp4

# Image-to-video (character/product consistency): --input uploads the file.
# Needs a model that takes a start image (`nolgia models get <model>`).
nolgia gen video --model minimax-h3 \
  --input portrait.png --prompt "she turns to camera and smiles" --out talk.mp4

# Reference-to-video (remix existing footage; Seedance 2.0 Pro):
# --video-ref = video asset UUID (up to 3; MP4/MOV, 480p-720p, 2-15s and
# 50MB combined; this model REQUIRES at least one), --element = image
# asset UUID (up to the model's element_refs_max: 30 on seedance-2.5). Address them as @Video1.. / @Image1..
nolgia gen video --model fal-ai/bytedance/seedance/v2/pro/reference-to-video \
  --video-ref <video asset uuid> --element <image asset uuid> \
  --prompt "@Video1 restaged in the style of @Image1" \
  --quality 1080p --bitrate high --out remix.mp4

# One subject reference on seedance-2.5 and no --duration-seconds: the clip
# renders the reference's length, counted to the nearest second (the CLI
# prints the length it chose). Pass --duration-seconds to pick another.
nolgia gen video --video-ref <video asset uuid> --element <image asset uuid> \
  --prompt "@Image1 performs the dance in @Video1" --out dance.mp4

# Background removal takes NO prompt, only --input (`remove background` in
# `nolgia models list`): a transparent PNG, or a WebM with alpha for video.
nolgia gen image --model remove-background --input product.jpg --out cutout.png
nolgia gen video --model remove-background-video --input <video asset uuid> \
  --out cutout.webm

# Outpaint: grow an image you already have to a new ratio (flux-expand).
# Keeps the source pixels and paints the added margins; --prompt is optional.
nolgia gen image --expand-to 9:16 --input still.png \
  --prompt "more of the sandy beach" --out vertical.png

# Speech: pick a voice, then generate. Music/SFX models take no voice.
nolgia voices list --model fal-ai/elevenlabs/tts/eleven-v3
nolgia gen audio --model fal-ai/elevenlabs/tts/eleven-v3 --voice <voice id> \
  --prompt "Welcome back. Here is what changed this week." --out vo.mp3
nolgia gen audio --prompt "warm lofi beat, vinyl crackle" --out bed.mp3
```

`--quality` selects a model-specific resolution tier (premium tiers cost
more; tiers and per-tier credits in `nolgia models get <model>`;
`--cost-only` prices the request without submitting it). `--end-frame
<image asset uuid|file>` pins the final frame next to `--input` on models
with end-frame support, and `nolgia assets frame <video asset id> [--at
SECONDS]` extracts a still (default: last frame) to chain clips.

## Video model selection (credits differ several times over)

| Model | Duration | Best for |
|---|---|---|
| `seedance-2.5` (default) | 4-30s | general cinematic video, and live action people in films, commercials and music videos at 720p with reference elements (`--element`), dialogue included (one voice `--audio-ref` per speaker) |
| `minimax-h3` | 4-15s | a music video's sung close up at 768p, lip synced to the song slice (`--audio-ref`); its stream is bitrate starved at 768p and 2k, so never for dialogue or any other shot |
| `fal-ai/bytedance/seedance/v2/pro/text-to-video` | 4-15s | **multi-shot** (`--shot`), native audio |
| `omni-1.2-flash` | 3-15s | Google's video model: one short clip with native audio and lines written in the prompt (`The man in the blue sweater replies: "..."`); 720p (default, 22 credits per 5 s), 360p drafts (9), 1080p (31) or 4K (60) with `--quality` (1080p and 4K are Google's upscale of a new 720p render); a start frame, a start and end frame, and up to 6 reference images (`--element`, `@Image1` to `@Image6`) for products, places and stylized or fictional characters; it cuts to several shots unless the prompt says "In a single continuous shot." |
| `omni-1.2-flash-edit` | follows the source | one clip (`--video-ref`, 3-15s, at most 32 MB) comes back with the change you describe, plus up to 2 reference images; 23 credits per 5 s at 720p; not offered in the EEA, the UK or Switzerland |
| `heygen-avatar-iv` | length of the voice track | lip sync: a portrait (`--input`) speaks an audio track (`--audio-ref`) |

Veo is no longer offered, and `veo-3.1`, `veo-3.1-fast` and `veo-3.1-lite`
are left off the model list. A request naming one renders on `omni-1.2-flash`
at the matching tier and price, with "In a single continuous shot." appended
to the prompt, and the job (and its `--cost-only` quote) carries a warning.
Older jobs keep their Veo label. The older `omni-1.1-flash` and
`omni-1.1-flash-edit` stay selectable until Google moves them to 1.2 on
December 3, 2026.

Always set `--aspect-ratio` explicitly for vertical content, and check the
model publishes it (`nolgia models get <model>`).

## Multi-shot (Seedance 2.0 Pro cuts between shots natively)

```bash
nolgia gen video --model fal-ai/bytedance/seedance/v2/pro/text-to-video \
  --prompt "Gritty 35mm film look." --generate-audio true \
  --shot "8:WIDE SHOT. Rural highway, one car heading south.|engine, wind" \
  --shot "4:MCU. The driver glances at the dead radio.|AM static cuts out"
```

Up to 8 shots; clip duration = sum; `--prompt` becomes overall
style/context; `|` separates an optional per-shot audio direction. A film take
does not use this flag: it writes its cuts inside one prompt on `seedance-2.5`
(see the `nolgia-video-prompting` skill for the directing craft and the film
standard).

## Jobs, assets, credits

```bash
nolgia gen video --prompt "..." --no-wait --json   # {"job_id": "..."}
nolgia wait <job_id> --timeout 600 --json          # blocks to terminal state
nolgia status <job_id>                             # snapshot of one job
nolgia jobs list --status running                  # every job in flight
nolgia jobs list --status failed --limit 10        # what went wrong lately
nolgia jobs cancel <job_id>                        # stop a job; prints the refund
nolgia assets list --modality video --limit 5      # id, modality, signed URL
nolgia billing credits                             # both pools
```

Video jobs take minutes. A job the server accepted is never lost: if the
wait times out, the CLI names the job id and exits 75; follow it with
`nolgia wait <job_id>` instead of submitting again (a re-run bills again).
Ctrl-C or a timeout only stops the watching; `nolgia jobs cancel <job_id>`
stops the job itself. Unstarted work is refunded in full; a render the
provider already started is refunded only if the provider stops it without
billing, and credits can read `pending` until it answers (check again with
`nolgia jobs get <job_id>`). A finished job cannot be canceled.
Asset signed URLs **expire in 15 minutes**: download promptly (`--out`
handles this). A video's `signed_url` (what `--out` saves) is the model's
original: for Seedance 2.5 and every Topaz restore that can be HEVC 10-bit or
a 4:4:4 QuickTime file. Edit, grade and upscale from it. A ready
`playback.signed_url` is the 8-bit H.264 copy for players;
`nolgia api GET "/assets/<id>?variant=playback&disposition=attachment"` gives
its download link for an app that refuses the original. PAT requests spend the `shared_topup` (API) pool only; `402`
means top up.

## Characters, projects, tags

```bash
nolgia characters create --name "Captain Nova" \
  --description "silver-haired astronaut, teal flight suit" \
  --reference-asset-id <uuid>                      # up to 4 reference images
nolgia characters list                             # id, name, ref count
nolgia projects create --name "Q3 launch"
nolgia projects add-assets <project_id> --asset-id <uuid> --asset-id <uuid>
nolgia gen image --prompt "..." --project-id <uuid>  # file the result at creation
nolgia assets upload ref.png --project-id <uuid>   # uploads file the same way
nolgia assets upload card-a.mov                    # 32 MiB or more: in parts, goes on after a drop
nolgia assets tag <asset_id> --tag hero --tag campaign   # REPLACES the set; --clear wipes
nolgia assets list --tag hero --project-id <uuid>  # filter by tag / project
```

Characters keep a recurring subject consistent: `gen image --character-id
<uuid>` and `gen video --character-id <uuid>` bind a character's reference
and description to the render. Dress a recurring character (an AI
influencer, a brand mascot) with `--outfit "<name>"`: one of the
character's saved outfits (the wardrobe on `nolgia characters get <id>
--json`). Its photos ride beside the face, so the clothes keep one design
from post to post; only a photo holds a design, and an outfit saved as
words only lets the model invent logos and materials. A description that
still names clothes overrides written wardrobe, so a story role in a film is
dressed into a role cast sheet and sent with `--element` instead. Projects group assets (an asset can be in
many); tags label and filter them. Prefer `--project-id` on
`gen`/`assets upload` over after-the-fact `projects add-assets` when the
destination project is known up front.

## Assemble clips into ONE finished video (timeline + render)

A project is a FOLDER of assets, not a video. To turn several clips into a
single finished cut, build a Studio **composition** (a timeline) and
**render** it.

```bash
# Build the timeline from clips IN ORDER, render it, wait for the finished file.
nolgia compositions create --name "launch-trailer" \
  --clip <shot1_uuid> --clip <shot2_uuid> --clip <shot3_uuid> \
  --project <project_uuid> \
  --render --wait --json        # -> {"asset_id","url",...} of the finished MP4

# Or in two steps / to re-check a slow render:
nolgia compositions render <composition_id> --wait
nolgia compositions status <render_id>
```

- Clips play back to back in the given order; each clip's own audio is mixed
  in (pass `--mute` for a silent cut). Canvas defaults to `1920x1080`; set
  `--width`/`--height` (e.g. `--width 1080 --height 1920` for vertical).
- Renders take a few minutes and are capped at 15.
- A 3D model (`.glb`) or another Library file goes into a composition with
  `nolgia compositions add-file <composition_id> assets/shoe.glb --asset-id
  <uuid>`. The composition's page loads it by that path.

**Never** report a "final video" or "final cut" until a render has
**succeeded** and you can name the produced asset id/URL. Clips dropped into
a project folder are not the video the customer asked for.

## Desktop apps (the NOLGIA plugins)

The NOLGIA plugins for Blender, After Effects, Premiere Pro, Illustrator,
Photoshop and DaVinci Resolve Studio (https://nolgia.ai/plugins) connect the
person's own app once it is signed in with **Connected** on. NOLGIA Agent at
nolgia.ai/agent works in those apps through the same plugins.

```bash
nolgia api GET /bridge/sessions                       # the connected apps on their computer
nolgia api GET /desktop-apps/<app>/rules              # the rules for working in that app
nolgia api POST /bridge/commands --body @command.json # e.g. {"app":"blender","kind":"info"}
nolgia api GET /bridge/commands/<id> --query wait=25  # repeat until it is not queued or running
```

With the MCP server the same commands are the `nolgia_app_*` tools. Every
command kind, its arguments, the code each app runs and the commands that
wait for the person's approval: https://docs.nolgia.ai/guides/desktop-apps.html

Reach an app only through its NOLGIA plugin. Never script it from outside:
no AppleScript or `osascript`, no COM, no Windows UI automation, no simulated
keystrokes or clicks. Those skip the person's Activity list, **Ask before
running code** and the plugin's error handling, and a bad call can crash the
app and lose unsaved work.

## Failure recovery

- `content_policy_violation` / `partner_validation_failed`: the upstream
  provider sometimes rejects benign prompts. Retry once verbatim; if it
  repeats, rephrase the flagged sentence rather than fighting the filter.
- `400` naming a capability (tier, ratio, reference count): the model does
  not publish it. Read `nolgia models get <model>` and adjust; the message
  lists what the model accepts.
- `409` on submit: an identical request is already a job; the CLI names it.
  Follow that job, or pass `--idempotency-key <new key>` to run the same
  request again on purpose.
- Estimate before big batches with `--cost-only`, and confirm with the user
  before anything over about 2,000 credits.

## DIT: offload, verify, inventory, rename (local, no login, no credits)

`nolgia dit` works on the person's own drives, so it runs wherever the
footage is mounted. Use it when someone asks you to do their DIT, offload or
back up cards, check a copy, list what was shot, or rename footage.

```bash
# Always plan first and show the person the plan (cards, destinations, file count, size, conflicts).
nolgia --json dit offload <CARD>... --to <DEST> [--to <DEST2>] --shoot "<SHOOT>" --dry-run
# Then copy. Every destination copy is read back and must match the card; exit 68 names any failure.
nolgia --json dit offload <CARD>... --to <DEST> [--to <DEST2>] --shoot "<SHOOT>"
nolgia --json dit verify "<DEST>/<SHOOT>/<CARD>"          # later re-checks
nolgia --json dit inventory "<FOLDER>" --csv inv.csv       # cameras, dates, fps, gamma; flags clock offsets
nolgia --json dit rename "<FOLDER>" --shoot <NAME> [--camera "MODEL=LABEL"] [--clock-offset "MODEL=-12h"]   # dry run
nolgia --json dit rename "<FOLDER>" ... --apply            # only after the person approves the dry run
nolgia --json dit undo "<FOLDER>"                         # restores every original name
nolgia --json dit report "<FOLDER>" --verify               # DIT-REPORT .md + .json
```

Rules:

- Name each card as its own `<CARD>`: the card's mount (`/Volumes/A001`,
  `E:\`) or each card folder (`cards/A001 cards/B001`), not the folder that
  holds them. If you do pass a folder that holds only cards, the plan's
  `split_sources` shows it was split card by card; a folder with cards beside
  other files is copied whole as one card, with a warning in the plan.
- Ask before any write: show the dry-run plan for `offload` and for
  `rename`/`undo`, and wait for a yes. `verify`, `inventory`, `report` and
  dry runs only read.
- Never point `--to` inside a card. Never delete or reformat a card. The tool
  never replaces a file at a destination, and you must not work around a
  conflict it reports: tell the person and let them choose.
- Exit 130 means it was interrupted. Re-run the same command; it resumes.
  Exit 68 means a mismatch, a missing file or a conflict, and the JSON names
  each file. Report it plainly. Never call such a copy safe.
- If `inventory` warns about a clock offset, ask the person whether it was
  one shoot before passing `--clock-offset` to `rename`.
