# Delivery presets and export sizing

Scope: F18 (delivery controls) and F37 (Instagram Reels, Stories and TikTok presets).
Code: `app/src/main/java/app/framewell/export/` and `ui/export/` (Kotlin adapters). Rust decides the presets, bitrates, delivery targets and output checks in `core/src/export/` (`presets/`, `delivery.rs`, `colour.rs`, `signal.rs`, `output_integrity.rs`).

The external Program monitor is an independent preview output. Its surface signal, frame-rate hints and observed timing do not select or verify an export target; delivery remains governed by the resolved sequence and preset target plus the final-file checks below.

## Output size

Export size follows the sequence aspect. A preset sets a target short edge in pixels, not a fixed width and height.

- Landscape sequence, short edge = height. 1080p on 1920×1080 gives 1920×1080.
- Portrait sequence, short edge = width. 1080p on 1080×1920 gives 1080×1920.
- Square and 4:5 sequences follow the same rule. A 1080 target on 864×1080 gives 864×1080.
- Generic presets never upscale. A 4K preset on a 1080p sequence exports 1920×1080, and the export list shows that size.
- Delivery presets are exact. They are listed only when the sequence short edge is at least the target. Custom sizes are exact too, and are rejected when they exceed the sequence.
- Output size comes from `render/OutputFormat` through `heightLimit = sequenceHeight × shortEdge / shortSide`, so the preview, export and size shown in the list use one calculation.
- `OutputFormat` rounds each dimension to the nearest even value.

## Generic presets (unchanged IDs)

IDs stay `<codec>-<720p|1080p|4k>-<fps>[-hdr10]`, so pending exports saved before this change still resume.

| Short edge | Codec | Bitrate range | Default bitrate |
|---|---|---|---|
| 720 | H.264 | 1–15 Mbps | 6 Mbps at 24/25/30 fps, 9 Mbps at 60 fps |
| 1080 | H.264 | 2–30 Mbps | 12 Mbps at 24/25/30 fps, 18 Mbps at 60 fps |
| 2160 | H.264 | 8–80 Mbps | 40 Mbps at 24/25/30 fps, 60 Mbps at 60 fps |

Default bitrate = base × 1.5 if fps > 30 × codec efficiency × 1.25 if HDR. Efficiency is 1.0 for H.264, 0.6 for HEVC and 0.5 for AV1. HEVC and AV1 also offer 10-bit HDR variants.

## Delivery presets (provisional, v1)

Labelled "provisional" in the UI. Shown only for 9:16 sequences whose short edge is at least the target size.

| ID | Raster | fps | Default | Range |
|---|---|---|---|---|
| `instagram-reels-v1-1080p-30` | 1080×1920 | 30 | 12 Mbps | 8–16 Mbps |
| `instagram-reels-v1-1080p-60` | 1080×1920 | 60 | 16 Mbps | 12–22 Mbps |
| `instagram-reels-v1-1440p-30` | 1440×2560 | 30 | 18 Mbps | 12–24 Mbps |
| `instagram-reels-v1-1440p-60` | 1440×2560 | 60 | 18 Mbps | 18–24 Mbps |
| `instagram-stories-v1-1080p-30` | 1080×1920 | 30 | 12 Mbps | 8–16 Mbps |
| `tiktok-v1-1080p-30` | 1080×1920 | 30 | 12 Mbps | 8–16 Mbps |
| `tiktok-v1-1080p-60` | 1080×1920 | 60 | 16 Mbps | 12–22 Mbps |
| `tiktok-v1-1440p-30` | 1440×2560 | 30 | 18 Mbps | 12–24 Mbps |
| `tiktok-v1-1440p-60` | 1440×2560 | 60 | 18 Mbps | 18–24 Mbps |

Bitrate ladder rungs come from the PRD engineering test ranges. They are not platform limits. Platform ceilings and upload acceptance are unverified (see Qualification).

## Custom size

- Codec H.264, 30 fps, default bitrate 11 kbps per short-edge pixel, clamped to 1–40 Mbps.
- Short edge must be an even whole number from 128 to 4320, and no larger than the sequence short edge.
- The size must pass `MediaCodecList` for that encoder (`areSizeAndRateSupported`, called from `export/EncoderCatalog.kt`) and the default bitrate must fall inside the encoder's bitrate range. Otherwise the UI names the output size the device cannot encode.

