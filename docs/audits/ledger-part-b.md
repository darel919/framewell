# Ledger part B: F19–F28 and F31–F40

Read-only audit of PRD §5 and §11 against the working tree. Nothing was built, run, or fetched: no Gradle, adb, git writes, web lookups, or subagents. Library names are PRD candidates or examples. Their licence, version, and ABI are unverified.

- **Baseline:** HEAD `a61cbb0` on `feature/professional-nle-v2`, with 53 uncommitted entries (44 modified or deleted, 9 untracked). The uncommitted work satisfies none of the requirements below. It covers F05 checkpoint resume, a cancellable copier, 24/25 fps presets, an empty migration step table, and a marker update command. Verdicts describe the working tree.
- **Snapshot:** another author changed the tree during this audit. Between 23:33 and 23:36 WIB on 2026-12-24, the F40 diagnostics package was written and wired in, and the old LogStore path was deleted. At 23:34 the tree had 55 modified or deleted and 14 untracked entries. Re-check F40 once that work lands. Other in-scope anchors still match, except `EditorViewModel.kt:196`.
- **Counts:** PARTIAL 7 (F23, F25, F28, F32, F36, F38, F40). MISSING 13. PRESENT-UNQUALIFIED 0.
- **Repo-wide:** no Android test source sets exist (`app/src/test`, `app/src/androidTest`). Rust tests are `core/tests/*.rs` only. CI is untracked: `.github/workflows/ci.yml` runs cargo fmt, clippy, and test, plus Gradle assemble, lint, and `testDebugUnitTest`. I did not audit CI (F07 scope). Untracked files outside this scope contain none of the terms these requirements depend on.
- **Size:** small = one file group, no schema change. Medium = several modules or UI plus core, no schema change. Large = schema change, new subsystem, or new native or ML runtime.

## F19–F28

| **F19** · P2 · MISSING · large | Automatic captions and transcript editing |
|---|---|
| Existing code | Manual text overlays only: `app/src/main/java/app/framewell/ui/captions/CaptionsPanel.kt`, `CaptionEditorDialog.kt`; `core/src/model/clip.rs:7-13` (`ClipKind.caption`). Reusable: `app/.../media/PcmDecoder.kt` (audio decode), `app/.../media/source/EdgeHasher.kt:27` (SHA-256 for file checks). |
| Gaps | No speech model, model manager, chunking, word timestamps, transcript model, cut suggestions, or SRT/VTT I/O. |
| Smallest steps | 1) Model manager for one offline file: explicit download, SHA-256 check, delete. 2) Decode mono 16 kHz PCM through `PcmDecoder`. 3) Native inference behind JNI with cancel and low-memory exits. 4) Transcript model scoped to a sequence (after F31), then editable transcript UI with confirmed cuts. |
| Needs | New: whisper.cpp native build through CMake/NDK (PRD candidate; licence and ABI unverified). Weights: Whisper-class model (licence to verify). Hardware: MatePad RAM and latency; Indonesian and English fixtures. |

| **F20** · P2 · MISSING · large | Background removal |
|---|---|
| Existing code | Chroma key only: `core/src/model/clip.rs` (`ChromaKey`), `app/.../render/visual/ClipUniforms.kt:36` (`bindChromaKey`). The model has no mask type. |
| Gaps | No segmentation, mask cache, temporal smoothing, manual correction, or background replacement. Needs a mask model that F14 has not added yet. |
| Smallest steps | 1) Benchmark a mobile segmentation runtime on proxy frames, with no UI. 2) Mask cache keyed by source hash, model version, and time range. 3) Temporal smoothing. 4) Background replacement as one render stage, then manual correction. |
| Needs | New: segmentation runtime (candidate; unverified). Weights: segmentation model (licence TBD). Hardware: MatePad latency and heat; low-light and multi-subject fixtures. |

