# Known limits (release notes draft)

This is the list CT-RC-10 asks for. Copy the sections into the release notes, and update them when the continuation lands.

## Baseline and method

- Baseline: `HEAD` 5b3c980 (PRD Appendix B). Appendix B row IDs (for example TL-4) are cited as "Appendix B".
- At the start of this pass the working tree had 44 changed files, six of them in export and media code (`ExportNotifier.kt`, `ExportPipeline.kt`, `ExportService.kt`, `OriginalsPreflight.kt`, `SourceMonitor.kt`, `SourceReachability.kt`). At the end it had 64 changed or untracked files outside `docs/`. None were made in this pass, and none were reviewed here.
- Rows that a working-tree change may already address carry a "Working tree:" note. Where a value was checked at `HEAD`, the row says so. Re-check every such row before the release notes are final.
- Code paths are under `app/src/main/java/app/framewell/` unless they are shown in full.
- Sources: PRD Appendix B, the README, `docs/generators.md`, `docs/delivery.md`, `docs/device-gates.md`, and code checks. The audit ledger (`docs/audits`) is used only for three carried-over limits it states. Its FAIL rows predate the baseline and were not used.
- Nothing was built, installed or run on a device for this list.
- Appendix B §4 items 1 to 10 are all covered in sections 1 to 6.

## 1. Device and platform

| Limit | Evidence |
|---|---|
| One phone is on record: Huawei MatePad Mini (MLR-W09). No second device has been run. | Appendix B §4 item 10; CT-RC-3 |
| The native core is built for arm64-v8a only. Other ABIs have no native core. | `app/build.gradle.kts:10`, `:25` |
| Minimum Android version is 12 (API 31). | `app/build.gradle.kts:21` |
| HarmonyOS install, the mediaProcessing foreground service and `onTimeout` are not verified on HarmonyOS 4.3. | Appendix B §5; CT-RC-8 |
| SoC, GPU and NPU identity are not read on the device. | Appendix B §5; CT-7.1 |
| Most features are in code but have not run on a device. Appendix B marks most rows Unverified. | Appendix B §2 |
| Some messages are English only. | README, Known gaps |
| Localisation is partial. `values-in` exists. The string count was not compared. | Appendix B GA-6 |
| Accessibility has not been checked. | Appendix B GA-5 |
| Multicam, templates and the plugin API are not in this build. | Appendix B GA-14 |

## 2. Editing and timeline

| Limit | Evidence |
|---|---|
| Blend modes have no effect. The setting is saved in projects but not rendered. | Appendix B §4 item 3, CG-5; `core/src/model/clip.rs:220`; audit ledger item 2 |
| At `HEAD`, only fade transitions reach the UI. The shader has modes 1 to 3. Outgoing dissolve is drawn from a tail sequence on the Media3 paths and by the Rust renderers in the working tree (`docs/rendering.md`); not run on a device. Working tree: `ui/inspector/TransitionInControls.kt` (untracked) adds cross-dissolve and wipe controls; not read in full. | Appendix B §4 item 4, TL-5; `ui/effects/TransitionsSection.kt` |
| Fade transitions on a clip with sound also fade its audio. | Appendix B §4 item 9; README, Known gaps |
| A clip whose audio is longer than its video holds the last frame for the difference. | Appendix B §4 item 8; README, Known gaps |
| At `HEAD`, keyframes have no hold easing in the Kotlin model or the UI. The core has it. Working tree: keyframe UI files mention Hold; not verified. | Appendix B §4 item 5, TL-4; README |
| Keyframe lanes do not zoom. | README, Known gaps |
| Velocity presets: Linear, Ease In, Ease Out and Ease In-Out only. There is no Hold preset. | Appendix B TL-4a |
| On HiSilicon devices, preview of two or more video layers shows only the top layer. Export composites every layer. | Appendix B §4 item 1, TL-1; `media/SurfaceDecoderQuirk.kt`; README |
| Speed: constant speed, or speed keys (`Clip.speed_keys`) that ramp it. Speed keys need a free timeline gap to grow or shrink into, and a constant speed cannot be set while keys exist. No reverse or freeze. | Appendix B TL-3; `core/src/retime/`; `core/src/edit/speed_keys.rs`; audit ledger F13 |
| Motion-compensated frame interpolation (smooth retime) runs in the Rust engine for the Software, OpenGL ES and Vulkan renderers, in preview and in native export. It is computed on the CPU, so a blended clip is slower than a plain one. The Media3 fallback still uses the Kotlin pass, and its preview does not blend. | Appendix B TL-3, TL-8; README, Slow motion and Known gaps |
| Bins: the UI is partial. | Appendix B PM-8 |
| Takes are not implemented. | Appendix B AU-17 |
| Interchange is export only. EDL, OTIO and FCPXML have writers. No import parser was found in `core/src/interchange/`. Appendix B lists the formats as Present. | `core/src/interchange/` (`to_edl`, `to_otio`, `to_fcpxml`); Appendix B PM-9 |