## Range export

- In and out are entered in seconds (or taken from the selected clip). Empty In means 0, and empty Out means the sequence end.
- Both ends snap to the sequence frame grid at the preset fps: In rounds up to the next frame, Out rounds up and is clamped to the sequence length.
- A range shorter than one frame is rejected in the UI.
- Chunks are planned from the range start in 10-second steps. Each chunk's frame count is checked against the render, and the final file is checked for count, timestamp grid, duration, raster, stereo layout, audio gaps and A/V start and end alignment. The output starts at 0 regardless of the range start.
- Range is stored in the pending job (`startUs`, `endUs`). Pending jobs without these fields resume as whole-sequence exports.
- The workspace key includes the range for partial exports. Whole-sequence keys are unchanged.

## Encoder properties

Only Media3 `Transformer` settings are used.

| Property | Request | Status |
|---|---|---|
| H.264 High profile (delivery presets) | `VideoEncoderSettings.setEncodingProfileLevel(target.androidProfile, NO_VALUE)` when a `DeliveryTarget` resolves. For 8-bit AVC the profile value is 8, which is AVC High (`export/EncodingSettings.kt:57`). Media3 resolves the request against encoder support. | Requested. Not verified in the output. |
| I-frame interval 1 s (delivery presets) | `VideoEncoderSettings.setiFrameIntervalSeconds(1f)` | Requested. GOP length not measured in the output. |
| Closed GOP | Not exposed by Media3 settings | Not requested. Not verified. |
| Fast start (moov before mdat) | Not applied. `FinalMuxer` uses `MediaMuxer`, which writes moov at the end. Media3's streamable option belongs to `InAppMp4Muxer`, which this path does not use. | Not applied. Not verified. |
| AAC-LC 128 kbps (delivery presets) | `AudioEncoderSettings.setBitrate(128000)` | Requested. Bitrate not measured. |
| AAC 48 kHz stereo | Not settable through Media3 encoder settings. Media3 picks the closest sample rate the audio encoder supports, based on the source. | Not enforced. Not verified. |
| Portrait raster | `Transformer.Builder.setPortraitEncodingEnabled(true)`, so portrait frames are encoded in portrait orientation | Set for all exports. Not verified on device. |
| HDR mode | `HDR_MODE_KEEP_HDR` for HDR targets. `HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL` for all other targets (`export/EncodingSettings.kt:34`). | Set in code. The colour tags in the file are not verified on a device. See "Colour tags and metadata". |

Frame count, timestamps, duration and A/V alignment are checked on every export by `OutputCheck`. Colour tags and metadata are checked in Rust (see the next section). Rows in the table above with no check are unverified.

## Colour tags and metadata

Targets come from `core/src/export/delivery.rs` (`DeliveryTarget::build`). The values below are what the code requests. They are not measured from an output.

| Target | Transfer | Primaries and matrix | Depth | Peak | Range |
|---|---|---|---|---|---|
| SDR | BT.709 (1) | BT.709 (1) | 8-bit | 100 nit | limited |
| PQ | ST 2084 (16) | BT.2020 (9) | 10-bit | 1,000 nit | limited |
| HLG | ARIB STD-B67 (18) | BT.2020 (9) | 10-bit | 1,000 nit | limited |

- Accepted codec and depth pairs: AVC at 8-bit (profile 8), HEVC at 8-bit and 10-bit, and AV1 at 8-bit and 10-bit. AVC at 10-bit is rejected with "unsupported delivery codec and depth".
- Container colour is required for delivery presets and for any depth above 8 (`require_container_colour`).
- Metadata policy is `OmitUnverified`. An output that carries HDR metadata gets an `hdrMetadata` finding, "omit unverified metadata", from `track_issue` in `core/src/export/colour.rs`.
- Chain: `output_integrity::check` → `first_issue` → `track_issue` → `colour_issue` (`core/src/export/signal.rs`). A failed check reports one reason: missing, unspecified, unsupported, contradictory, mismatch or failed. The recovery text is "Retry after resolving the reported mismatch. The destination has not been changed." (`core/src/export/output_integrity.rs`).
- `export/OutputProbe.kt` has no colour fields. Its checks do not read tags.
- Not verified: whether Media3 and `MediaMuxer` write these tags to the file on a device, and whether a device decoder reads them the same way.