| **F21** · P2 · MISSING · large | Motion tracking and reframing |
|---|---|
| Existing code | Attach point exists: `Clip.keyframes` (`core/src/model/clip.rs:44`). The block search in `app/.../render/visual/retime/MotionInterpolator.kt` can seed point tracks. |
| Gaps | No tracker, confidence value, lost-track state, planar or subject tracking, or smart reframe. `Keyframe` has no confidence field (`clip.rs`, `Keyframe`). |
| Smallest steps | 1) Luma point tracker that writes x and y keyframes. 2) Confidence series and lost-track state in the UI, with manual correction overriding keyframes. 3) Reframe proposal as editable keyframes for a target aspect (needs F32). |
| Needs | None for point tracking. Face or subject tracking needs model weights (licence TBD). Hardware: decode throughput for analysis on MatePad. |

| **F22** · P2 · MISSING · large | Stabilization |
|---|---|
| Existing code | None. `MotionInterpolator.kt` gives a per-frame-pair motion field that could seed global translation. |
| Gaps | No global motion fit, path smoothing, strength control, crop solve, analysis cache, or rolling-shutter handling. |
| Smallest steps | 1) Global translation per frame pair with the existing block search, cached by source, range, and settings. 2) Smoothing path with a strength control. 3) Crop or scale solved to avoid black borders, written to `Clip.transform`. |
| Needs | None. Hardware: analysis time on MatePad; synthetic shake fixtures. |

| **F23** · P2 · PARTIAL · medium | Optical flow and retime |
|---|---|
| Existing code | GPU block-match estimator and warp: `app/.../render/visual/retime/MotionInterpolator.kt`, `MotionShaders.kt` (WARP at line 102, mismatch blend at 117-118), `MotionRetimeShaderProgram.kt`. Enabled only when `Clip.smoothRetime` (`core/src/model/clip.rs:26`) is set, speed is below 1, and export is running (`app/.../render/visual/VisualEffectsFactory.kt:42-44`). |
| Gaps | Export only: `exportFrameRate` is set only by the export path (`app/.../export/TimelineRenderer.kt:27`), so preview and export differ. No scene-cut detection inside a clip. The per-pixel mismatch fallback switches to plain blend with no label. No estimate cache. No frame-blend mode, only a boolean. No device qualification. |
| Smallest steps | 1) Replace `smoothRetime` with `retimeMode` {nearest, frameBlend, opticalFlow} (schema). 2) Scene-cut check (luma histogram distance) before `estimate()`; use frame blend at a detected cut. 3) Show active mode and fallback share in preview and export status. 4) Cache estimates per source, range, and settings. |
| Needs | None new (GLES already in use). Hardware: MatePad GPU timing and numbered-frame fixtures before any PASS. |

| **F24** · P2 · MISSING · large | Speech enhancement and stems |
|---|---|
| Existing code | `core/src/audio/effects/denoise.rs` is a fixed high-pass plus tonal notch set (hum removal), not speech enhancement. `core/src/audio/analysis/envelope.rs:4` (`envelope_db`) gives a dB envelope that can drive silence detection. |
| Gaps | No voice isolation, silence detection, stem separation, derived non-destructive assets, or strength control. |
| Smallest steps | 1) Silence ranges from `envelope_db` with a threshold and minimum length, written as markers (small, no ML). 2) Derived-asset model with preview A/B and strength control. 3) Voice or stem model only after benchmarking on the PRD fixtures. |
| Needs | Step 3 only: ONNX or LiteRT runtime (candidate; unverified) and separation weights (licence TBD). Hardware: CPU time and peak RAM on MatePad for long files. |

| **F25** · P2 · PARTIAL · large | Film finishing and color match |
|---|---|
| Existing code | Film grain: `core/src/render/grain.rs` (seeded grain atlas) and `Clip.film_grain` (`core/src/model/clip.rs`). HDR-to-SDR tone map choice in `app/.../export/EncodingSettings.kt`. |
| Gaps | No halation, bloom, highlight diffusion, film-print presets, gamut compression, or shot matching. No preset versioning. |
| Smallest steps | 1) Bloom and halation GLES pass after clip grade, with parameters in a new `Clip` field. 2) Versioned film-print preset data. 3) Shot match as a draft grade from histogram statistics, applied only on confirm. |
| Needs | None new. Hardware: GPU cost at 1080p30 on MatePad; reference chart fixtures. |