## 3. Grading, scopes and effects

| Limit | Evidence |
|---|---|
| HDR scopes read the ungraded source frame; SDR scopes can analyze the graded preview. | `ScopeAnalyzer.kt`, `ScopeAnalysis.kt` |
| HDR preview has grading controls, but their device colour accuracy is unverified. Non-HDR exports tone-map HLG and PQ sources to Rec.709 in the Rust engine (CPU, 10-bit decode, reference white 203 nits, highlight roll-off). Main10 exports run on the Software renderer whichever renderer is chosen, because the GLES and Vulkan paths render 8-bit. Mixing HDR and SDR sources in one Main10 export still falls back to Media3. Not run on a device. | Appendix B CG-4; `export/EncodingSettings.kt:37-38` |
| HDR export presets exist. Their output is not verified. | Appendix B EX-3; `export/ExportPresets.kt:35` |
| No stabilisation. | Appendix B CG-7; README |
| No AI matting or background removal. | Appendix B CG-5; audit ledger F20 |
| No automatic captions. Titles and caption editing exist. | Appendix B CP-2 |
| No object tracking or reframing. | Appendix B ML-2 |
| Chroma key is present but not verified on a device. | Appendix B §1 |

Generators (`docs/generators.md`, Known gaps):

- Pattern 3 has no 0% black patch and no 100% white patch, so it is not built to the standard.
- The -2% step and the sub-black valley cannot be shown in full-range R'G'B'. The -2% bar looks the same as 0%. Sub-patterns 5 and 6 are not drawn.
- The PNG has no colour profile. The range, matrix and preview path are not checked on a device.
- SDR only. There are no HDR code values or output transform.
- The 1 kHz -20 dBFS reference tone is not implemented.
- The monitor-only route that bypasses creative effects is not implemented.

## 4. Audio

| Limit | Evidence |
|---|---|
| Denoise covers tonal and rumble noise only. There is no broadband AI denoiser. | Appendix B AU-11; `core/src/audio/effects/denoise.rs` |
| The pitch-preserved time-stretch path is not verified in Media3 1.11.2. | Appendix B AU-6 |
| No audio track budget. | Appendix B AU-7 |
| Recording offset is measured per device. The measurement is not verified on a device. | Appendix B AU-15 |

## 5. Preview and playback