## Qualification: BLOCKED

Platform qualification is BLOCKED. No result below is PASS.

- No physical device run: MatePad Mini MLR-W09 or other hardware.
- No Instagram or TikTok upload, processing or playback test. Those need user-authorized accounts.
- No A/B quality matrix (VMAF, SSIM, PSNR, text readability) against platform output.
- No measured delivered resolution, codec or bitrate from a platform.
- Emulator and configuration checks do not qualify these presets.

Until the blocked items are run, these presets stay labelled provisional, and optimization claims for platform quality or compression avoidance stay unqualified.

## Audio stems

- "Add stems to queue" makes one audio file (`.m4a`) per track of the mix. Tracks are chosen by the Rust rule in `core/src/export/stems.rs`: the same audible audio and sounding video tracks that the full mix uses. Muted, empty and silenced tracks get no stem.
- When any audio track is soloed, only soloed audio tracks get stems, and no video track does, as in the full mix.
- File names are `<project> - <track>.m4a`. Characters that are unsafe in file names become `_`. An unnamed track is called `Track N`, where N is its position in the sequence. A name already used by another job in the queue gets ` (n)` before the extension.
- Each stem uses the same range and the same mixdown as the audio-only export. Rust builds the stem's project with every other track muted (`stemView`), so no second mix is written. Silence fills the gaps, so each stem lasts the whole range.
- Master processing: the export path has no master audio bus, and the full mix has none either. Each stem keeps its track and clip effects and the track's gain, as the full mix does. No other processing is added.
- Ducking: a ducking source ignores mute and solo, in the full mix and in stems. A stem can therefore be ducked by a track that is muted in that stem. A stem is the mix rule applied to one track, not an isolated recording of that track.
- The existing audio-only output check runs on each stem.

## Batch queue

- "Add to queue" adds the current preset, range and audio-only setting. "Add stems to queue" adds one job per stem. Each job copies the project file when it is added, so later edits do not change it.
- Jobs run one after another. Adding a job to an idle queue starts it. Otherwise press "Start queue". The queue does not start by itself when the app opens.
- Queue state is stored in `export/queue.json` in app storage. Rust decides every change (`core/src/export/batch.rs`). Kotlin writes the file atomically and runs each render.
- Statuses are queued, running, saved, failed and blocked. A failed or blocked job does not stop the others.
- A job that would pause (held, or a renderer failure) is marked failed. The queue does not switch renderer or retry by itself. A failed job keeps its saved progress, so retry resumes from the checkpoints.
- A job whose original media is missing is blocked, and it lists the missing names. The queue does not wait for files.
- Cancel stops the running job and removes it. Cancel all removes all queued and running jobs. Remove deletes any job that is not running, including a saved one. Saved outputs in the Gallery are kept.
- A single export that is paused holds the queue. A single export that is running runs alone, and queued jobs wait for Start queue.
- A job that was running when the process stopped is marked failed on the next launch. It is not restarted.
- Each output gets a unique Gallery name. An earlier output is never overwritten.
- Queued jobs save to the Gallery only. Folder save needs a picker for each file, so it is not supported in the queue. Adding to the queue does not request notification permission, so the foreground notification may not show. Not verified on a device.

## Limits

- The colour changes on this branch were not compiled or run here. Per-route evidence is in `docs/colour-support.md`.
- The batch queue and stems were not compiled, tested or run on a device in this change. See `docs/known-limits.md`.
- `docs/app-contract.md` shows `ExportPresets.available()` with no argument. The code takes the sequence (`export/ExportPresets.kt:14`).

## Image-sequence export: design note

Status: implemented as PNG sequence export. This design note covers the image-sequence part of CT-4.10. It needs one decision before build: the frame source (see "Frame source options"). Paths are under `app/src/main/java/app/framewell/`. Line numbers are from the working tree at the time of writing.

### What the export pipeline does now