| **F26** · P3 · MISSING · large | Multicam and sync |
|---|---|
| Existing code | None. Autocorrelation in `core/src/audio/analysis/beats.rs` is rhythm-only. |
| Gaps | No angle group model, timecode or audio sync, offset or confidence, or angle switching. |
| Smallest steps | 1) Angle group model (needs F31). 2) Audio cross-correlation offset with confidence, reusing envelope analysis. 3) Non-destructive angle switch track. |
| Needs | None new. Hardware: simultaneous decoder limit on MatePad (not measured). |

| **F27** · P3 · MISSING · medium | External display and multichannel audio |
|---|---|
| Existing code | `app/.../device/recording/HeadphoneMonitor.kt` monitors voiceover only. `app/.../media/decode/PcmSamples.kt:31-36` keeps channels 0 and 1 by index parity and silently drops the rest. `app/.../media/proxy/ProxyTranscoder.kt:63` uses Media3 `Presentation` to scale proxies, which is unrelated to display output. |
| Gaps | No external clean-feed surface, no display connect or disconnect handling, no channel map, no explicit downmix policy. |
| Smallest steps | 1) Replace the parity mapping with a named downmix policy and a 6-channel fixture test (small). 2) Clean-feed `Presentation` with lifecycle handling for display and route changes. 3) Multichannel export only on qualified routes. |
| Needs | None new (platform `Presentation`). Hardware: external display, USB-C or HDMI adapter, headphones; route-change runs on MatePad. |

| **F28** · P3 · PARTIAL · large | Interchange import and qualification |
|---|---|
| Existing code | Writers only: `core/src/interchange/edl.rs:6` (`to_edl`), `otio.rs:8` (`to_otio`), `fcpxml/mod.rs:17` (`to_fcpxml`), reached through `app/.../editor/EditorViewModel.kt:196` and `app/.../ui/export/ExportStarter.kt:94`. Tests: `core/tests/interchange.rs` (four: FCPXML escaping, EDL timecode, OTIO gaps, FCPXML retimed span). |
| Gaps | No parser for any format. Writers report nothing unsupported. No relink on import. No malformed-input tests. No evidence of import in a desktop editor. `core/Cargo.toml` has no XML crate (serde, serde_json, jni, crc32fast). |
| Smallest steps | 1) Writers return an unsupported-feature report next to the output (effects, transitions, gain, speed) (small). 2) EDL parser with malformed-input tests. 3) OTIO JSON parser (serde_json is present). 4) FCPXML parser after an XML-crate decision, with DTD and entity expansion disabled. |
| Needs | New: XML parser crate (candidate, e.g. quick-xml; not evaluated). Desktop editors for import checks; BLOCKED until available. |

## F31–F40