| Limit | Evidence |
|---|---|
| The fallback preview path drops grade, effects, adjustments and transitions. A viewer notice exists. Confirm on a device whether they survive. | Appendix B §4 item 2, CT-1A.8; `playback/FallbackPreviewEngine.kt:105` |
| The source read timeout is 3 s. The probe runs every 800 ms. It does not cover reads during playback or export. | Appendix B ST-5; `media/source/SourceReachability.kt:11`; `media/SourceMonitor.kt:39` (both checked at `HEAD`) |
| The Manual preview-resolution option is not checked on a device. | Appendix B PV-4 |
| Top-bar placement of the frame-rate readout is not checked. | Appendix B PV-5 |
| Rendering uses GLES only. The Vulkan path is not built. | CT-0.3; Appendix B Render row |
| There is no zero-copy hardware-buffer path into the GPU. | Appendix B Render row |
| GPU load is read only from a Qualcomm path. Expect Unavailable on the MatePad. | Appendix B Pressure row; `device/pressure/GpuLoadReader.kt` |
| NPU use reports Unavailable by design. | Appendix B Pressure row; `device/pressure/NpuUseReader.kt` |
| At `HEAD`, the benchmark runs on first launch with no trigger guard for export or pressure, and no battery threshold. Working tree: `device/benchmark/BenchmarkTrigger.kt` (untracked) takes export, pressure and battery inputs; not verified. | Appendix B CT-0.4; `FramewellApp.kt:26` |
| The storage cache limit is a fixed 2 GiB. It is not scaled to device memory. | `device/StorageHousekeeper.kt:44`; `docs/device-gates.md:230` |
| Undo keeps the last 100 steps, plus a byte budget. | `core/src/jni_api/session.rs:9` (`HISTORY_LIMIT = 100`); Appendix B PM-5 |

## 6. Export and delivery

| Limit | Evidence |
|---|---|
| At `HEAD`, a blocked export does not resume by itself. Export stops while a source is offline. Working tree: `export/MissingSourceGate.kt` (untracked) and `export/ExportPipeline.kt` add a wait-and-resume path; not verified on a device. | README, Known gaps; Appendix B §4 item 7, CT-4.7; Appendix B ST-8 |
| If the app is killed during a copy to a chosen folder, a partial file stays until the app reopens and the export resumes. The folder picker grants one document, so there is no atomic rename. | Audit ledger item 3; `export/DestinationCopier.kt:41` (opens with `wt` and writes in place) |
| The audit ledger says the A/V check allows audio to overrun video by about one frame plus AAC priming and one access unit. This was not re-checked in code. | Audit ledger item 1 |
| Delivery presets are provisional. Platform qualification is BLOCKED: no Instagram or TikTok upload, no VMAF or SSIM, no measured platform output. | `docs/delivery.md`, Qualification |
| Fast start is not applied. The MP4 is written with MediaMuxer, which writes the index at the end. | `docs/delivery.md`, Encoder properties; `export/FinalMuxer.kt:29` |
| Closed GOP is not requested. AAC 48 kHz is not enforced. The H.264 High profile, 1 s keyframe interval and 128 kbps audio are requested but not measured. | `docs/delivery.md`, Encoder properties |
| Portrait encoding is set for all exports. It is not verified on a device. SDR Rec.709 tags are not verified. | `docs/delivery.md`, Encoder properties |
| Custom sizes default to H.264 at 30 fps. The short edge is even, from 128 to 4320, and no larger than the sequence. | `docs/delivery.md`, Custom size |
| AV1 is offered only when a hardware AV1 encoder is found. AV1 device behaviour is unverified, and its royalty status is not checked. | `export/ExportPresets.kt:65`; `export/EncoderCatalog.kt:9`; Appendix B EX-4; CT-RC-4 |
| 10-bit HEVC and AV1 HDR variants are unverified. | Appendix B EX-3; `export/ExportPresets.kt:35` |
| Image-sequence export is not implemented. A design note is in `docs/delivery.md`. | CT-4.10; `docs/delivery.md`, Limits in this change |
| Subtitle sidecars, batch queue and stems are not implemented. | `docs/delivery.md`, Limits in this change |
| CT-4.10 requires a device test for audio-only export. No result is recorded in this repo. README lists the test as done. See section 10. | CT-4.10; README, Tested |

## 7. Storage, safety and updates

