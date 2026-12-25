# Delivery presets and export sizing

Scope: F18 (delivery controls) and F37 (Instagram Reels, Stories and TikTok presets).
Code: `app/src/main/java/app/framewell/export/` and `ui/export/`.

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
- The size must pass `MediaCodecList` for that encoder (`areSizeAndRateSupported`) and the default bitrate must fall inside the encoder's bitrate range. Otherwise the UI names the output size the device cannot encode.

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
| H.264 High profile (delivery presets) | `VideoEncoderSettings.setEncodingProfileLevel(AVCProfileHigh)`. Media3 resolves the request against encoder support. | Requested. Not verified in the output. |
| I-frame interval 1 s (delivery presets) | `VideoEncoderSettings.setiFrameIntervalSeconds(1f)` | Requested. GOP length not measured in the output. |
| Closed GOP | Not exposed by Media3 settings | Not requested. Not verified. |
| Fast start (moov before mdat) | Not applied. `FinalMuxer` uses `MediaMuxer`, which writes moov at the end. Media3's streamable option belongs to `InAppMp4Muxer`, which this path does not use. | Not applied. Not verified. |
| AAC-LC 128 kbps (delivery presets) | `AudioEncoderSettings.setBitrate(128000)` | Requested. Bitrate not measured. |
| AAC 48 kHz stereo | Not settable through Media3 encoder settings. Media3 picks the closest sample rate the audio encoder supports, based on the source. | Not enforced. Not verified. |
| Portrait raster | `Transformer.Builder.setPortraitEncodingEnabled(true)`, so portrait frames are encoded in portrait orientation | Set for all exports. Not verified on device. |
| SDR Rec.709 tagging | Existing HDR mode `TONE_MAP_HDR_TO_SDR` for non-HDR presets | Existing behaviour. Tags not verified. |

Frame count, timestamps, duration and A/V alignment are verified on every export by the existing `OutputCheck` path. The rows above are not covered by that check.

## Qualification: BLOCKED

Platform qualification is BLOCKED. No result below is PASS.

- No physical device run: MatePad Mini MLR-W09 or other hardware.
- No Instagram or TikTok upload, processing or playback test. Those need user-authorized accounts.
- No A/B quality matrix (VMAF, SSIM, PSNR, text readability) against platform output.
- No measured delivered resolution, codec or bitrate from a platform.
- Emulator and configuration checks do not qualify these presets.

Until the blocked items are run, these presets stay labelled provisional, and optimization claims for platform quality or compression avoidance stay unqualified.

## Limits in this change

- Not built or run in this change. Compile, lint, unit tests and device checks are pending.
- No new Android unit tests were added. Test directories were outside the change scope.
- Subtitle sidecars, batch queue, stems and image sequences are not implemented here.
- `docs/app-contract.md` still shows the old `ExportPreset` and `ExportPresets.available()` signatures.