| **F31** · P0 · MISSING · large | First-class multiple sequences |
|---|---|
| Existing code | One timeline per project: `core/src/model/mod.rs:19-31` (`fps_num`, `fps_den`, `width`, `height`, `tracks`, `markers`) and `app/.../model/Project.kt:26-40`. Shared library exists: `media`, `bins`, `alloc_id`/`nextId`. Migration scaffold (uncommitted): `core/src/store/migrate.rs:7` (empty `STEPS`). Future-version read-only: `core/src/store/mod.rs:81`. `SetProjectSettings` exists (`core/src/edit/ops.rs:22,69`; `app/.../engine/Command.kt:28`) but no UI calls it. New projects are named only, with 30 fps and 1920x1080 defaults (`core/src/jni_api/session.rs:122-131`). |
| Gaps | No `Sequence` entity. No sequence ID on commands (`core/src/edit/command.rs`). Undo is a whole-project snapshot (`core/src/edit/history.rs:28`). No nested-sequence kind, no cycle check, no per-sequence cache keys (`app/.../export/ExportKey.kt` hashes project and preset), no selector, no batch export, no migration step. |
| Smallest steps | 1) Bump `FORMAT_VERSION` to 2 with a step that wraps legacy fields into `sequences[0]`, keeping IDs; legacy fixture test. 2) Add `Sequence` and `activeSequenceId`; route track, clip, and marker commands to the active sequence. 3) Per-sequence undo history. 4) Nested-sequence `ClipKind` with cycle rejection in `core/src/edit/rules.rs`. 5) Kotlin mirror, sequence selector, export by sequence revision. |
| Needs | None new. Coordinated Rust and Kotlin schema change. `docs/core-contract.md` and `docs/app-contract.md` mark `model/` read-only for module authors, so the contracts need revising first. Hardware: reopen-after-kill check on device. |

| **F32** · P0 · PARTIAL · medium | Native portrait delivery and reframing |
|---|---|
| Existing code | Any project raster is accepted: `app/.../render/OutputFormat.kt:5-14` uses project width and height. Import swaps width and height for quarter turns (`app/.../media/source/AvProbe.kt:42-47`). `Transform` has x, y, scale, and crop (`core/src/model/clip.rs:34`), and the shader applies rotation (`app/.../render/visual/ClipShaderSource.kt:22,112`). Export presets are landscape only: `app/.../export/ExportPresets.kt` (720p, 1080p, 4K). |
| Gaps | Rotation is not stored on `Media`, so the display matrix and coded size cannot be resolved once. Stored width and height are already post-rotation. No portrait presets. No fit, fill, or stretch modes. No safe-zone overlay. Preset width is ignored: output is project size scaled to `preset.height` (`app/.../export/TimelineRenderer.kt:23`), but `app/.../export/EncoderCatalog.kt:29` checks encodability at preset width and height, so the check does not match portrait output. |
| Smallest steps | 1) Store rotation, coded width, and height on `Media` (schema). 2) Check encodability at the real `OutputFormat` raster. 3) Add portrait presets (720x1280, 1080x1920, 1440x2560, 2160x3840), gated by encoder support. 4) Fit, fill, and crop modes per clip. 5) Safe-zone overlay in UI only, never baked into output. |
| Needs | None new. Hardware: MatePad encoder support for each portrait size (not measured here). Gallery check depends on F38. |

| **F33** · P0 · MISSING · large | Frame-rate conform engine |
|---|---|
| Existing code | Rational sequence rate in the model (`core/src/model/mod.rs:23-24`) and `core/src/interchange/rate.rs` (i128 frame rounding). Kotlin `Project.frameRate` is a Float (`app/.../model/Project.kt:41`). Per-clip `speed` and boolean `smoothRetime` (`clip.rs:25-26`). Export rate is an integer preset (`app/.../export/ExportPresets.kt:7`, `TimelineRenderer.kt:27`) with `Math.round(project.frameRate)` as fallback (`app/.../render/OutputFormat.kt:13`). Retime timing takes an `Int` (`app/.../render/visual/retime/FrameTicks.kt:5`). |
| Gaps | No source frame rate or VFR flag on `Media`. `app/.../media/source/AvProbe.kt` reads rotation, size, and duration only. No conform modes, match-to-source offer, mismatch warning, interlace or VFR handling, or transactional rate change. 29.97 and 23.976 cannot export at true rate, because presets are integers and the fallback rounds. |
| Smallest steps | 1) Read source rate and VFR from packet timestamps (not nominal `KEY_FRAME_RATE`) in `AvProbe`, stored on `Media` (schema). 2) Use the rational Rate on the Kotlin side for export and retime. 3) Per-clip `conformMode`. 4) Match-to-source offer on first insert. 5) Transactional `SetSequenceRate` with quantization preview. |
| Needs | None new. Hardware: VFR, 1000/1001, and 50/60 fixtures; MatePad decode and encode timing. |