| Limit | Evidence |
|---|---|
| Projects are stored in app storage only. Export writes to a chosen folder or to the gallery. | Appendix B ST-10 |
| Editing while a card is disconnected: offline sources are marked. The edit path is not tested. | Appendix B ST-7 |
| Relink checks identity in two places (Kotlin and core). Whether the two agree is not checked. | Appendix B ST-9 |
| At `HEAD`, crash recovery has no forced-kill test. Working tree: `core/tests/forced_kill.rs` (untracked) adds one; not read in full. | Appendix B PM-4 |
| Frame-accurate scrub: frame accuracy is not tested. | Appendix B GA-8 |
| Golden-frame export: the Android diagnostics screen encodes each opaque golden scene as a 256 by 256 block upscale with the export encoder, decodes it, and compares the block centres with the reference at 8 code values. Not run on a device. Three transparent scenes are missing, since H.264 keeps no alpha. Project-level golden tests exist. No soak test. | Appendix B GA-10; `docs/golden-captures.md`; `core/src/render/golden/export.rs` |
| Import fuzzing is a seeded mutation loop only, with no cargo-fuzz target. A nightly workflow exists in the working tree but is not committed, and it has not run. | Appendix B GA-4; `.github/workflows/nightly-fuzz.yml` (untracked) |
| The app requests internet access. The only HTTP call found is in the update checker. The repo makes no telemetry claim. This is a grep check, not a full audit. | `app/src/main/AndroidManifest.xml:9`; `device/UpdateChecker.kt`; Appendix B GA-2 |
| The update check runs at most once a day and opens the release page. The user starts the install. The device check is pending. | `ui/update/UpdateSchedule.kt:5`; Appendix B GA-11; CT-RC-5 |
| The release APK is signed only when `keystore.properties` exists. Otherwise the release build is unsigned. | `app/build.gradle.kts:34-43` |
| The release workflow publishes a GitHub release on every push to `main`, and needs four repo secrets. Pinned action versions are not checked. | Appendix B §6 and release row; `.github/workflows/release.yml`; CT-RC-5 |
| The Android unit tests and the Gradle build were not run in the baseline review. | Appendix B §6 (Not verified) |

## 8. Not checked or not decided

| Item | Evidence |
|---|---|
| Licence statement. The dependency results are in `docs/licence-check.md`. The Media3 licence text, codec patent terms, AV1 royalty status and Huawei SDK terms are open. | CT-RC-4; `docs/licence-check.md` |
| Developer verification: decide whether to register before public release. | CT-RC-9 (decision for Darrell) |
| Name and logo policy, and name checks (GitHub, trademark registers, Google Play, App Store). | CT-RC-6; Appendix B GA-13 |
| Graphics: merge the GLES-only build as an interim step, or hold until Vulkan lands. | CT-0.3 (decision for Darrell) |
| Audit ledger location: keep `docs/audits` in the repo, or move it out. | CT-0.2 (decision for Darrell) |
| Huawei NPU route is detected only, never used. At run time the app probes `libhiai.so` (`ml/VendorRuntime.kt`); the engine decides the reported state (`core/src/diagnostics/ml/vendor.rs`) and the captions skipped-route list shows it. No inference runs on it: no HiAI binding is built, the library name and runtime reachability are unverified (PRD Section 9), and the CT-7.2 licence review is open. Gate 7 is blocked. | `docs/device-gates.md:281-283`; CT-7.1, CT-7.2 |
| ML inference: the LiteRT runner (`ml/MlRunner.kt`, `ml/LiteRtEngine.kt`) has no model and no feature calls it, so no path is shown in the UI. NPU, GPU and CPU runs are unverified on any device. No NPU vendor libraries are bundled. | CT-7.5, CT-7.6 |

## 9. Device evidence conflicts

Resolve these before the release notes list any device results.

| Source | What it says |
|---|---|
| README, Tested | On the MatePad Mini (debug build): import, insert, split, preview at 30 fps, frame-exact H.264 1080p exports at 30 and 60 fps, film grain, LUT, slow motion, audio-only export, EDL, OTIO and FCPXML export, and the device benchmark. |
| README, Tested | On an Android 12 arm64 emulator, before the layout redesign: proxies, damaged-file and moved-source handling, audio effects, recovery after force stop, and the minified release build. |
| README, Not tested | The release build on the MatePad (it builds, but was not installed there). A two-hour session, 4K or HDR export, USB card readers, microphone recording. Curve grading and ducking on a device. Opening exported timeline files in other editors. |
| Appendix B §6 | "device runs (none recorded)". Most rows are Unverified. |
| CT-4.10 | Audio-only export needs a device test. |
| `docs/device-gates.md` | A runbook with no results recorded. |

