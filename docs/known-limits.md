# Known limits (release notes draft)

> CI on commit `af4a66a` passed Rust formatting, clippy and tests, and the Android debug and release builds, lint and unit tests. Notes below that say Cargo or Gradle were not run describe the moment they were written. Nothing has been run on a device, so every device statement still holds.

This is the list CT-RC-10 asks for. Copy the sections into the release notes, and update them when the continuation lands. Per-route colour support, evidence levels and PRD acceptance coverage (T01–T24, M01–M15, E01–E12) are in `docs/colour-support.md`.

## Baseline and method

- Working tree: branch `feature/professional-nle-v2`, HEAD `4f5fdd0` at session start, with uncommitted edits from several workers. Re-check every row against the checkout before the release notes are final.
- Appendix B row IDs (for example TL-4) come from the earlier baseline review at `5b3c980`. They are kept as labels. The current PRD does not include that appendix.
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
| SoC manufacturer and model are read from `Build.SOC_MANUFACTURER` and `Build.SOC_MODEL` and shown in the NPU reason. GPU and NPU identity are not read. Not run on a device. | Appendix B §5; CT-7.1; `ml/VendorRuntime.kt`; `docs/huawei-npu-route.md` |
| Most features are in code but have not run on a device. Appendix B marks most rows Unverified. | Appendix B §2 |
| Some messages are English only. | README, Known gaps |
| Localisation is partial. `values-in` exists. The string count was not compared. | Appendix B GA-6 |
| Accessibility has not been checked. | Appendix B GA-5 |
| Multicam, templates and the plugin API are not in this build. | Appendix B GA-14 |

## 2. Editing and timeline

| Limit | Evidence |
|---|---|
| The Rust renderers apply Normal, Add, Multiply, Screen and Overlay. The software renderer uses `core/src/compositor/blend.rs`. The OpenGL ES renderer passes the mode to `blend.glsl`, and Vulkan uses the same shader table and uniforms (`core/src/render/gles/android/uniforms.rs`, `core/src/render/vulkan/mod.rs`). The Kotlin app has no blend-mode control, and no Media3 path reads the field. Not run on a device. | Appendix B §4 item 3, CG-5; `core/src/compositor/blend.rs` |
| The transition-in controls show a note that a cross-dissolve applies to the incoming edge only. Transition kinds and their rendering are in `docs/rendering.md`. Not run on a device. | Appendix B §4 item 4, TL-5; `ui/inspector/TransitionInControls.kt`; `ui/inspector/TransitionEdgeControls.kt` |
| Fade transitions on a clip with sound also fade its audio. | Appendix B §4 item 9; README, Known gaps |
| A clip whose audio is longer than its video holds the last frame for the difference. | Appendix B §4 item 8; README, Known gaps |
| Keyframe Hold easing is in the core model (`core/src/model/ease.rs`) and in the Kotlin preset list (`ui/timeline/keyframes/detail/EasePreset.kt`). Not run on a device. | Appendix B §4 item 5, TL-4; README |
| Keyframe lanes do not zoom. | README, Known gaps |
| Clips narrower than 144 dp have no trim handles inside the clip. A selected narrow clip shows 48 dp trim handles just outside its edges. Where it meets a neighbour, the selected clip's handle is drawn on top. An outside handle at time 0 is cut off by the timeline edge. A narrow clip's body stays under 48 dp, because its width is its duration. Not run on a device. | UI-3; `ui/timeline/ClipTrimHandles.kt`; `scripts/touch-target-exemptions.tsv` |
| On HiSilicon devices, preview of two or more video layers shows only the top layer. Export composites every layer. | Appendix B §4 item 1, TL-1; `media/SurfaceDecoderQuirk.kt`; README |
| Speed: constant speed, or speed keys (`Clip.speed_keys`) that ramp it. Speed keys need a free timeline gap to grow or shrink into, and a constant speed cannot be set while keys exist. No reverse or freeze. | Appendix B TL-3; `core/src/retime/`; `core/src/edit/speed_keys.rs`; audit ledger F13 |
| Motion-compensated frame interpolation (smooth retime) runs in the Rust engine for the Software, OpenGL ES and Vulkan renderers, in preview and in native export. It is computed on the CPU, so a blended clip is slower than a plain one. The Media3 fallback still uses the Kotlin pass, and its preview does not blend. | Appendix B TL-3, TL-8; README, Slow motion and Known gaps |
| Bins: the UI is partial. | Appendix B PM-8 |
| Interchange is export only. EDL, OTIO and FCPXML have writers. No import parser was found in `core/src/interchange/`. Appendix B lists the formats as Present. | `core/src/interchange/` (`to_edl`, `to_otio`, `to_fcpxml`); Appendix B PM-9 |

## 3. Grading, scopes and effects

| Limit | Evidence |
|---|---|
| Managed Clip and Program scopes first read the GLES render plan's mastered linear composite, then encode the selected sequence target for measurement. PQ and HLG use 10-bit bins. Other renderers and failed GLES passes use the labelled CPU replay fallback. HDR Source is measured from the ungraded source on the native 10-bit decoder. Legacy HDR and display simulation remain unavailable. | `render/scopes/route.rs`, `render/scopes/capture.rs`, `render/gles/android/mod.rs`, `ui/grade/ScopesSection.kt`; P0-E |
| Scope readback is bounded to preview resolution, at most 1,048,576 pixels. HLG luminance is display-derived at an assumed 1,000 nit peak with system gamma 1.2 (BT.2100 OOTF), not measured on a display, and HLG markers show signal percentages. Playback updates are decimated to about 5 per second and labelled; paused analysis uses every pixel at the scope resolution. Scope timing, memory use, device accuracy and backend parity are not verified on a device. | `render/scopes/plan.rs`, `render/scopes/luminance.rs`, `ui/grade/ScopeGraphs.kt`; P0-E |
| HDR export presets exist. Their output is not verified. | Appendix B EX-3; `export/ExportPresets.kt:35` |
| Stabilisation measures translational shake from sampled frames and can add roll correction from readable GoPro GPMF `CORI` camera-orientation quaternions. Other vendor metadata, raw gyro streams and malformed, oversized or ambiguous GPMF tracks are unsupported; those cases use visual analysis and the result message identifies that route. The GPMF parser is bounded. No device run has checked extraction, axis convention or correction quality. | Appendix B CG-7; `core/src/stabilise/metadata.rs`; `app/src/main/java/app/framewell/ui/inspector/StabiliseMotionMetadata.kt` |
| Background removal targets people in online Rec.709 SDR video sources up to five minutes long. Results are approximate at fine edges, during rapid movement, and when subjects are distant or differ greatly in size. Preview and video export use the shared Software compositor. Preview labels frames with missing masks and export holds. The app stores masks in its local cache, so cache eviction, project transfer, or a changed source can require regeneration. Android inference routes, preview and export parity, and the CT-7.9 device flicker threshold remain unverified. | CG-5, CT-7.9 |
| Automatic captions run Whisper tiny on LiteRT. Where the Huawei NPU route works, only the encoder runs on it. Not run on a device; accuracy is unverified. Caption editing exists. | Appendix B CP-2; `ml/speech/SpeechTranscriber.kt`; `docs/huawei-npu-route.md` |
| No object tracking or reframing. | Appendix B ML-2 |
| Chroma key is present but not verified on a device. | Appendix B §1 |
| On the OpenGL ES and Vulkan previews, a clip's grade shows "Grade unavailable" when a scheduled stage is not drawn or was disabled at runtime. The indicator clears after a clean frame. Vulkan and OpenGL ES exports record each missing stage in the checkpoint ledger and hold the chunk when it finishes, so a fault never drops the ledger. The Media3 preview reports each shader draw (clip visual, geometry only, passthrough, program and conversion LUT failures) to Rust, which flags a lost mask or a truncated graph. The Media3 export feeds each frame's verdict into the job's ledger, so only stages that were not drawn hold the chunk. A graded clip whose Media3 plan skips the clip visual pass is never observed, and the export does not check for it. The software preview does not yet read the stages its compositor applied (`render_frame_observed`); the software export does. Host tests cover the shared session and the software render at the first, middle and final frame. The Vulkan, GLES and Media3 paths are not run on a device. | `render/gles/android/composition.rs`, `render/fault`, `render/software/frame.rs`, `export/native/mod.rs`, `compositor/shade.rs`, `jni_api/gles.rs`, `render/visual/ClipVisualShaderProgram.kt`, `export/RenderStage.kt`; P0-B |