| **F34** · P1 · MISSING · medium | Color bars and test generators |
|---|---|
| Existing code | None. `ClipKind` has media, title, adjustment, and caption only (`core/src/model/clip.rs:7-13`). `app/.../device/benchmark/TestClip.kt` is a device benchmark source, not a user generator. |
| Gaps | No generator kind, pattern renderer, tone generator, monitor-only bypass, or reference value table. |
| Smallest steps | 1) Generator `ClipKind` with type and duration (default 5 s). 2) GLES pattern generator from a documented code-value table in the declared range. 3) 1 kHz tone generator, default -20 dBFS, muted until enabled. 4) Monitor-only bypass flag. |
| Needs | None new. Reference values must be checked against a normative source (not done here). Hardware: calibrated monitor or meter to sample values. |

| **F35** · P1 · MISSING · large | Offline AI auto color correction |
|---|---|
| Existing code | Manual grade only: `ColorGrade` (`core/src/model/clip.rs`), grade UI in `app/.../ui/grade/`, scopes in `app/.../render/scopes/ScopeAnalyzer.kt`, LUTs in `app/.../render/visual/CubeLut.kt`. SHA-256 helper in `app/.../media/source/EdgeHasher.kt`. |
| Gaps | No percentile or clipping analysis, neutral or white-balance estimate, scene sampling, correction stage, analysis cache, before and after view, or model. |
| Smallest steps | 1) Deterministic baseline in core: percentiles mapped to lift, gamma, gain, applied in a separate `autoCorrection` stage (new `Clip` field). 2) Analysis on proxy frames, cached by source, trim, pipeline, and model version. 3) Apply, strength, reset, undo, and confidence UI. 4) Learned model only after the baseline is measured. |
| Needs | Baseline: none. Model: LiteRT or ONNX runtime (candidate; unverified), weights with licence and checksum, arm64 latency and memory on MatePad. |

| **F36** · P1 · PARTIAL · medium | Subtitle interchange and CC1 |
|---|---|
| Existing code | Caption overlays are `ClipKind.caption` with `TextStyle` (`core/src/model/clip.rs:12,42`), edited in `app/.../ui/captions/CaptionsPanel.kt` and `CaptionEditorDialog.kt`. Caption clips need a video track (`core/src/edit/rules.rs:141,165`). |
| Gaps | No SRT, WebVTT, ASS, or TTML parser. No sidecar writer. No CC1 caption track on the sequence; captions sit as overlay clips. No import transaction, encoding recovery, or overlap report. |
| Smallest steps | 1) SRT parser and writer in core with BOM and UTF-8 handling and a malformed-cue report, with fixtures (small to medium). 2) Caption track per sequence (needs F31). 3) Import as one undoable transaction with merge, replace-after-confirm, or new-track choice. 4) WebVTT, then an ASS or TTML subset. |
| Needs | None new for SRT and WebVTT. ASS or TTML may need a parser crate (approval). Hardware: none. Fixtures: Indonesian, CJK, Arabic, emoji, overlaps. |

| **F37** · P1 · MISSING · medium | Instagram and TikTok delivery presets |
|---|---|
| Existing code | Generic presets only: H.264, HEVC, and AV1 at 720p, 1080p, and 4K, at 24, 25, 30, or 60 fps, landscape (`app/.../export/ExportPresets.kt`). Bitrate slider (`app/.../ui/export/VideoBitrateSection.kt`). Encoder config sets bitrate, HDR profile, and the AAC MIME type only (`app/.../export/EncodingSettings.kt`). Frame-count check before copy (`app/.../export/ExportPipeline.kt:68`). |
| Gaps | No named or versioned social presets, no portrait preset, no profile, GOP, AAC bitrate, or faststart control, no CFR 30/60 choice from source cadence, no bitstream or mux validation (frame count only), no size budget. |
| Smallest steps | 1) Versioned preset table, bundled, with local updates. 2) Encoder settings: keyframe interval 1–2 s, H.264 High where qualified, AAC-LC 48 kHz at 128 kbps. Check Media3 1.11.2 for a faststart option before using it. 3) Post-export check of codec, profile, GOP, audio, and tags with `MediaExtractor`. 4) Portrait 1080x1920 preset after F32. 5) A/B matrix, blocked until platform access exists. |
| Needs | None new if Media3 options suffice. PRD platform pages were not checked in this audit. Hardware: MatePad encode and playback; upload tests BLOCKED. |