Action: record the MatePad run (date, build, commit) in `docs/device-gates.md`, or remove the claims from the README. Then update this list.

## HDR preview

A timeline whose video clips all use HLG, or all use PQ, puts the window in HDR mode, previews through Media3 and plays the original files instead of SDR proxies.

- Colour accuracy on a device is unverified.
- The effect pass grades HDR clips in the timeline's HLG or PQ signal with BT.2020 luma, and hands linear light back to Media3. An untouched clip passes through unchanged.
- Creative LUTs can be marked Rec.709, HLG or PQ for HDR preview; Rec.709 is the default. On SDR preview the LUT is applied directly, regardless of this setting. LUT colour transforms and highlight preservation have not been checked on a device.
- Curves and LUTs upload as half float on GLES 3 or ES 2 with `OES_texture_half_float`. Other contexts, and the scope analysis pass, still use 8-bit tables, so banding can remain there. The shader's `uCurve` and `uLut` samplers have no `highp` qualifier, so the GPU may still sample them at lower precision.
- HDR chroma key and hue rotation use BT.2020 weights. HDR scopes decode the source signal and do not show the grade; device decoding and scope accuracy are unverified.
- HDR preview needs every visible video clip to use the same HDR transfer, because Media3 1.11.2 `DefaultVideoCompositor` rejects mixed `ColorInfo`. A timeline that mixes HLG, PQ or SDR clips, including stills, passes `PreviewRequest::supported` when every clip is one the native path can draw (`render/gles/graph.rs`). It then previews on the native GL or Vulkan path, where the CPU tone-maps each HLG or PQ clip to SDR Rec.709 (`render/sources/mod.rs`, `media/ndk/video.rs`), and the window stays in SDR mode. A mixed timeline with a clip the native path cannot draw goes to Media3, where the mixed-transfer limit above applies. Not run on a device.
- Still images are decoded by the still path, which does not take the HDR transfer. Whether any still carries an HDR tag was not checked.
- The Software renderer tone-maps HDR clips to SDR on the CPU through the same `Sources` path, and the window stays in SDR mode while it is active.
- The viewer shows "Mixed HDR and SDR" or "Software preview" when the picture is tone-mapped (`ui/viewer/PreviewRange.kt`, computed by `render/hdr_display.rs`). A uniform HDR timeline shows no notice.
- Before the native proxy path, Media3 proxies used the library default `HDR_MODE_KEEP_HDR` (read from the Media3 1.11.2 bytecode). An HDR source's proxy was then either written HDR-coded or failed with `ExportException` 4003 (from the library code, not run). The Media3 fallback now sets `HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL`. See Proxies.
- With the Auto renderer on a device where the Vulkan probe passes, `renderer::preview` marks a uniform HDR timeline `unsupportedComposition`. The viewer then shows a renderer failure instead of the Media3 preview. Not checked on a device.
- HDR media uses its original file, not a proxy, unless it is offline (`reference/timeline/source.rs`). Proxies are always SDR (see Proxies), so an offline HDR clip is decoded as SDR from its proxy, and the window mode treats it as SDR (`render/software/plan.rs` `need`, `render/hdr_display.rs` `source_hdr`). Proxies written before this change are not invalidated. A proxy that Media3 wrote HDR-coded is read as SDR until it is re-made. No migration was added. Not run on a device.
- The source monitor does not switch the window mode on its own.

## Proxies