### Background matting model

Framewell downloads Google’s MediaPipe Selfie Segmenter (Square, float16 weights, version 1) after consent. MediaPipe authorship and the Apache License 2.0 apply to the pretrained weights. The APK and project archives contain no model files. The pinned download returned a 249,537-byte LiteRT FlatBuffer with SHA-256 `191ac9529ae506ee0beefa6b2c945a172dab9d07d1e802a290a4e4038226658b`. [Pinned download](https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_segmenter/float16/1/selfie_segmenter.tflite) · [Google model card](https://storage.googleapis.com/mediapipe-assets/Model%20Card%20MediaPipe%20Selfie%20Segmentation.pdf) · [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0)

Inference reads normalized float32 sRGB at 256 × 256 after conversion from the native decoder’s Rec.709 SDR picture. The decoder supplies float32 RGBA from its source-depth YUV samples. LiteRT returns float32 person confidence. Rust stores smoothed 128 × 128 masks as unsigned 8-bit alpha at 12.5 source samples per second, interpolates between them, and multiplies only the picture’s alpha. The compositor continues to use the source colour signal. The mean absolute change across consecutive matte samples is logged where either sample lies in the 10–90% alpha band. A reference clip and pass threshold still need to be set at Gate 7.

Generators (`docs/generators.md`, Known gaps):

- Pattern 3 has no 0% black patch and no 100% white patch, so it is not built to the standard.
- The -2% step and the sub-black valley cannot be shown in full-range R'G'B'. The -2% bar looks the same as 0%. Sub-patterns 5 and 6 are not drawn.
- The PNG has no colour profile. The range, matrix and preview path are not checked on a device.
- SDR only. There are no HDR code values or output transform.
- The 1 kHz -20 dBFS reference tone is built into the Rust mixdown and is not checked on a device. It is missing from the Media3 audio path. Preview uses that path only when the engine declines a clip's speed or speed keys. Export with the tone stops with a message when it cannot use the native audio route. The tone is not measured from a played or encoded file.
- The monitor-only reference route is built, but it is not checked on a device. It bypasses creative effects on generator clips in a copy of the project. Export and the saved project are unchanged. Turning it on reloads the preview once. It is unavailable when a clip above the generator covers the playhead.

## 4. Audio

| Limit | Evidence |
|---|---|
| Denoise includes tonal and rumble filters and a three-band broadband gate. The broadband gate uses a fixed threshold and may suppress quiet wanted audio; it is not an AI denoiser. The new gate has not been tested on a device. | AU-11; `core/src/audio/effects/denoise.rs`; `core/src/audio/effects/noise_gate.rs` |
| The pitch-preserved time-stretch path is not verified in Media3 1.11.2. | Appendix B AU-6 |
| No audio track budget. | Appendix B AU-7 |
| Capture offset uses a speaker-to-microphone loopback with 48 kHz mono PCM16. The result is kept in memory and requires a reliable test tone and microphone timestamps. Android 12 tracks device connections and the communication route. Android 13 and later also check the media output route. The MatePad Mini clap test and its 10 ms target remain unverified. | AU-15 |
| Voiceover takes share one timeline clip. Selecting a take uses normal clip bounds and overlap checks, so an edited clip may need more space or a shorter trim before switching. Deleted take files stay in the project folder for undo. Android recording, playback and archive round-tripping remain unverified on a device. | AU-17 |

## 5. Preview and playback

| Limit | Evidence |
|---|---|
| The fallback preview path drops grade, effects, adjustments and transitions. A viewer notice exists. Confirm on a device whether they survive. | Appendix B §4 item 2, CT-1A.8; `playback/FallbackPreviewEngine.kt:105` |
| The source read timeout is 3 s. The probe runs every 800 ms. It does not cover reads during playback or export. | Appendix B ST-5; `media/source/SourceReachability.kt:11`; `media/SourceMonitor.kt:51` |
| The Manual preview-resolution option is not checked on a device. | Appendix B PV-4 |
| Top-bar placement of the frame-rate readout is not checked. | Appendix B PV-5 |
| Renderers: Vulkan, OpenGL ES and Software exist in the Rust core. Auto tries Vulkan, then OpenGL ES, then Software (`core/src/render/renderer.rs`). None has run on a device. | CT-0.3; `core/src/render/vulkan/` |
| A Vulkan preview prototype imports eligible MediaCodec decoder buffers directly into the compositor. It is off by default and attempts import when Vulkan is explicitly selected for a managed, single-video preview. Device behaviour and CPU/GPU parity are unverified. | CT-1.2, CT-1.11; `core/src/media/ndk/surface_video/`, `core/src/render/vulkan/surface/` |
| System GPU load is read only from a Qualcomm path. During preview playback, fresh measured GPU frame time can contribute to pressure as a frame-budget share when the counter is unavailable; this is not system GPU utilization. Device behavior is unverified. | CT-5.1; `device/pressure/GpuLoadReader.kt`; `core/src/pressure/score.rs` |
| NPU use reports Unavailable by design. | Appendix B Pressure row; `device/pressure/NpuUseReader.kt` |
| Pressure pauses caption inference between model calls, matting between model calls or download chunks, and proxy generation between segments. These paths have not been verified on a device. | CT-5.4; `ml/speech/SpeechTranscriber.kt`; `media/proxy/JobEncoder.kt` |
| The benchmark trigger (`device/benchmark/BenchmarkTrigger.kt`) takes export, pressure and battery inputs. Its behaviour on a device is not verified. | Appendix B CT-0.4; `FramewellApp.kt` |
| The storage cache limit is a fixed 2 GiB. It is not scaled to device memory. | `device/StorageHousekeeper.kt:44`; `docs/device-gates.md:230` |
| Undo keeps the last 100 steps, plus a byte budget. | `core/src/jni_api/session.rs:9` (`HISTORY_LIMIT = 100`); Appendix B PM-5 |

## 6. Export and delivery

| Limit | Evidence |
|---|---|
| Missing originals are checked before export by `OriginalsPreflight`, `MissingSourceGate` and `ExportPipeline`, which wait for them. A proxy never satisfies the original-media gate (`core/tests/export_originals.rs`). Resume after a relink is not run on a device. | README, Known gaps; Appendix B §4 item 7, CT-4.7; Appendix B ST-8 |
| If the app is killed during a copy to a chosen folder, a partial file stays until the app reopens and the export resumes. The folder picker grants one document, so there is no atomic rename. | Audit ledger item 3; `export/DestinationCopier.kt` (opens with `wt` and writes in place) |
| The audit ledger says the A/V check allows audio to overrun video by about one frame plus AAC priming and one access unit. This was not re-checked in code. | Audit ledger item 1 |
| Delivery presets are provisional. Platform qualification is BLOCKED: no Instagram or TikTok upload, no VMAF or SSIM, no measured platform output. | `docs/delivery.md`, Qualification |
| Fast start is not applied. The MP4 is written with MediaMuxer, which writes the index at the end. | `docs/delivery.md`, Encoder properties; `export/FinalMuxer.kt:29` |
| Closed GOP is not requested. AAC 48 kHz is not enforced. The H.264 High profile, 1 s keyframe interval and 128 kbps audio are requested but not measured. | `docs/delivery.md`, Encoder properties |
| Portrait encoding is set for all exports. It is not verified on a device. SDR Rec.709 tags are not verified. | `docs/delivery.md`, Encoder properties |
| Custom sizes default to H.264 at 30 fps. The short edge is even, from 128 to 4320, and no larger than the sequence. | `docs/delivery.md`, Custom size |
| AV1 is offered only when a hardware AV1 encoder is found. AV1 device behaviour is unverified, and its royalty status is not checked. | `export/ExportPresets.kt:65`; `export/EncoderCatalog.kt:9`; Appendix B EX-4; CT-RC-4 |
| 10-bit HDR delivery exists only for HEVC and AV1. An AVC target at 10-bit cannot be resolved (`core/src/export/delivery.rs`). HDR HEVC and AV1 output is unverified. Metadata is written only when verified: the policy is `OmitUnverified`. | Appendix B EX-3; `core/src/export/delivery.rs` |
| PQ exports write MaxCLL and MaxFALL as the MP4 `clli` box, only when both are measured from every encoded frame. The software renderer reads the RGB encoder input as PQ code values, before 4:2:0 subsampling and 10-bit quantisation, clipped to the 10 000 cd/m² peak. Chunks combine by maximum and round to whole nits. The output check accepts a `clli` box only when it matches the combined values. Not written: `mdcv` (the project declares no mastering display, so none is invented), dynamic metadata, and any static metadata for HLG. A GPU surface or Media3 path exposes no pixels, so it omits MaxCLL and MaxFALL. A chunk without a measurement also omits them. The output check holds any other metadata. Not verified on a device. | `core/src/export/light/`; `core/src/export/mp4/content_light.rs`; `core/src/export/mp4/track.rs`; `core/src/export/output_integrity.rs`; `core/src/export/native/mod.rs`; `core/src/media/ndk/mux.rs`; `docs/colour-support.md` §12 P0-A |
| Rotation is read from the MP4 track matrix as evidence. An output that is rotated, or whose matrix is not a quarter turn, holds. Source rotation is read by the device extractor and applied by the native decoder layout. No device run has checked that. Matroska rotation is not read. | `core/src/export/mp4/track.rs`; `core/src/export/colour.rs` (`displayRotation`); `core/src/media/source/probe.rs`; `core/src/media/ndk/yuv.rs` |
| Subtitle sidecars are not implemented. | `docs/delivery.md`, Limits |
| The batch export queue and audio stems are not compiled, tested or run on a device. The queue is Gallery only, runs one job at a time, and does not start by itself when the app opens. A stem follows the full mix rules and is not an isolated track render: a muted ducking source still ducks it. | `docs/delivery.md`, Batch queue and Audio stems; `core/src/export/batch.rs`; `core/src/export/stems.rs`; `app/src/main/java/app/framewell/export/ExportQueue.kt` |
| Audio-only export with an audio solo now leaves out video sound, as the mixdown already does. This changes existing output while a solo is active. Not run on a device. | `core/src/reference/timeline/selection.rs` (`sounding_video`); `docs/delivery.md`, Audio stems |
| CT-4.10 requires a device test for audio-only export. No result is recorded in this repo. README lists the test as done. See section 9. | CT-4.10; README, Tested |

## 7. Storage, safety and updates

| Limit | Evidence |
|---|---|
| Projects are stored in app storage only. Export writes to a chosen folder or to the gallery. | Appendix B ST-10 |
| Editing while a card is disconnected: offline sources are marked. The edit path is not tested. | Appendix B ST-7 |
| Relink checks identity in two places (Kotlin and core). Whether the two agree is not checked. | Appendix B ST-9 |
| Crash recovery has host tests for a kill during a save and for edits committed before a kill (`core/tests/forced_kill.rs`). No device kill has been run. | Appendix B PM-4 |
| Frame-accurate scrub: frame accuracy is not tested. | Appendix B GA-8 |
| Golden-frame export: the Android diagnostics screen encodes each opaque golden scene as a 256 by 256 block upscale with the export encoder, decodes it, and compares the block centres with the reference at 8 code values. Not run on a device. Three transparent scenes are missing, since H.264 keeps no alpha. Project-level golden tests exist. No soak test. | Appendix B GA-10; `docs/golden-captures.md`; `core/src/render/golden/export.rs` |
| Import fuzzing is a seeded mutation loop only, with no cargo-fuzz target. A nightly workflow exists at `.github/workflows/nightly-fuzz.yml` and has not run. | Appendix B GA-4 |
| The app requests internet access for updates and on-demand model downloads. Background matting downloads the pinned model after consent and processes clips on-device. | `app/src/main/AndroidManifest.xml:9`; `device/UpdateChecker.kt`; Appendix B GA-2 |
| The update check runs at most once a day and opens the release page. The user starts the install. The device check is pending. | `ui/update/UpdateSchedule.kt:5`; Appendix B GA-11; CT-RC-5 |
| The release APK is signed only when `keystore.properties` exists. Otherwise the release build is unsigned. | `app/build.gradle.kts:34-43` |
| The release workflow publishes a GitHub release on every push to `main`, and needs four repo secrets. Pinned action versions are not checked. | Appendix B §6 and release row; `.github/workflows/release.yml`; CT-RC-5 |
| The Android unit tests and the Gradle build were not run in this pass. | Appendix B §6 (Not verified) |

## 8. Not checked or not decided

| Item | Evidence |
|---|---|
| Licence statement. The dependency results are in `docs/licence-check.md`. The Media3 licence text, codec patent terms, AV1 royalty status and Huawei SDK terms are open. | CT-RC-4; `docs/licence-check.md` |
| Developer verification: decide whether to register before public release. | CT-RC-9 (decision for Darrell) |
| Name and logo policy, and name checks (GitHub, trademark registers, Google Play, App Store). | CT-RC-6; Appendix B GA-13 |
| Graphics: merge the GLES-only build as an interim step, or hold until Vulkan lands. | CT-0.3 (decision for Darrell) |
| Audit ledger location: keep `docs/audits` in the repo, or move it out. | CT-0.2 (decision for Darrell) |
| Huawei NPU route is built for matting and the caption encoder but has never run on a device. It is used only after its first output matches the current route, and falls back on any error. The build downloads Huawei libraries and converts models; if that fails the APK has no NPU route. Releases include Huawei libraries on the basis of their integration guide; no written redistribution consent was obtained. | `docs/huawei-npu-route.md`, Licence basis; CT-7.1, CT-7.2 |
| ML inference: the LiteRT runner (`ml/MlRunner.kt`, `ml/LiteRtEngine.kt`) runs one model, Whisper, for captions (`ml/speech/SpeechTranscriber.kt`, called from `ui/captions/CaptionsPanel.kt`). The model is downloaded at run time (`ml/speech/SpeechModelDownload.kt`), not bundled. The accelerator choice (NPU, GPU or CPU) is unverified on any device. Huawei NPU libraries are bundled when the build can fetch them. | CT-7.5, CT-7.6 |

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
| Colour routes | No colour route has a device record. See `docs/colour-support.md` §2. |

Action: record the MatePad run (date, build, commit) in `docs/device-gates.md`, or remove the claims from the README. Then update this list.

## HDR preview

Managed Program preview uses the native Software, GLES or Vulkan compositor and presents SDR Rec.709. HDR masters are shown through a V2 SDR simulation of the selected sequence master. Media3 uses device colour processing and is labelled as an approximate preview for managed sequences. Mixed `ColorInfo` remains unsupported by the Media3 compositor. Legacy Software preview retains V1.

- Native HDR video decoding requires the decoder to confirm BT.2020 with the expected PQ or HLG transfer and P010 output. A decoder that cannot confirm them reports a source error.
- Native GLES and Vulkan upload managed source RGB as RGBA32F. The GLES intermediate carries float bits in RGBA32UI and Vulkan uses float32 storage buffers. Their final SDR surfaces/readback are 8-bit. HDR delivery uses the Software/P010 encoder input path.
- Media3 records the format of successful LUT and curve uploads. HDR LUTs and HDR effect contexts require half-float storage for these tables. Device colour precision and preview parity still need measurement.

- Before the native proxy path, Media3 proxies used the library default `HDR_MODE_KEEP_HDR` (read from the Media3 1.11.2 bytecode). An HDR source's proxy was then either written HDR-coded or failed with `ExportException` 4003 (from the library code, not run). The Media3 fallback now sets `HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL`. See Proxies.
- Auto no longer reports `unsupportedComposition` when the OpenGL ES probe fails and Vulkan passes. It keeps the Vulkan choice, and Media3 draws the HDR timeline. Explicit Vulkan still reports `unsupportedComposition` for a timeline it cannot draw. Host tests cover the choice only (`render/renderer.rs`). Not checked on a device.
- HDR media uses its original file, not a proxy, unless it is offline (`reference/timeline/source.rs`). Proxies are always SDR (see Proxies), so an offline HDR clip is decoded as SDR from its proxy, and the window mode treats it as SDR (`render/software/plan.rs` `need`, `render/hdr_display.rs` `source_hdr`). Legacy proxies with no manifest are judged under Proxies. `SourceOverlay` attaches an offline proxy only when `ProxyVerifier.verdict` reports it usable. Not run on a device.
- The source monitor does not switch the window mode on its own.

## Proxies

- Proxies are made by the Rust engine (`core/src/media/ndk/proxy`) with MediaCodec decode and the platform H.264 encoder. Not run on a device. Speed is not measured. The CPU path has no zero-copy route, so it is expected to be slower than the Media3 path.
- Output is 8-bit H.264, High profile where the encoder accepts it, with a 1 s I-frame interval and no B-frames. Scaling to the proxy height is nearest-neighbour. Height is capped at the proxy height, dimensions are even, and bitrate is width × height × frame rate × 0.14, clamped to the encoder's range. A source with no frame rate uses 30 fps.
- Frame timing keeps source timestamps, so variable frame rate is kept. Rotation is applied by the YUV layout (`media/ndk/yuv.rs`). Not checked on a device.
- Audio: AAC is copied without re-encoding. Other audio is downmixed to stereo, resampled to 48 kHz, and encoded as AAC at 128 kbps.
- HDR (HLG or PQ) sources are tone-mapped on the CPU to BT.709 SDR and tagged SDR. The Media3 fallback uses `HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL`. Tone-map colour is not checked on a device.
- Media3 takes over one segment when the engine reports a fallback: the video codec is neither AVC nor HEVC, no hardware H.264 encoder takes a YUV layout the engine fills, a decoder, extractor or encoder cannot be created, a codec error happens during the segment, or the segment has neither audio nor video. The fallback is logged, not shown in the UI.
- Pausing cancels the native call. The partial segment is deleted and restarted on resume, as before.
- A proxy is reused only when the engine wrote a manifest for it. The manifest is written after the finished file is probed, and only when the file is BT.709, limited range, SDR transfer, 8-bit H.264 with the planned duration (`core/src/media/proxy/manifest.rs`). It records the file size, the source fingerprint, the source colour and the baked transform (`sdr-pass/1` or `hdr-to-sdr/1`). A change to the cache identity (`identity.key`) clears the segment checkpoint.
- A file with no manifest is judged by its tags (`core/src/media/proxy/verdict.rs`). An SDR-tagged file made from an SDR source is migrated, not regenerated. A file that is HDR-coded, untagged, tagged with unknown values, or has no video is not used. When the original is online, the app regenerates it.
- A manifest stops applying when the source fingerprint, the baked transform, the file size or the probed facts change. A manifest from a newer format, or with no version, is not trusted.
- A new proxy replaces the old one only after it is verified. The engine writes `proxy.candidate.mp4`, and the app moves it into place atomically with its manifest. A cancelled or failed job keeps the previous `proxy.mp4`.
- Segment parity: every segment must probe as BT.709 limited SDR 8-bit AVC with the planned duration. Dimensions, audio presence and frame rate must match the first segment. A mismatched segment is rebuilt once on the other route (native or Media3). If it still does not match, the job fails.
- Thumbnail files and memory entries include the media source revision. Auto Color work is cancelled and any proposal is cleared when its media or clip inputs change. There is no pre-render cache in this checkout. Scope snapshots, output evidence and export checkpoint invalidation are not covered by this change.
- Probing reads container and codec tags only. The bitstream VUI is not parsed, and the profile is not compared between segments.
- Not verified: device output; whether Media3 output carries BT.709 limited SDR tags (if not, its proxy is not published); whether the final proxy container carries those tags for native output (if not, nothing is published); A/V sync at segment joins; seeking accuracy of the audio copy; segments with no video frames (possible gap in video); and speed against Media3.

## Renderer probe (GPU-6)

Auto runs the probe in an isolated process before it picks a GPU renderer. Each step is recorded as pass, fail or unsupported in the probe record (`renderer-probe.json`) and in the `RendererProbe` log line. The UI shows only the reason for a failed renderer.

| Limit | Evidence |
|---|---|
| The probe has not run on a device. The Android build compiles the Android-only probe code (Gradle `preBuild` runs `cargo build --release --lib --target aarch64-linux-android`), but clippy and `cargo test` run only for the host, so that code gets no lint or unit test. This change was not compiled for Android here. | GPU-6; `app/build.gradle.kts` (`buildRust`); `.github/workflows/ci.yml` (Rust core job) |
| `zeroCopy` checks import with an allocated AHardwareBuffer and an external YCbCr sampler. It does not exercise the decoder or qualify live preview. | `core/src/render/vulkan/external.rs`; `core/src/render/vulkan/mod.rs` |
| `decode` decodes the bundled clip on the CPU. `decodeImage` uploads that frame to a Vulkan image and reads it back, and the readback must match exactly. The render step uploads the frame again, so the read-back image is not the one that is rendered. | `core/src/render/probe/exercise.rs`; `core/src/render/vulkan/batch.rs` (`read_back`); `core/src/render/vulkan/upload.rs` (`copy_out`) |
| The test clip is one 8-bit frame of 64 by 64 pixels, `app/src/main/res/raw/renderer_probe.mp4`. It does not test 10-bit, HDR, log or other sizes. | `core/src/render/probe/exercise.rs` (`SIZE`) |
| The render step covers the five blend modes in `BlendMode`, and compares each with the Software renderer within one code value. A new blend mode needs an entry in `MODES`. | `core/src/render/probe/exercise.rs`; `core/src/model/clip.rs` |
| The OpenGL ES probe runs `lut`, `pipelines`, `decode`, `render` and `compare`. It has no device, zero-copy or readback step. | `core/src/render/probe/exercise.rs` |
| A failed `zeroCopy` check does not fail the renderer. This diagnostic is independent of the live decoder-buffer preview. | GPU-6; `core/src/render/vulkan/mod.rs` |
| The Vulkan struct layouts and constants were checked against the NDK 29.0.14206865 headers by a host-compiled comparison. The FFI declarations were checked for parameter count and parameter class only. This does not replace a run on arm64. | NDK headers under `android-sdk/ndk/29.0.14206865`; the comparison is not in the repository |
| `rendererProbeUs` in the device profile holds the elapsed time of each renderer's probe, Vulkan and OpenGL ES. Individual checks are not timed. | `app/src/main/java/app/framewell/device/benchmark/DeviceProfileStore.kt`; `core/src/render/probe/mod.rs` (`timings`) |

## External Program monitor (G4, EXT-01–08)

- The software, OpenGL ES and Vulkan preview paths expose the completed Program frame. The external surface is 8-bit RGB by default. On OpenGL ES, Software and Vulkan, a PQ or HLG master is sent as 10-bit RGB (RGB10_A2) only after EGL reports the matching BT.2020 PQ or HLG colourspace, the surface dataspace matches, and the buffer format is RGBA1010102. The window colour mode is then set to HDR. A display without the matching HDR type, or any rejected or failed HDR surface, falls back to a labelled SDR simulation, and the panel says when HDR output failed. An SDR simulation is identified when the preview renderer has already performed the HDR-to-SDR conversion. Reference-display colour and the physical link's depth, transfer and metadata are unmeasured.
- OpenGL ES reads an RGBA8 Program target after the existing presentation shader. For HDR, a capture shader writes packed RGB10 words into that target instead. Vulkan keeps its CPU-visible RGBA8 output for SDR and runs a `PresentHdr` compute stage into a second buffer of packed RGB10 words for HDR. Software packs its float composite into RGB10 words in Rust (`render/software/program_words.rs`) and never upconverts 8-bit output. The second surface has a one-frame pending queue and its own submission worker. The GLES readback still runs on the preview renderer thread. External raster detail follows the current preview cap and effects settings.
- Media3 supplies one video output. An open external presentation uses the native software renderer for both screens when it can compose the sequence with the current preview settings. Missing or unsupported clip inputs and disabled preview effects can prevent the handoff. A software frame failure restores the editor route until the next connection. Direct PQ and HLG output is written for OpenGL ES, Software and Vulkan. None of the three has run on a device. Zero-copy GPU fan-out, independent per-sink HDR-to-SDR conversion and device qualification of each HDR surface are still open. The playhead and audio handoff have not been verified on Android.
- The monitor panel shows app-side submission timing for each surface: the first submission after frame readiness, the local-to-external submission skew on the same frame, and the median, p95 and worst of the last 30 first submissions. The panel also reports the external frame PTS, a local cadence drop estimate, Android thermal status, and p95 GPU preview call time across 30 sampled external submissions. The GPU call time includes capture. These measure app timing only. Physical TV latency and cable-to-picture time show as unavailable until a frame counter and synchronized capture measure them (EXT-08).
- G4 remains open. Run E01–E12 on simulated displays and wired SDR and HDR chains. Record device, firmware, adapter, TV, mode, renderer and Android observations. Measure at least 30 trials for first submission, cable-to-picture time, app-side PTS skew and physical TV latency. Compare drops, p95 render time, GPU memory, audio drift and thermal recovery with single-display playback over 30 minutes.

- **Software and Vulkan external HDR is written but not verified (PRD §13).** Both reuse the OpenGL ES HDR window and its packed RGB10 words. Neither has been compiled or run. The `PresentHdr` shader needs the NDK glslc, which this environment does not have, so CI must compile it. The Vulkan FFI is hand-written (`render/vulkan/ffi.rs`) and no `ash` crate is in the registry, so the new Vulkan calls were checked by reading only. A surface that is not confirmed falls back to the labelled SDR simulation.

## Camera profiles, LUTs and Auto Color (P1-B)

- **One input transform.** When a conversion LUT is loaded, the built-in log transform is skipped on the GLES path, so the two never stack. If the conversion LUT cannot be loaded, preview degrades that clip's conversion stage. Export holds on a missing or changed LUT record (`core/src/export/route.rs`, `lut_problem`). The route check that uses `lut_record_problem` is tested by `core/tests/export_lut_hold.rs` (written, not run). Export re-checks the record before it saves to the destination (`ExportPipeline.kt`). That Kotlin step has no test and no device run.
- **Conversion LUT strength is fixed at 100%.** Look LUTs keep the intensity slider. No adjustable conversion strength is built; the fixed value is the documented choice. A conversion LUT samples the clip's working-space values, which are the encoded source for SDR, and it ignores the declared LUT colour space.
- **Look intensity blend.** Intensity mixes the LUT result with the graded value in the working encoding: display-encoded for SDR, and PQ or HLG encoded for HDR. It is not a linear-light blend. At intensity 0 the LUT pass is skipped.
- **LUT records.** Each import copies the `.cube` file into its own folder with a `lut.json` record: SHA-256 digest, table size, atlas size, whether the domain was declared, and interpolation (trilinear). Every import starts as Rec.709. The LUT section shows the record and lets the user change the colour space, and the choice is saved on the clip.
- **Accepted and rejected input.** Only 3D `.cube` tables are accepted. Rejected tables report the line and reason at import, for example `LUT_1D_SIZE` tables, unknown keywords, non-finite values, invalid domains and wrong entry counts. `LUT_3D_INPUT_RANGE` is read as a declared domain.
- **Atlas size.** The GPU atlas keeps the table size when `size × size` fits in 4096 texels. A 65-point table therefore becomes 33 points, which is exact at every shared node of the two grids, and the reduction is recorded as `approximated`. `parse_cube_with_domain` returns the full 65-point table. Current CPU and GPU consumers still call `parse_cube`, so they receive the fitted table.
- **Atlas precision.** The LUT record reports `atlasPrecision: float32` for the native GLES, Vulkan and software routes. Their tables stay float32 (`core/src/render/lut/atlas.rs`; `core/tests/render_lut_atlas.rs`). The Media3 path (`render/visual/GlTextures.kt`) uploads half-float when the GL context supports it. Without half-float storage it uploads 8-bit for SDR LUTs, and an HDR LUT fails the upload. The 8-bit case is logged under `FramewellColour`, and the viewer status line now shows a detail line for it (`viewer_status_lut_eight_bit_detail`, fed by `GlTextures.lutEightBitFallback`). The line is not checked on a device.
- **Residual and out-of-cube values.** The GLSL clamps the LUT input to the cube and adds the LUT's change back to the unclamped light. In HDR this keeps highlights above the cube. In SDR the output is clamped to 0–1 as the display range requires. The formula exists only as GLSL text in `render/working_space.rs`, and no host or device test checks it against independent vectors yet.
- **Auto Color input.** Auto Color samples five frames from the source media through the thumbnail cache. Those frames are RGB565 decodes stored as JPEG, analysed as gamma-encoded code values in an 8-bit container, before any grade. The analysis never reads the graded preview. HDR clips (PQ or HLG tags) are not analysed: a thumbnail decode is not an HDR measurement, so the button is disabled with a reason.
- **Auto Color proposals.** A result opens a review dialog showing lift, gamma and gain and any warnings. Apply writes one edit to the auto correction, which can be undone. Manual lift, gamma and gain, saturation, hue, lightness, curve and LUT are kept.
- **Verification status.** The Rust LUT parser and atlas fitting were built and tested in a scratch crate (7 tests passed, including the native float32 precision check). The HDR gate test and the Kotlin changes have not been compiled or run. GLES LUT sampling, LUT intensity at 0%, 50% and 100%, Auto Color on real footage, and LUT replacement at the same path have not run on a device.

## Mixed dynamic range sequences (P0-G)

Status: Cargo and Gradle checks were skipped under the VPS memory limit. This work has not been checked on an Android device.

- **Composition domain.** Export of a PQ or HLG sequence, of a sequence with any HDR clip, or of an HDR target composes in linear BT.2020. Working values are float32, with 1.0 representing 100 nits for an SDR master or 203 nits for an HDR master. The PRD asks for 1,000 nits; see `docs/colour-support.md` §10. An SDR-only sequence with an SDR target keeps the previous encoded-domain path.
- **GLES and Vulkan.** Both use the same shaders and Rust-generated transfer constants for mastered composition. Managed mixed PQ/HLG/SDR can use either GPU renderer for SDR delivery where the encoder accepts that input. HDR delivery uses Software because the GPU encoder paths output 8-bit SDR.
- **Media3.** Managed delivery requires a native renderer. Viewer fallback to Media3 is marked approximate because its platform-managed colour processing has no shared V2 composition pass.
- **HDR to SDR.** The V2 transform uses a reciprocal square-root shoulder above a knee of 0.9 relative to 203 cd/m² diffuse white. It maps diffuse white to about 94.23 cd/m² and approaches 100 cd/m². Highlight recovery lowers the knee toward 0.8 to increase highlight separation. Legacy decoding uses V1. The PQ and HLG output shoulders start at 1,000 and 750 cd/m² respectively. The HDR-to-SDR correction has independent host reference values and still needs device verification.
- **Preview of mixed timelines.** Native previews use the same contributor mapping as export. A native SDR preview of an HDR master applies the master’s output shoulder and then the V2 viewing transform. An explicit SDR export uses the V2 delivery transform from the composite. Preview resolution, proxies and 8-bit display quantisation can change the on-screen samples.
- **Creative LUTs.** A LUT in PQ or HLG space is applied in that space (`core/src/color/master/lut_space.rs`). The CPU, GLES and Vulkan honour the clip's LUT space. The Media3 colour path remains approximate.
- **Export start.** A sequence without a resolved master cannot start export. Legacy projects keep the inferred master, so existing SDR projects still export. Each LUT's digest is checked against `lut.json` before export; a missing or changed record holds the job.
- **Held frames.** Tail plans key held images by selected source, source revision, effective interpretation and source timestamp. They request RGBA_F16 for high-precision sources and keep the hold only when a PNG round trip retains the required pixel configuration and PQ or HLG colour space. If extraction or verification fails, export stops instead of inserting a transparent gap (`render/timeline/HeldFrameFiles.kt`, `TailSequenceBuilder.kt`). The Media3 held-frame path remains unverified on devices.
- **Reverse playback.** Native preview and export use the same descending source timestamps and seek back to a sync sample when the required picture is outside the decoder’s small frame buffer. Long GOPs can require repeated decoding. Reversed clips and their linked audio are muted in preview and export. Media3 video and timeline interchange hold with a reason when reverse is required. Timeline thumbnails are approximate images at the mapped source times. M10 has host cases for PQ hold selection, compositing and checkpoint identity. Android reverse seeking, its performance and HDR precision across an actual resumed export remain unverified. Native HDR uses the existing BT.2020 PQ or HLG P010 decoder path and floating-point compositing. An SDR preview or thumbnail uses its existing display conversion.
- **Reference and diagnostics.** A pinned software reference retains its sequence, revision and time when the export screen opens and closes. Paused viewer diagnostics replay the frame at preview resolution and mark decoded input excursions, highlight mapping and output clipping separately. False colour and zebras sample target luma or luminance before display adaptation. Gamut warnings flag the sampled colour before the relevant gamut fit or output clamp. The local image and reference use 8-bit SDR display buffers. Legacy HDR and effects-disabled previews can report diagnostics unavailable. The input tap cannot report excursions the decoder has already discarded. Rust rejects export intent on the overlay renderer. Android viewer, clean TV and deliverable behaviour for M15 remain unverified.
- **Preset impacts and cache identity.** The master-change dialog asks Rust for catalog presets whose output target changes. Source held-frame keys are separate from program, monitor and pre-render key domains; derived keys include sequence target, display adaptation, graph revision and precision. No pre-render cache exists, and the derived identity helper is not evidence that sequential, random-seek and resumed pixels match.
- **Dynamic metadata.** Detected dynamic HDR metadata is called out as unsupported in the source inspector. The editor does not preserve proprietary dynamic metadata through grading or export. A compatible phone-video base-layer route has not been qualified.
- **Host coverage.** `core/tests/mixed_range_*.rs` now contains cases named M01–M15 for master stability, mixed composition, range routing, held-frame identity, cache separation, display independence, metadata limits and export diagnostic exclusion. Cargo tests were not run under the VPS memory limit. Reverse retime, real source PTS extraction, device colour parity and chunk-resume pixels remain unverified.
- **Verification status.** The NDK compiler built all 17 Vulkan shaders. GLES shader driver compilation and device colour parity are unverified. This change ran `rustfmt --edition 2024`, `scripts/check-boundary.sh` and `git diff --check`; Gradle and Cargo checks were not run under the VPS memory limit. Golden references may need regeneration because the composition and LUT changes alter output. Device behaviour is unverified.

### Sequence colour and source interpretation

- Existing projects open in legacy colour mode. Managed sequence intent and input overrides are stored independently. An unresolved Automatic master is provisional.
- Android import, relink and a replaced proxy collect extractor tags and attempt to observe one decoded image. The Rust MP4 probe (`core/src/export/mp4/`) reads only the box headers, `moov` and the first four samples of the selected video track through the descriptor window, so files of any size are covered. It selects the track by the extractor's track ID and returns no container evidence when that is ambiguous. ICC presence comes from `colr` boxes and chroma siting from the SPS VUI. Fragmented MP4 (`moof`) takes its colour description from the `moov` sample entry only, with no sample-level probe. Matroska and WebM give container evidence from the `Tracks` element (`core/src/export/matroska/`): codec, colour and `CodecPrivate` headers. An absent colour field is read as unspecified. Other containers have none. This is tested on synthetic bytes only. The legacy-to-managed A/B comparison and the master-change comparison are rendered in Rust (`core/src/render/software/comparison.rs`) and shown in Sequence Settings. They were not compiled or run on a device. Gain maps are not reported for video. A replaced proxy re-probes its original and saves only changed evidence. There is no track-switch UI, so that trigger is not exercised. Actual decoder transformations, chroma siting and ICC support are not qualified on a device.
- Sequence Settings displays policy and luminance changes plus affected delivery preset targets. The master-change comparison renders the saved and proposed masters at the playhead through the viewer transform, as software previews at reduced size (at most about 1920×540 output pixels, side by side or wipe). It is labelled as an approximation, not device output. Its changed-pixel and clipping counts describe that preview only: pixels at output white, not the delivered file or any monitor. Titles follow the Rust text raster in both pictures. Source frames come from the same decoders as software playback, so a source that cannot be decoded shows the comparison as unavailable. The use of input interpretation and pre-mapping controls across renderers still needs device qualification.

## Graphics, stills and range capability (P1-A)

Status: implemented by reading only. Cargo and Gradle were not run because the build machine lacks memory. Two scratch `rustc --test` builds passed: the still-image module (8 tests) and the Display P3 matrices in `core/src/color/gamut.rs` (3 tests). The compositor, dissolve and route tests in `core/tests/compositor_mixed_inputs.rs`, `core/tests/compositor_dissolve.rs` and `core/tests/export_mixed_range.rs` were written but not run.

- **Per-element input transforms.** Titles, captions and generators always enter through the SDR graphics transform, whatever their clip source profile says. Adjustment layers take the composite behind them as linear light. Before this change they re-applied the transfer curve to linear values in a mastered render. Stills take their transform from the profile evidence described below.
- **Capability over the requested range.** Export holds, the renderer choice and the software route use only clips that touch the requested range. A clip that dissolves into the range also counts. The LUT check runs on the same clips, so an off-range clip with a missing LUT no longer holds the job. Per-frame delivery decides mastering from the clips at that frame.
- **Stills.** The Kotlin adapter passes the first 256 KiB of the file (`PreviewFiles.stillHead`). Rust reads: JPEG ICC profiles (split APP2 segments), JPEG EXIF orientation, JPEG XMP `hdrgm:` markers for Ultra HDR gain maps, XMP markers for dynamic metadata (`hdr10plus` or `st2094`, a heuristic), and PNG alpha and `sRGB`/`iCCP` chunks. Orientation is applied in Rust to the decoded pixels. The Kotlin decode path has not been checked on a device for orientation or colour.
- **Not decoded.** PNG `iCCP` profiles are inflated (up to 4 MiB) and identified like JPEG profiles; a damaged profile is reported as unsupported. A profile that does not fit in the first 256 KiB is not seen, and the still is treated as having no profile. HEIF/HEIC primary-item `colr` boxes (nclx, ICC) and gain-map auxiliary items are read. Dolby Vision `dvcC` and `dvvC` boxes on the primary item are read as dynamic metadata and hold HDR delivery. HDR10+ in HEIF is detected when its ST 2094-40 SEI sits in the primary item's first 4 MiB of bitstream read from a file path, or the first 256 KiB for a content URI (`core/src/color/still/heif_item.rs`, `hevc_sei.rs`), and then holds HDR delivery as dynamic metadata. A SEI beyond that window, or a suffix SEI after the first slice, is not seen, so the absence of a SEI proves nothing. Content URIs read only the 256 KiB head. Detection is tested on synthetic bytes only. Two disagreeing `colr` boxes on the primary item are unsupported. ICC profiles with other colorants or LUT-only profiles are unsupported. A still with no profile is read as sRGB. This is an assumption, not measured evidence. Unsupported stills are read as their sRGB base layer.
- **Named blockers.** An HDR delivery holds with the element name when a still has a gain map, dynamic metadata or an unsupported profile, and video holds name clips with unresolved or unsupported source interpretation. Changed LUT holds name their clip. Only file-path media are inspected for still metadata. Content URIs have no header evidence and are not blocked.
- **Explicit HDR delivery on an SDR sequence.** The Kotlin request sends `hdrOverride: pq` for HDR10 presets. The route builds `outputTransform: sdrMasterToDiffuseWhite203`, mapping SDR diffuse white to 203 nit with no highlight expansion. HDR detail is not restored. Before export starts, the proof panel renders the PQ target at the range start or the editor playhead using the Rust software delivery transform. It converts the float BT.2020 PQ result to a labelled 8-bit SDR display simulation at preview resolution. Encoder output, full-resolution parity and display accuracy remain unverified.
- **Mixed transfers and Media3.** The pinned `media3-transformer` 1.11.2 AAR (Gradle cache) contains the string "Format changes are not supported." in `ExoAssetLoaderBaseRenderer`. This is static string evidence, not a device run. Managed mixed-transfer exports use native GLES or Vulkan for SDR when supported, or Software for HDR.
- **Graphics white.** Sequence Settings offers 100, 203, 300 and 400 cd/m² for PQ and HLG masters only. Older projects default to 203 cd/m². SDR graphics and SDR video clips in a PQ or HLG master scale their SDR white to the selected value once per layer before blending, and preserve each layer’s alpha. HDR clips are not rescaled. A PQ or HLG look LUT on SDR content uses the same white. The intermediate uses float32 on Software, GLES and Vulkan, with 203 cd/m² per linear RGB unit in HDR. Preview, scope and export code share the setting. Device parity and encoded output remain unverified. The Media3 visual path (`render/visual`, Kotlin) keeps fixed 0.203 working-space constants from `core/src/render/working_space.rs`. Rust sends managed PQ and HLG previews to Software when native GPU composition is unavailable.
- **Dissolves.** Transitions blend in linear light in the mastered domain. The HLG reference display is the existing 1,000 nit, gamma 1.2 model. Untested beyond the host cases above.
- **Not done.** Clip-level disable does not exist in the model. Muted tracks are excluded.

- **HDR held frames below Android 14.** A PQ or HLG held frame cannot be verified before API 34, so it is not produced on Android 12 and 13.

- **Graphics white on the Media3 route.** Legacy HDR projects can still use Media3 before upgrading their colour policy. The Media3 clip shader (`render/visual/ClipShaderSource.kt`) has no SDR-white mapping for ordinary SDR clips, and its key and Rec.709 LUT steps use a fixed 203 cd/m² constant. Managed HDR uses Software when native GPU composition is unavailable. Device parity remains unverified.

## Independent export inspection (PRD §9 step 5)

- **What it does.** `scripts/check-export-decode.sh FILE` reads stream and first-frame colour tags with ffprobe and compares them with the `--expect-*` values given. It then decodes one frame with ffmpeg to raw coded samples, with no RGB conversion, and compares the Y, Cb and Cr codes at `--sample X,Y:Y,CB,CR` positions. Exit 0 means every check passed, 1 means a check failed, and 2 means a usage or tool error.
- **Limits.** Container and codec tags are not parsed separately; the script compares the stream-level and frame-level values that ffprobe reports. Only yuv420p and yuv420p10le are read. Rotation side data, encoder delay and PTS matching across a whole file are not handled; the frame is chosen with `--time` and input seeking.
- **Verification.** Run locally with ffmpeg and ffprobe 7.1.6 on synthetic lossless HEVC (libx265, 64×64, BT.709 limited, 8-bit and 10-bit). Pass and fail cases behaved as expected, including a wrong transfer and a wrong patch code. A 256×256 10-bit BT.2020 PQ fixture (lossless libx265 with `setparams` tags) passed every check, and the same file with `--expect-transfer arib-std-b67` failed with exit 1. The `export-decode` job in `.github/workflows/ci.yml` runs that fixture on a runner. That job has not run yet. It has not been run on a real MatePad export.

## Image-sequence export

- PNG image-sequence export is available in all builds. The device checks below have not been run.
- PNG uses the same Rust float32 RGB delivery renderer and frame clock as native video. SDR delivery RGB is transfer-encoded BT.709. PQ and HLG compose in linear float32 BT.2020 and are transfer-encoded at delivery. PNG flattens alpha against black, stores full-range RGB at the selected 8- or 16-bit depth, and writes cICP tags with matrix 0. Confirmed 10-bit video and HDR output require 16-bit PNG. The video decoder accepts confirmed 8-bit YUV 4:2:0 or 10-bit P010. Text uses Android’s 8-bit ARGB graphics raster, which enters the same Rust graphics mapping as video export.
- Rust checks the selected range, source precision and tags, workspace identity, and space before rendering. It stages one PNG at a time, checks its chunks and SHA-256, then publishes through a pending MediaStore row. Resume verifies published names and bytes before advancing. Pausing retains the job. Discarding removes its staging data and pending row and leaves already published frames in the chosen folder.
- Supported destinations are Pictures folders on primary shared storage. Cloud providers, removable storage, unverified provider publication, GPU readback, additional image formats and audio are outside this route. Imported stills, unresolved or legacy masters, manual video source interpretation, formats with an unconfirmed YUV matrix or unsupported precision, detected dynamic HDR metadata and HDR contributors in an SDR sequence hold with a reason. Source and output pictures are limited to 8,847,360 pixels per frame. PNG uses uncompressed DEFLATE blocks.
- Host cases cover planning, 16-bit PQ code values and tags, interruption between publication and checkpoint, low space, changed identity and corrupted destination readback. Cargo tests and Clippy were not run here. Android build, lint and device checks still need to cover cancellation, provider interruption, low space, resume, translated UI, and independently decoded colour tags and samples. Decoder-reported layouts, dynamic metadata detection beyond the inspected source window, and parity between sequential and resumed device frames remain unverified.


### Experimental Vulkan preview and export (CT-1.2, CT-1.11)

Enable Experimental zero-copy route in renderer settings to try direct local presentation, decoder-buffer import and zero-copy Vulkan export. It defaults to off. Decoder-buffer import requires explicit Vulkan selection and a managed preview with one video layer. Auto, stacked layers, stills, reverse and motion-interpolated inputs use the existing routes. MediaCodec renders to an Android ImageReader. When Vulkan exposes a matching 8-bit planar or semiplanar 4:2:0 format or a 10-bit P010 format, the compositor imports the buffer with `VK_ANDROID_external_memory_android_hardware_buffer` and samples it with a YCbCr conversion sampler. An external-only format also requires an Android buffer format that confirms the expected bit depth and a Vulkan maintenance6 descriptor limit. Implementation-defined buffers with unknown precision and unsupported or ambiguous colour metadata use copy decoding.

The sampler takes 8-bit or 10-bit encoded YCbCr codes into the float32 GPU compositor. Rust supplies the same matrix and full- or limited-range values as byte-buffer decoding. The existing compositor applies the SDR, PQ or HLG transfer in float32. Crop, rotation and sampling follow the copy route. Final SDR output remains 8-bit and HDR capture remains packed 10-bit. The local Vulkan swapchain receives the same packed opaque 8-bit SDR RGBA values as the window copy path, with no CPU pixel copy and no additional transfer conversion in the shader. The swapchain requires RGBA8 UNORM, an sRGB nonlinear presentation colour space, identity orientation, and the same extent. The Android compositor’s display handling still needs a parity check. Capture, scopes and the external Program monitor can still require CPU pixel access. The GLES external-texture alternative remains open.

Capability, decode, import and presentation failures use the copy route when the window and device remain usable. The app shows a copy fallback notification and logs the reason. Logcat under `FramewellTrace` records `decode-input=hardware-buffer` after a completed import draw and `decode-input=cpu-copy` with a fallback reason. If a submitted fence stays pending, Framewell disables further hardware-buffer attempts for the process and retains that submission until it can safely release the image and GPU objects. A fence that never signals retains one submission until process exit.

Vulkan export uses the copy route by default. Rust reads back the GPU output, converts it on the CPU with the same matrix and range as before, and sends YUV to the encoder.

With the experimental setting on, 8-bit SDR BT.709 limited Vulkan export presents each frame straight to a MediaCodec input surface (zero-copy route). The window data space is set to BT.709 limited, and the encoder must accept the surface format. The route is not used, and the copy route is kept, for:

- PQ, HLG, and 10-bit (P010) delivery. Their light metadata (MaxCLL and MaxFALL) is measured only on the PQ path, and a P010 surface is not used.
- Software, OpenGL ES, reverse-playback and matted exports.
- Any encoder without a surface input that matches the selected profile.

The codec converts RGB to YUV inside its own pipeline. Its matrix, range and chroma reduction are not proven to match the copy route, so pixel parity is unverified. The existing output checks (`OutputCheck` and the bitstream and timing checks) still run on zero-copy output, but they do not compare pixels. Frame timing uses `VK_GOOGLE_display_timing`. Every encoder timestamp must follow the frame cadence within 1 ms, or the route fails. If the device lacks that extension, setup fails. Any setup, submission, timing or encoder failure (except a user cancel) restarts that part on the copy route, and the status line says so. Device behaviour is unverified.

PQ and HLG delivery continue to use the measured software P010 path.

Android and HarmonyOS device behaviour is unverified. The MatePad still needs decoder-format qualification, colour parity for SDR, PQ and HLG, and a Perfetto trace. This prototype does not meet the full CT-1.11 requirement for preview and export with no CPU pixel copies.

### Background pressure (CT-5.4)

Rust emits the background pacing interval and ML pause decision from the same hysteresis state as preview and export. Thumbnail and waveform generation, audio and colour analyses, stabilisation, LUT preloads and cache cleanup consume the pacing interval at their job or chunk boundaries. Speech and matting wait at their checkpoints when Rust pauses ML. In-flight platform calls and monolithic native analysis steps finish before they can respond to new pressure. Immediate memory-trim callbacks still release memory under pressure.

The policy test exercises engagement and recovery with simulated levels. The test suite, Android compile and lint, and device checks for job pacing and resumption were not run in this workspace.