| **F38** · P0 · PARTIAL · medium | Immediate gallery publication |
|---|---|
| Existing code | Export assembles a final file in the export workspace, then copies it to a SAF destination picked per export (`app/.../ui/export/ExportStarter.kt:48` SaveDocument; `app/.../export/ExportPipeline.kt:73-74`). `app/.../export/DestinationCopier.kt` copies in chunks, is cancellable, and deletes or truncates partial output on failure. The pending job records `copyStarted` (`app/.../export/PendingExport.kt`). |
| Gaps | No MediaStore use anywhere. No `Movies/Framewell` default. No `IS_PENDING` lifecycle. No persisted gallery URI. No Open or Share action. Copy truncates the destination before writing, so a kill mid-copy leaves a visible partial file. Restart truncates, then re-runs the pipeline with checkpoints (`ExportPipeline.kt:43`). |
| Smallest steps | 1) Insert a `MediaStore.Video` row with `IS_PENDING=1` and `RELATIVE_PATH` `Movies/Framewell`. 2) Copy the verified workspace file through the descriptor, read-check with `MediaExtractor`, then clear `IS_PENDING`. 3) Persist URI and job ID in `PendingExport`; on start, delete only Framewell-owned pending rows. 4) Open and Share through a content URI with read grant. Keep SAF as an optional destination. |
| Needs | None new. Confirm the MediaStore API level against official docs (not fetched; minSdk is 31). Hardware: MatePad gallery query and visibility check, BLOCKED until a device run. |

| **F39** · P1 · MISSING · large | Wireless external program monitor |
|---|---|
| Existing code | None for output. No NSD, RTSP, WebRTC, SRT, or socket code. `app/.../media/proxy/ProxyTranscoder.kt:63` uses Media3 `Presentation` for scaling only. |
| Gaps | No clean-feed output from the final render graph, no encoder surface, transport, discovery, pairing, receiver stats, or quality tiers. |
| Smallest steps | 1) Wired clean-feed output from the final render graph to a `Presentation` surface, with no screen capture. 2) Paused-frame PNG reference export, separate from the stream. 3) Network path after a transport decision: trusted-LAN RTP first, then authenticated transport. 4) Discovery, pairing token, and explicit start and stop. |
| Needs | New: WebRTC or RTSP/RTP library (candidate; unverified). Platform: NSD. Hardware: wired display, LAN receivers, Wi-Fi congestion, thermal soak. BLOCKED without them. |