- Proxies are made by the Rust engine (`core/src/media/ndk/proxy`) with MediaCodec decode and the platform H.264 encoder. Not run on a device. Speed is not measured. The CPU path has no zero-copy route, so it is expected to be slower than the Media3 path.
- Output is 8-bit H.264, High profile where the encoder accepts it, with a 1 s I-frame interval and no B-frames. Scaling to the proxy height is nearest-neighbour. Height is capped at the proxy height, dimensions are even, and bitrate is width × height × frame rate × 0.14, clamped to the encoder's range. A source with no frame rate uses 30 fps.
- Frame timing keeps source timestamps, so variable frame rate is kept. Rotation is applied by the YUV layout (`media/ndk/yuv.rs`). Not checked on a device.
- Audio: AAC is copied without re-encoding. Other audio is downmixed to stereo, resampled to 48 kHz, and encoded as AAC at 128 kbps.
- HDR (HLG or PQ) sources are tone-mapped on the CPU to BT.709 SDR and tagged SDR. The Media3 fallback uses `HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL`. Tone-map colour is not checked on a device.
- Media3 takes over one segment when the engine reports a fallback: the video codec is neither AVC nor HEVC, no hardware H.264 encoder takes a YUV layout the engine fills, a decoder, extractor or encoder cannot be created, a codec error happens during the segment, or the segment has neither audio nor video. The fallback is logged, not shown in the UI.
- Pausing cancels the native call. The partial segment is deleted and restarted on resume, as before.
- Not verified: device output, A/V sync at segment joins, seeking accuracy of the audio copy, segments with no video frames (possible gap in video), and speed against Media3.

## Renderer probe (GPU-6)

Auto runs the probe in an isolated process before it picks a GPU renderer. Each step is recorded as pass, fail or unsupported in the probe record (`renderer-probe.json`) and in the `RendererProbe` log line. The UI shows only the reason for a failed renderer.

| Limit | Evidence |
|---|---|
| The probe has not run on a device. The Android build compiles the Android-only probe code (Gradle `preBuild` runs `cargo build --release --lib --target aarch64-linux-android`), but clippy and `cargo test` run only for the host, so that code gets no lint or unit test. This change was not compiled for Android here. | GPU-6; `app/build.gradle.kts` (`buildRust`); `.github/workflows/ci.yml` (Rust core job) |
| `zeroCopy` imports an allocated AHardwareBuffer with an external YCbCr sampler, and checks the import only. The compositor still uploads CPU pixels, and no decode writes to a hardware buffer. | `core/src/render/vulkan/external.rs`; `core/src/render/vulkan/mod.rs` (`record_zero_copy`); section 5, "There is no zero-copy hardware-buffer path into the GPU" |
| `decode` decodes the bundled clip on the CPU. `decodeImage` uploads that frame to a Vulkan image and reads it back, and the readback must match exactly. The render step uploads the frame again, so the read-back image is not the one that is rendered. | `core/src/render/probe/exercise.rs`; `core/src/render/vulkan/batch.rs` (`read_back`); `core/src/render/vulkan/upload.rs` (`copy_out`) |
| The test clip is one 8-bit frame of 64 by 64 pixels, `app/src/main/res/raw/renderer_probe.mp4`. It does not test 10-bit, HDR, log or other sizes. | `core/src/render/probe/exercise.rs` (`SIZE`) |
| The render step covers the five blend modes in `BlendMode`, and compares each with the Software renderer within one code value. A new blend mode needs an entry in `MODES`. | `core/src/render/probe/exercise.rs`; `core/src/model/clip.rs` |
| The OpenGL ES probe runs `lut`, `pipelines`, `decode`, `render` and `compare`. It has no device, zero-copy or readback step. | `core/src/render/probe/exercise.rs` |
| A failed `zeroCopy` check does not fail the renderer. Either way the compositor uploads CPU pixels. | GPU-6; `core/src/render/vulkan/mod.rs` |
| The Vulkan struct layouts and constants were checked against the NDK 29.0.14206865 headers by a host-compiled comparison. The FFI declarations were checked for parameter count and parameter class only. This does not replace a run on arm64. | NDK headers under `android-sdk/ndk/29.0.14206865`; the comparison is not in the repository |
| `rendererProbeUs` in the device profile holds the elapsed time of each renderer's probe, Vulkan and OpenGL ES. Individual checks are not timed. | `app/src/main/java/app/framewell/device/benchmark/DeviceProfileStore.kt`; `core/src/render/probe/mod.rs` (`timings`) |