- One output file per export. Each 10 s chunk renders to `chunk-N.mp4` (`export/ChunkPlan.kt:7`, `export/ExportWorkspace.kt:27`). Audio renders to `audio.m4a`. `export/FinalMuxer.kt:14-22` joins the chunks into `assembled.mp4`.
- Resume uses one checkpoint per chunk file, recorded as size and SHA-256 (`export/CheckpointStore.kt:20-41`). `export/RenderStage.kt:40-46` checks the pressure gate before each chunk.
- Verification counts the video samples against the expected frame count (`export/FrameCount.kt:9-16`). `export/OutputCheck.kt` then checks the output timeline and raster.
- Publishing copies one file to one destination: the gallery, or a single document (`export/DestinationCopier.kt:16`).
- The export request has one flag, `audioOnly` (`ui/export/ExportRequest.kt:9-14`). It passes through `ExportService.start` (`export/ExportService.kt:147-166`) and is stored in `export/PendingExport.kt:17`.
- Transformer writes encoded media only (`export/TransformerExport.kt:58`, `start(composition, path)`).

### Gaps for image sequences

1. No frame source. Transformer produces only encoded files, and no code hands rendered frames to app code. Media3 1.11.2 support for frame output was not checked in this pass.
2. Many files, one destination. The publish path copies one file. A sequence needs a folder with many documents. A 60-second, 30 fps sequence is 1,800 files.
3. Checkpoints hash each file. Hashing every frame adds a full read pass per frame.
4. Verification reads the sample count and raster only. `export/OutputProbe.kt:28-50` reads timestamps, raster and audio format. It has no colour or HDR tag fields. The Rust colour check in "Colour tags and metadata" applies to MP4 outputs. A PNG folder has no equivalent, so one must be added before any metadata claim is made. CT-4.10 is not met for colour tags at this revision.
5. Pending jobs store `audioOnly` as a Boolean. A third mode needs a default, so saved jobs resume as video.

### Frame source options

- A. Decode each rendered chunk and write every frame. This reuses chunks, checkpoints and the frame count. The frames carry the loss of the chunk's encoder, so this is a delivery copy, not a master. It adds a decode pass.
- B. Take frames from the render before encoding. This gives the best quality and no second encode. No path like this exists today. Feasibility on Media3 1.11.2 was not checked.
- C. Run one composition per frame. This reuses the existing path but starts a Transformer job for every frame. Not recommended. Its cost was not measured.

Recommendation: spike B on the MatePad Mini. If the spike fails, build A and label the output as encoded-source frames.

### Proposed v1 (after the frame source is chosen)

- Request: a new variant of `ExportRequest` beside `Render`, not a second Boolean. Pending jobs without it resume as video.
- Format: 8-bit PNG, sRGB, SDR only. HDR presets are not offered for frames. `render/timeline/GapImageFiles.kt:43` already writes PNG with `Bitmap.compress` at quality 100 (`PNG_QUALITY`, line 51), so that helper can be reused.
- Raster and rate: the preset's raster (`preset.outputFor(project)`, as in `export/ExportPipeline.kt:62`) and its frame rate. The range is snapped the same way as video (see "Range export").
- Names: `<project>_<NNNNNN>.png`, six digits, numbered from 0 at the range start, as video starts at 0. See decision 4.
- Output: one folder chosen through the storage picker, with one subfolder per export. Folder exports already skip the gallery (`ui/export/ExportRequest.kt:19`).
- Work unit: each 10 s chunk writes to `chunk-N/`. A chunk is done when it holds its expected frame count. The checkpoint records the count and total bytes. It does not hash each frame.
- Verification: count the files against `expectedFrames` (`export/FrameCount.kt:9`). Read each PNG header for the raster. A header read does not decode the image.
- Gates: keep the pressure gate and wake lock per chunk, as video does.
- Free space: check the sequence size against `device/StorageReport.kt` (`availableBytes`) before start. This check is new for exports.

### Not in v1

Audio inside the folder (use the audio-only export), alpha, 16-bit, EXR, HDR, and per-track sequences.

### Not measured yet

PNG size per frame, time per frame, memory per frame, and how the storage picker handles thousands of writes. Measure these on the MatePad Mini before any size estimate appears in the UI.

### Decisions for Darrell

1. Frame source: B after a spike, or A with the label.
2. Accept 8-bit SDR PNG only for v1.
3. Folder output only, no gallery.
4. Number frames from 0 or from 1.
5. Show a size estimate before export, once the measurements above exist.

This note covers the image-sequence half of CT-4.10. The audio-only device test is separate.