| **F40** · P0 · PARTIAL · medium | Crash watchdog and persistent diagnostics |
|---|---|
| Existing code | Live path, untracked `app/.../diagnostics/`, started from `app/.../FramewellApp.kt:7-11`. `Diagnostics.kt` owns a `LogRing` (20 MB in two segments, 7-day pruning on start, torn-line repair, clear), `SessionMarker`, `CrashHandler` and `CrashMarker` (redacted, 12 frames), `ExitReader` (`ApplicationExitInfo` with trace), `ExitCorrelator` and `ExitCause` (writes `last-exit.json`), `HeartbeatWatchdog` (1 s beat, 3 s stall, 60 s capture cooldown), `ForegroundTracker`, and `DiagnosticsExport` (ZIP of logs, summary, crash, trace). UI: `app/.../ui/diagnostics/DiagnosticsSection.kt` (export, clear with confirm) and `LastExitSummary.kt`. Panic boundary unchanged at `core/src/jni_api/boundary.rs:14-19`. In the working tree, `LogStore`, `CrashReporter`, `LogRedactor`, and `LogsSection` are deleted. |
| Gaps | Rust panic payload is still dropped (`boundary.rs:18`, `Err(_)`) and never logged. No native breadcrumbs or symbol and build IDs. No recovery flow to reopen the last valid revision or resume an eligible job; `LastExitSummary` only shows the cause. Watchdog, exit correlation, and ZIP export have no device run. No unit tests exist for the package (no `app/src/test`). |
| Smallest steps | 1) Log the Rust panic payload in `boundary.rs` before returning the error. 2) Recovery flow: reopen last valid revision and resume an eligible job, driven by `last-exit.json`, with a manual-action path. 3) Native breadcrumbs and build IDs for the native crash path. 4) Unit tests for `ExitCause` classification, `LogRing` pruning and torn-line repair, and `Redactor`. 5) Device runs for Java exception, native abort, ANR, SIGKILL, and force-stop. |
| Needs | None new (platform APIs; `ApplicationExitInfo` is API 30+, and minSdk is 31). Hardware: deliberate Java exception, native abort, ANR, SIGKILL, and force-stop on device. BLOCKED on emulator alone. |

## Schema fields that must change (F31, F33)

Serialized names are camelCase. Current `formatVersion` is 1 (`core/src/model/mod.rs:13`, `app/.../model/Project.kt:5`).

**F31, project level**
- Move into a new `sequences[]` entry: `fpsNum`, `fpsDen`, `width`, `height` (`mod.rs:23-26`), `tracks[]` (`core/src/model/track.rs:25`), `markers[]` (`mod.rs:30`).
- Keep shared: `id`, `name`, `media[]` (`core/src/model/media.rs:15`), `bins[]`, `nextId`.
- Add: `sequences[]`, `activeSequenceId`.
- New `Sequence` fields: `id`, `name`, `fpsNum`, `fpsDen`, `width`, `height`, `pixelAspectNum`, `pixelAspectDen`, `colorSpace`, `audio` config, `tracks`, `markers`, `captionTracks`, `viewState`, `revision`.
- `ClipKind` (`clip.rs:7-13`, `Project.kt:17`): add `sequence`. `Clip` (`clip.rs:17`): add `sequenceId`. `mediaId` stays unset for nested clips. Reuse `sourceInUs` and `durationUs`.
- `formatVersion` 1 to 2, with a step in `core/src/store/migrate.rs:7`. Kotlin constant follows (`Project.kt:5`).

**F33, media and clip**
- `Media` (`media.rs:15`): add `frameRateNum`, `frameRateDen`, `vfr`, `rotationDegrees`, `codedWidth`, `codedHeight`, `pixelAspectNum`, `pixelAspectDen`. Existing `width` and `height` stay post-rotation (`AvProbe.kt:42-47`).
- `Clip` (`clip.rs:25-26`, `Project.kt:104-105`): replace `smoothRetime: Boolean` with `retimeMode` {nearest, frameBlend, opticalFlow}. Add `conformMode` {resample, frameBlend, opticalFlow, interpretAtSequenceRate}. `speed` stays `f32` until a rational conversion lands.
- Integer rate types to convert to rational: `ExportPreset.fps: Int` (`app/.../export/ExportPreset.kt`), `RenderOptions.exportFrameRate: Int?` (`app/.../render/RenderOptions.kt:11`), `FrameTicks(frameRate: Int)` (`retime/FrameTicks.kt:5`).

**Both**
- Undo snapshots whole projects (`core/src/edit/history.rs:28`), so sequence-scoped undo needs keyed snapshots.
- Contracts: `docs/core-contract.md` and `docs/app-contract.md` mark `model/` read-only for module authors. PRD §1 requires a coordinated revision first.
