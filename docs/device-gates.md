# Device gates runbook

Written 2026-12-25. Covers the steps that need the MatePad Mini or another physical device, in the order you asked: Gate 0, 1, 1A, 3, 4, 5, 6, 7, 9, 10. Gates 2 and 8 are not here.

Source: Continuation PRD v0.5, Section 5 (gates) and Section 6 (test plan). IDs are PRD IDs.

Status: reviewed against HEAD `4f5fdd0` on `feature/professional-nle-v2`, with uncommitted changes from several workers in the tree. No step here has been run on hardware. Each gate's "Status" line is what the repo supports today. JVM test names were checked against the tree. Names not in the tree are marked as such.

Order: the PRD milestone table puts Gate 1A (milestone B0) before Gate 1 (milestone B). If both are ready, run 1A first.

Paths: Kotlin paths are relative to `app/src/main/java/app/framewell/` unless they start with `app/` or `core/`. Test classes are named, not located.

## 1. Status at a glance

| Gate | Can run now | Blocked by |
|---|---|---|
| 0 Release build, 30-min session | Yes, once a signing file exists | `keystore.properties` is not in the repo (gitignored) |
| 1 Golden frames, zero-copy, HiSilicon preview | Part A: HiSilicon check, chip readout | Vulkan renderer exists, host-compiled only. Zero-copy is an import check. Golden rows have not run on a device |
| 1A GLES golden parity | No | No pixel harness; tolerance not set |
| 3 Voiceover, mixer, ducking | Yes, except background playback | Android 17 audio rule cannot run on an Android 12 base device |
| 4 4K30 background export | Export yes; forced `onTimeout` no | No `onTimeout` trigger in the app |
| 5 Pressure, idle CPU and memory | Idle CPU and memory | No simulated-load hook |
| 6 OTG, kill, corruption | OTG pull, corruption (debug build) | Kill on release builds; power-loss method |
| 7 Huawei NPU spike | Requires MatePad Mini | Bridge and conversion pipeline exist. Device execution is unverified. |
| 9 Layouts | Yes | Phone-sized screen (second device or display override) |
| 10 Soak, second device, HarmonyOS install | Soak and install | Second device not named (PRD Section 10, item 6) |
| Colour and monitor gates G1–G6, E01–E12 | No device run yet | No route has a device record (`docs/colour-support.md` §2). Decisions 11 and 12 in Section 4 |

Decisions needed before the run: Section 4.

## 2. Shared preconditions and commands

Preconditions for every gate:

- Build from a clean checkout of the commit under test. Record `git rev-parse HEAD`. `git status --short` must be empty.
- JDK 17+, Android SDK platform 37.1, NDK 29.0.14206865, Rust with `aarch64-linux-android`, `sdk.dir` in `local.properties` (README, Build). Do not install these during a run without approval.
- Device: MatePad Mini, HarmonyOS 4.3.0.118, Android 12 base (PRD Section 6). USB debugging on.
- Uninstalling deletes app data. The manifest sets `allowBackup="false"`, so `adb backup` will not save projects. Export what you need first; get consent before uninstalling.
- A signed release APK needs `keystore.properties` (`storeFile`, `storePassword`, `keyAlias`, `keyPassword`). Without it the APK is unsigned (README). CT-0.5 requires a signed APK.

Build (repo root):

```
./gradlew :app:assembleRelease          # release APK, R8 on
./gradlew :app:assembleDebug            # debuggable APK; needed for run-as
./gradlew :app:testDebugUnitTest        # JVM tests (CI runs this)
(cd core && cargo test --locked)        # Rust tests (CI runs this)
```

APKs: `app/build/outputs/apk/release/` and `.../debug/`. List the folder for the file name.

Device (used in the gates):

```
adb devices -l
adb install -r <apk>                     # keeps data if the signature matches
adb shell am start -n app.framewell/.MainActivity
adb shell pidof app.framewell
adb shell dumpsys meminfo app.framewell
adb shell dumpsys thermalservice
adb shell dumpsys battery
adb shell dumpsys power | grep -i framewell       # export wake lock is tagged framewell:export
adb shell dumpsys activity services app.framewell # foreground service type
adb logcat -c                                     # before a run
adb logcat -d -v threadtime > run.log             # after a run
adb logcat -b crash -d > crash.log
adb exec-out screencap -p > shot.png              # no debug overlay
adb shell input keyevent 26                       # power key: screen off or on
adb shell getprop ro.product.model
adb shell getprop ro.board.platform
adb shell am force-stop app.framewell             # user stop, not a crash
adb shell am kill app.framewell                   # background processes only
adb shell run-as app.framewell <command>          # debug builds only
```

Verify on HarmonyOS before relying on output: `dumpsys cpuinfo`, `dumpsys activity exit-info`, `wm size`, the chip `getprop` keys.

Build tools (CI installs 36.0.0): `$ANDROID_HOME/build-tools/36.0.0/apksigner verify --print-certs <apk>`, `.../aapt2 dump badging <apk>`, `sha256sum <apk>`.

## 3. Gates

### Gate 0: release build and 30-minute session

**Status:** Runnable once a signing file exists. Covers CT-0.4, CT-0.5, CT-0.6.

**Preconditions:** Clean checkout. `keystore.properties` present. A fresh install (step 4) erases app data, so use a device with no projects you need.

**Steps**

1. Record `git rev-parse HEAD`. Confirm `git status --short` is empty.
2. `./gradlew :app:assembleRelease`. If the APK is unsigned, stop. Run `apksigner verify --print-certs` and `sha256sum`.
3. CT-0.6: `aapt2 dump badging <apk> | grep -i npu`. Expect the NPU feature listed as not required. Confirm the wording on the first run.
4. `adb install -r <apk>`. On a signature mismatch, uninstall (erases data; get consent) and install again.
5. CT-0.4: on a fresh install, first launch runs the benchmark with no prompt. The second launch skips it. Find where the result is shown (to verify).
6. Run a 30-minute mixed session. Suggested, not from the PRD: import clips, cut and fade, preview in both themes, one export, one rotation.
7. Collect `crash.log` and `dumpsys activity exit-info app.framewell` (to verify).

**Record:** commit SHA, APK SHA-256, signing certificate line, device model, HarmonyOS build, start and end times, benchmark behaviour on first and second launch, crash log, end-state screenshot.

**Pass (PRD):**

- CT-0.5: "Signed release APK installs and runs a 30-minute mixed session with no crash. Result logged."
- CT-0.6: "Manifest check passes. Install works on the MatePad Mini."
- CT-0.4: "Fresh install runs the benchmark once with no prompt. Result stored per device. Next launch skips it. An OS update triggers a rerun."

**Covered in repo:** no JVM test for the CT-0.4 rules is in the tree. An earlier draft named `BuildIdentityTest`, which is not. CI (`.github/workflows/ci.yml`) builds the release APK and runs lint and unit tests. That is a build check, not a device check.

**Not covered:** install on device, the 30-minute run, the NPU manifest line on hardware. The manifest declares `android.hardware.npu` with `required="false"`, and no test reads it.

### Gate 1: golden frames, zero-copy decode, HiSilicon preview

**Status:** Part A runs now. Part B is blocked. The Vulkan renderer exists in `core/src/render/vulkan/`, but its `zeroCopy` check only imports an `AHardwareBuffer`, and no decode writes to one. The golden rows exist (`core/src/render/golden/report.rs`) but have not run on a device (CT-1.1, CT-1.2, CT-1.3, CT-1.11).

**Part A: runnable now**

1. Record the chip with `getprop ro.board.platform` and `getprop ro.product.model`. This closes PRD Section 9's chipset item.
2. Record the default AVC decoder name. `media/SurfaceDecoderQuirk.kt` treats decoders whose names start with `OMX.hisi.` as frame-dropping. The repo does not log the name; the method is to verify.
3. CT-1.5 baseline: open a project with two or more picture tracks, each with a distinct full-frame colour or title. Screenshot preview and record which tracks show (the README says only the top layer shows on HiSilicon). Export the same project and sample the same timestamps. This confirms the defect before the fix.
4. CT-1.4: screenshot the graphics lines in Settings and record them.

**Part B: blocked until code exists**

- CT-1.1 and CT-1.3 golden frames: the Vulkan path and golden harness exist. They need a device run and a tolerance (Section 4, item 3).
- CT-1.2 zero-copy decode needs the prototype. The PRD says to use the GL-external path if the Vulkan route fails on HarmonyOS.
- CT-1.11 profiler trace and CT-1.6/CT-1.7 forced-load checks need a method (Section 4, items 2 and 7).

**Pass (PRD):**

- Gate 1: "Vulkan path and GLES fallback both pass golden tests on the MatePad Mini. Preview shows all tracks correctly. Preview resolution and frame-rate controls work."
- CT-1.5: "On the MatePad Mini, all visible tracks render in preview in stacking order, matching export at sampled timestamps (TL-1, PV-1)."
- CT-1.1: "Golden-frame tests match the reference output within a tolerance set at the gate, on the MatePad Mini."

**Covered in repo (JVM):** `PreviewScaleTest` (`ui/viewer/PreviewScaleTest.kt`): `manualFractionsHoldWhilePressureMovesAndAutoFollowsPressureBackToFull`, `autoNeverDropsBelowAQuarterOfTheHeightEvenAtZeroPressure`. `GraphicsCapabilitiesTest`: `encodedVersionsAreShownForSettingsWithTheSelectedPath`. `GraphicsProbeTest` exists (`device/benchmark/GraphicsProbeTest.kt`). Not in the tree, although earlier drafts named them: `FrameTimingTest` and a `GraphicsProbeTest` test named `missingReportsAreUnavailableWithReasonAndSelectTheFallbackPath`. `core/tests/render_lut.rs` and `core/tests/render_phase2_*.rs` are CPU reference tests, not GPU.

**Not covered:** the HiSilicon fix, any GPU output on a device, any golden frame run on a device. Tolerance not set (Section 4, item 3).

### Gate 1A: GLES golden parity for the effect refactor

**Status:** Blocked. No pixel harness exists and the tolerance is not set. Contract tests below run on the JVM now. Covers ARCH-4 (GLES side), ARCH-6, ARCH-11, ARCH-12.

**Preconditions:** Baseline APK from `6a7c865` (PR 1 head, PRD 1A) built in a separate clean clone. Candidate APK from the refactor commit. Same device, same project, GLES path. Tolerance written down before measuring.

**Steps (once the harness exists)**

1. Build both APKs; record SHA-256 of each.
2. Build one project that uses every built-in effect. Take the list from `EffectContractTest`.
3. Capture frames at fixed timestamps from each build. Compare pixel by pixel against the tolerance.
4. Open a project saved in the previous format with the candidate build. Output must match the baseline (ARCH-6).
5. On the MatePad, a multi-track project takes the ExoPlayer fallback because of the HiSilicon quirk (`PreviewController.selectEngine`). Check that affected effects show the unavailable indicator (ARCH-11).
6. ARCH-12 needs an injected faulty shader. The repo has no injection hook; decide the method first.

**Record:** table of effect, result, maximum pixel difference, tolerance; both APK hashes; indicator screenshots.

**Pass (PRD):**

- Gate 1A: "Every current effect renders the same as PR 1 on GLES (golden tests). A test effect is added with one module and one registration line. Migration tests pass for projects from the previous format. The fallback shows unavailable effects."
- ARCH-11: "Fallback test: the unavailable indicator appears when the fallback is active."

**Covered in repo:** Rust: `core/tests/render_decisions.rs` `every_builtin_effect_satisfies_the_contract`, `contract_reports_blank_duplicate_and_out_of_range_parameters`, `shipped_parameter_ids_still_resolve`; `core/tests/playback_decisions.rs` `an_active_fallback_reports_every_effect_the_clip_uses`; `core/tests/effect_faults.rs` `a_fault_is_reported_once_and_labels_its_clip_without_fallback`; `core/tests/transition_migration.rs` `legacy_fades_and_transition_in_read_as_unified_transitions`; `core/tests/enum_parity.rs` `blend_mode_and_transition_kind_variants_match_the_wire_fixture`; `core/tests/migration.rs` `legacy_projects_open_as_the_current_format_keeping_the_active_timeline_and_inactive_sequences`. JVM: `KeyframeKeyMigrationTest` `savedClipKeyframesLoadUnderTheShippedKeys`, `UnifiedTransitionsTest` `mappingMatchesRustTransitionMigrationExpectations`.

**Not covered:** any pixel output on GLES. These tests check contracts, mappings and file formats only.

### Gate 3: voiceover offset, mixer, ducking, background playback

**Status:** Partly runnable. Background playback cannot be checked on this device as written (step 7). Covers AU-5, AU-7, AU-13 to AU-16.

**Preconditions:** Benchmark has run (Gate 0, step 5). A source clip with one sharp click at a known time. A way to play a test tone at a known level (to verify).

**Steps**

1. Read the stored `recordingLatencyUs` (`device/benchmark/BenchmarkRules.kt`, `AudioLatencyProbe.kt`). Record it. Where it is shown: to verify.
2. AU-15: put the click on the timeline at a known time. Record voiceover with the playhead on the click (`device/VoiceoverRecorder.kt`). Measure the offset between recorded and original clicks in the waveform. Record milliseconds. The PRD target is "proposed: 10 ms".
3. AU-13 and AU-14: the new track has the narration role, and ducking works with no setup. List inputs, switch one, check the "Input: ..." label (`mix_input`). Record the inputs present.
4. AU-16: play a test tone at a known level and record the meter. Push input above 0 dBFS and check the clipping warning (`mix_voiceover_clipping`).
5. AU-5: narration over music with set threshold, amount, attack and release. Measure the music drop and recovery.
6. AU-7: play a 10-minute mix at the benchmarked track count. Watch for underrun (method to verify).
7. Background playback: Gate 3 requires the Android 17 audio rule, but the MatePad runs Android 12 base (PRD Section 6). The rule cannot be exercised on this device as written (Section 4, item 5). The manifest declares three services: `RendererProbeService` (no foreground type), `ProxyService` and `ExportService` (both `mediaProcessing`). None is an audio playback service.

**Record:** latency value, measured offset (ms), meter reading, warning state, ducking drop and recovery times, track count.

**Pass (PRD):**

- Gate 3: "Mixer, ducking, DSP and voiceover pass on the MatePad Mini. Background playback respects the Android 17 audio rule."
- AU-15: "Test tone recorded against a clap marker lines up within the target set at the gate (proposed: 10 ms)."
- AU-16: "Meter reads the test tone level. Clip warning fires above 0 dBFS."
- AU-5: "Synthetic narration over music: music drops by the set amount within the attack time, and recovers after release."
- AU-7: "10-minute mix at the benchmarked track count, with no underrun."

**Covered in repo (Rust, synthetic signals):** `audio_phase3_alignment.rs`: `compensated_recording_lines_the_tone_up_with_its_marker_within_10_ms`. `audio_phase3_meter.rs`: `samples_above_zero_dbfs_raise_the_clip_warning_but_full_scale_does_not`. `audio_ducking.rs`: `ducking_drops_music_by_the_set_amount_and_recovers_after_release`. `audio_reference.rs`: `equalizer_peaking_band_matches_reference_biquad_response`. `audio_dynamics.rs`: `limiter_holds_clipped_overdriven_input_under_the_ceiling`.

**Not covered:** a real microphone and latency, background playback, underrun, the Android 17 rule.

### Gate 4: 4K30 export, 10 minutes, background, forced `onTimeout`

**Status:** Partly runnable. Export pipeline, chunking, checkpoints and pressure gate exist. Missing: a way to force `onTimeout` (no hook in `app/src/main`), and a 4K reference. The golden export row covers 21 small scenes only (`docs/golden-captures.md`). Covers EX-1, EX-5 to EX-9.

**Preconditions:** Signed release APK (Gate 0). A sequence with a 2160 short edge or larger: delivery presets are listed only when the sequence short edge reaches the target, and a 4K preset never upscales (`docs/delivery.md`). A 10-minute project. Reference frames and the `onTimeout` method chosen (Section 4, items 1 and 4).

**Steps**

1. Build the 10-minute 4K sequence and choose the H.264 4K 30 fps preset (ID `<codec>-4k-30`, `docs/delivery.md`).
2. Start the export. Screenshot the notification: progress and ETA (EX-8).
3. Lock with `adb shell input keyevent 26`. Wait, for example, 5 minutes. Check `dumpsys activity services` (type `mediaProcessing`) and `dumpsys power` (wake lock tagged `framewell:export`, `export/WakeLockGuard.kt`). Record the wake-lock type (EX-7).
4. Force `onTimeout` with the Section 4 method. Expect a clean stop and a pause at a checkpoint: `ExportService.onTimeout` cancels the run and calls `stopSelf()`.
5. Start the export again. It must resume from the checkpoint, not from zero (EX-5, EX-6).
6. On completion, the output must pass the app's output checks (`OutputCheck`). Compare sampled frames with the reference.
7. Record total time and pause and resume times.

**Pass (PRD):**

- Gate 4: "a 4K30 export of a 10-minute project runs in the background on the MatePad Mini, or pauses and resumes across a simulated `onTimeout`, and the output matches the golden frames. Numbers for export time go in after the prototype gate."
- EX-6: "Export continues in the background. A forced `onTimeout` stops the service cleanly and the export resumes from checkpoint."
- EX-7: "Logged wake-lock type. Screen off test completes."

**Covered in repo (JVM):** `PressureGateTest` (`export/PressureGateTest.kt`): `criticalPressurePausesAtTheCheckpointAndResumesWhenItDrops`. Not in the tree, although earlier drafts named them: `ExportInterruptionTest`, `ChunkResumeTest`, `CheckpointStoreTest`, `OutputIntegrityTest`, `ExportNotificationTextTest`, `ExportPresetsTest`. Resume at a checkpoint and the output checks are therefore not covered by JVM tests here.

**Not covered:** a real 4K encode, a real forced timeout, wake-lock behaviour on HarmonyOS, golden frame comparison, export time.

### Gate 5: pressure responses, idle CPU and memory

**Status:** Idle CPU and memory run now. Pressure responses are blocked until a load method is chosen (Section 4, item 2). Covers CT-5.1 to CT-5.6.

**Steps**

1. CT-5.6: make one edit, then leave the app idle with no export. Sample `dumpsys cpuinfo | grep framewell` every 60 seconds for 10 minutes (verify on HarmonyOS).
2. CT-5.5: 60 seconds after the last edit, run `dumpsys meminfo app.framewell`. Record total PSS.
3. Record `dumpsys thermalservice` and `dumpsys battery` at each sample.
4. CT-5.4 and EX-9: under the chosen load, watch for preview resolution dropping in Auto mode (CT-1.6), export pausing at a checkpoint, and background work slowing. Record trigger and reversal times. ML pause: no ML code yet.
5. CT-5.3 and CT-5.1/5.2: check the warning appears before throttling, the estimate has a confidence label, and GPU and NPU readings or "unavailable" reasons show.

Gap: CT-5.5 asks for a cache budget scaled to the Android 17 app memory limit. `device/StorageHousekeeper.kt` uses a fixed 2 GiB default (`DEFAULT_CACHE_LIMIT_BYTES`). No scaling was found. Record this as a known limit.

**Pass (PRD):**

- Gate 5: "Pressure responses trigger and reverse in simulation. Idle CPU and memory numbers recorded on the MatePad."
- CT-5.4: "Each response triggers under simulated load and reverses after."
- CT-5.5: "Idle memory measured 60 seconds after last edit. No limit-based kill in the soak test."
- CT-5.1: "MatePad reports a value or an \"unavailable\" reason."

**Covered in repo:** `PressureSignalsTest`: `busyCounterIsReportedAsPercentOfElapsedTime`, `missingGpuCounterIsUnavailableInsteadOfThrowing`, `npuUseIsUnavailableRatherThanInvented`. Not in the tree, although an earlier draft named it: `TimeToFailureConfidenceTest` (`aSingleFreshEstimateIsOnlyLowConfidence`). Rust `core/tests/render.rs`: `critical_thermal_status_pauses_even_while_charging`, `critically_low_unplugged_battery_pauses`, `non_finite_sensor_readings_do_not_raise_pressure`. All pressure rules; no device numbers.

### Gate 6: OTG card reader, kill and corruption tests

**Status:** OTG pull runs with a real reader and card. Corruption and kill run on a debug build. Release kill method and power-loss method are open. Covers ST-4 to ST-10, PM-3, PM-4, CT-6.8.

**A. OTG card reader pull.** Needs an OTG adapter, reader, SD card with clips, and a PC with `sha256sum`.

1. On the PC, hash every card original. Save the list off the card.
2. Import clips. Hash again; originals must match (ST-4).
3. Play clips on the timeline, then pull the card mid-playback. Clip shows offline within 3 seconds (ST-5). Check `adb logcat -d | grep "ANR in"`.
4. With the card out, move, trim and cut, then save. Edits persist (ST-7).
5. Export with the card out. Expect a refusal listing missing files and no output file (ST-8).
6. Reinsert and relink. Matches relink; a same-name file with different content stays offline (ST-9).
7. On the PC, compare the card's file list and hashes with step 1 (ST-10).

**B. Kill (PM-4).** Debug build. Edit a project, note the last autosave, then `adb shell run-as app.framewell kill -9 <pid>` (verify on HarmonyOS). Relaunch; loss must be at most one autosave interval. Do not use `am force-stop`: it is a user stop, not a crash (Section 2). Release build: method in Section 4, item 9.

**C. Corruption (PM-3).** Debug build. Locate the project file with `run-as app.framewell ls files` (location to verify in `core/src/store`). Copy it out first, overwrite the copy in place with junk via `run-as` (exact command to verify), relaunch. The integrity check must restore the newest valid version.

**D. Power loss (CT-6.8).** No device method is defined in the repo or PRD. Choose one (Section 4, item 8).

**Record:** card and reader models, hash lists before and after, offline time per pull, ANR count, edit persistence, relink result, kill loss window, restore result.

**Pass (PRD):**

- Gate 6: "OTG, crash and corruption tests pass on the MatePad Mini with a real card reader."
- ST-5: "Card pulled mid-read: clip marked offline within 3 seconds. No ANR."
- ST-8: "Export refused with list. No output file written."
- ST-9: "Reconnect test relinks matches. Non-matches stay offline."
- ST-10: "Write-path audit. No writes to the source volume."
- PM-4: "Forced kill during edit. Loss is at most one autosave interval."
- PM-3: "Injected corruption is detected and restored."
- CT-6.8: "No file is left corrupt at any interruption point."

**Covered in repo:** `SourceReachabilityTest`: `readThatBlocksPastTheTimeoutMarksTheSourceOffline` (timeout is `TIMEOUT_MS = 3_000L` in `media/source/SourceReachability.kt`). Not in the tree, although earlier drafts named them: `OriginalsPreflightTest`, `RelinkIdentityTest`. Rust `core/tests/store_relink.rs`: `file_with_a_different_edge_hash_stays_offline`. Rust `core/tests/store.rs`: `corrupt_project_restores_newest_valid_backup`. Rust `core/tests/recovery.rs`: `restore_keeps_the_replaced_state_as_a_backup_and_skips_damaged_backups`. Rust `core/src/store/file.rs`: `interrupted_replace_never_exposes_a_partial_file`. Not in the tree, although an earlier draft named `ExitClassifierTest`. The exit records are read by `diagnostics/ExitReader.kt`, which has no user-stop classification.

**Gaps:**

- The atomic-write test covers three checkpoints (`TempCreated`, `TempWritten`, `Renamed`) with a simulated error. The directory sync after rename has no checkpoint. It is not a power cut.
- `core/tests/import_fuzz.rs` covers document inputs only. Container and codec fuzzing (GA-4) is absent. `.github/workflows/nightly-fuzz.yml` exists, but it has not run.

### Gate 7: Huawei NPU spike (CT-7.1)

**Status:** The bridge and conversion pipeline are in place. Gate 7 needs a MatePad Mini APK run for the matting model and Whisper encoder, with LiteRT as the reference. See `docs/huawei-npu-route.md` for SDK sources and the licence review.

**Steps**

1. Chip ID: the NPU reason shows `Build.SOC_MANUFACTURER` and `Build.SOC_MODEL` (`ml/VendorRuntime.kt`). Cross-check with `getprop ro.board.platform`, `ro.hardware` and `ro.product.model`. Whether these give a usable chip ID on HarmonyOS: to verify. Huawei's Kuwait page lists Kirin 9010B for the MatePad Mini (`docs/huawei-npu-route.md`).
2. Record the HarmonyOS build from Settings (PRD: 4.3.0.118).
3. Capture the bridge status and runtime version from the `HuaweiNpu` log on HarmonyOS 4.3.
4. Run both models end to end. Record actual accelerator placement, latency and output parity. For CT-7.4, capture the operator assignments for both converted models and their LiteRT fallbacks.
5. Run without the Huawei bridge and verify both features take the LiteRT fallback. Repeat with a recoverable Huawei inference failure on each feature.
6. Record the Gate 7 go or no-go, with the licence evidence and device results.

The release workflow currently packages the Huawei client. The review in `docs/huawei-npu-route.md` records the terms and the outstanding redistribution consent.

**Pass (PRD):**

- CT-7.1: "Spike report: chip ID, runtime version, model run, latency, fallback behaviour. Go or no-go recorded before CP-2 and CG-5 build starts."
- CT-7.2: "Written licence review exists before any Huawei library ships in the APK. App runs with the runtime absent and takes the fallback."
- CT-7.3: "Converted model reproduces reference outputs within a tolerance set at the gate, on the NPU."

**Covered in repo:** Rust tests exercise route order, runtime status and first-output agreement. Hardware inference and fallback need the device runs above.

### Gate 9: layouts

**Status:** Runs now as manual checks. The 600 dp breakpoint is in code (`COMPACT_WIDTH_DP` in `ui/editor/EditLayouts.kt`). The README says that below 600 dp the panel replaces the viewer. No test covers the screen layout. `scripts/check-touch-targets.sh` (run in CI) checks that each custom gesture region declares a touch size of at least 48 dp. It reads source, not the screen, so the on-device pass in step 6 is still needed.

**Preconditions:** MatePad in landscape and portrait. A phone-sized screen: a second device, or a display override (`adb shell wm size <W>x<H>`, restore with `adb shell wm size reset`; verify on HarmonyOS).

**Steps**

1. Landscape: screenshot. Timeline, preview and media pool visible together (UI-1).
2. Rotate by hand to portrait; screenshot. Every P0 function reachable (UI-2). The manifest lists orientation changes under `configChanges`, so the activity is not recreated. Confirm state is kept.
3. Phone portrait (UI-3). Below 600 dp the timeline stays and the panel replaces the viewer.
4. Rotate in each screen state (UI-4). Note any restart or lost state.
5. Tap each control on track headers (UI-8), toolbar (UI-9), offline clips and relink (UI-10), media pool views (UI-11), and "Disable all effects" (UI-13). Record any control that does nothing.
6. Touch targets: check they look finger-sized. The PRD gives 48 x 48 dp for GA-5, "confirm against Material guidance". The measurement method is to verify.

**Record:** screenshots per orientation and width (no debug overlay or focus outline), width in dp, a control table with results.

**Pass (PRD):**

- Gate 9: "Phone portrait and tablet landscape and portrait pass layout checks. No P0 function needs a control that is missing or inert."
- UI-4: "Rotation test on the MatePad. No fixed-orientation assumptions."
- UI-13: "Toggle shows raw video. Audio unaffected. Project unchanged."

**Covered in repo:** `GuideGeometryTest` (`ui/viewer/guides/`): `safeZoneStaysInsideTheLetterboxedPicture`, `captionSafeAreaIsCenteredInsideThePicture`. Nothing else tests layout.

### Gate 10: 2-hour soak, second device, HarmonyOS install

**Status:** Soak and install run once a release candidate APK exists. The second device is blocked: not named (PRD Section 10, item 6).

**Steps**

1. Build the release APK. `apksigner verify --print-certs`; record SHA-256 (RC-5).
2. RC-8: `adb install -r <apk>` on the MatePad and launch. During an export, check `dumpsys activity services` shows `mediaProcessing`. Whether HarmonyOS does this as Android does is to verify.
3. RC-1: two-hour mixed-edit session. Suggested, not from the PRD: import, edit, voiceover, preview, and a short export every 30 minutes. Sample `dumpsys meminfo` every 15 minutes. Collect `crash.log` at the end.
4. RC-2: across all RC runs, count sessions with no crash. Target 99.9% or higher. Sources: crash buffer, `dumpsys activity exit-info`, the diagnostics export (`diagnostics/DiagnosticsExport.kt`; trigger to verify).
5. RC-3: name the second device, then record Gates 1 to 9 on it.

**Pass (PRD):**

- RC-1: "Logged session. No crash."
- RC-2: "Crash-free sessions of 99.9% or higher in release builds on the reference device."
- RC-3: "Second device named in Section 10, item 6. Gate 1 to 9 results recorded on it."
- RC-8: "Install test on the MatePad Mini with the release APK."

**Covered in repo:** `core/tests/golden_project.rs` and `GoldenProjectTest` check the file format only. `diagnostics/ExitReader.kt` reads the platform exit records, with no classification test in the tree. No soak test exists.

### Colour and monitor gates (PRD Section 10 G1–G6, EXT E01–E12)

**Status:** Not runnable as device evidence yet. The routes exist in code, but none has a device record. Per-route status is in `docs/colour-support.md` §2. Host tests are not device evidence (PRD Section 9, step 2).

| Gate | Evidence the PRD requires | Repo status | If it fails |
|---|---|---|---|
| G1 Safe delivery | C01, C02, C05 negative tests and publication checks | Output check in `core/src/export/output_integrity.rs`. No device export checked against it | Hold unverified output |
| G2 SDR accuracy | Range, matrix, identity, grade, scopes, blend and migration tests on qualified SDR routes | Host tests only. No SDR route qualified on a device | Withhold the SDR accuracy claim for that route |
| G2b Mixed sequences | M01–M15 with SDR and HDR masters, exact file tags, unchanged-frame evidence | `core/tests/mixed_range_*.rs` (`delivery`, `identity`, `render`, `sequence`). Not run under the VPS memory limit | Do not qualify mixed editing for a failing route |
| G3 HDR signal | PQ and HLG each pass precision, grading, scopes, mixed content and final-file tests | Neither qualified | Hide or disable the affected HDR delivery option, with a reason |
| G4 Monitoring and E01–E12 | Correct route, simulation disclosure, display changes, no monitor leakage | Monitor state and host cases exist; external EGL timestamps and optional frame-rate hints are written. No E01–E12 run or Android compile result for those changes | Identify the simulation or the unverified viewing |
| G5 Operational reliability | Resume, relink, cache, memory and long-run evidence | Resume and relink host tests (`core/tests/store_relink.rs`). No long run | Reject stale segments and keep the project recoverable |
| G6 Reference display claim | Calibrated physical measurements for the exact device and mode | No meter run | Keep the device-dependent label |

Rules, from PRD Section 10 and Section 9:

- Gates are independent by output and backend. Passing PQ does not qualify HLG, and one encoder does not qualify another. G6 does not block a verified SDR export from an SDR-only device.
- Device set (PRD Section 9, step 6): one SDR-only device, one PQ-capable device and one HLG-capable device. One device can cover several capabilities if each is verified. Record the model, OS build, GPU, driver, codec, surface format, peak and headroom, active display, renderer, actual route, thermal state and app revision.
- Physical accuracy (G6) needs a calibrated meter and known playback conditions: display mode, adaptive brightness, ambient light, test window size, warm-up, black level, peak, white point and EOTF tracking. Without that, describe the result as signal verification only. Screenshots cannot certify a display.
- E01–E12 (PRD Section 13): fake display events for race tests, Android simulated secondary displays for layout and lifecycle, and real wired hardware for connection qualification. Test one SDR TV and one supported HDR chain before claiming either. Record the Android build, device model, adapter or dock, TV model, display mode, renderer and measured behaviour. The E01–E12 mapping to the repo is in `docs/colour-support.md` §11.
- EXT-08 budgets: at least 30 trials at 1080p on a declared reference device, reporting median, p95 and worst case. Simulated-display success cannot qualify USB-C to HDMI, HDR transport or reference monitoring.

#### Evidence packet (PRD Section 9)

No single per-run manifest exists yet. The fields below come from separate records. A run is not qualified until the missing fields are added or recorded by hand.

| Packet field | Produced today | Missing |
|---|---|---|
| Fixture ID and digest | Frozen fixtures in `docs/color-numerical-verification.md` | Digest of each fixture at run time |
| Code revision and policy revision | Commit from `git rev-parse HEAD`; sequence colour policy in `core/src/model/sequence_colour.rs` | Not written into any run record |
| Decoder, backend and surface formats | Route decision in `core/src/export/route/decision.rs`; frame and output records in `core/src/render/frame_evidence.rs` and `core/src/export/output_evidence.rs` | Decoder version and surface format per run |
| External display and monitor route | Android Display facts and monitor state; `core/src/monitor/` | Device/build, connection method, display mode, presentation size, surface format, output signal and independent HDMI-link evidence |
| Frame PTS and presentation timing | Monitor panel reports PTS and app-side local-to-external submission skew | Timestamped output capture and physical display latency; `eglPresentationTimeANDROID`/`Surface.setFrameRate` acceptance by the OS |
| Target, source facts and errors | Frame evidence (plan hash, source and proxy ids, signal, precision); fault ledger in `core/src/render/fault/` | Joined into one record |
| Expected and observed tables | Output tag rows in `OutputEvidence`, checked by `app/.../export/OutputCheck.kt` | Numeric tables per patch |
| Export probe reports | `scripts/check-export-decode.sh` (independent decoder), `OutputEvidence` | Decoder version recorded with the report |
| Numeric summary and measurement method | Golden comparator in `core/src/render/golden/` | No device measurement |
| Redaction | `core/src/diagnostics/redact/` and `app/.../diagnostics/Redactor.kt` | Not checked against a shared packet |

Use this record for each fixture, route and target. Keep raw tables, captures, probe output and exact reproduction commands beside it. Use `null` or `unavailable` when a device value was not measured; do not infer a result from tags or a host test.

```yaml
fixture:
  id: ""
  sha256: ""
revision:
  code: ""
  policy: ""
route:
  decoder: ""
  decoder_version: ""
  backend: ""
  surface_format: ""
target: ""
source_facts: {}
transform_order: []
errors: []
numeric_summary:
  expected: ""
  observed: ""
  method: ""
result: unavailable
artifacts:
  expected_observed_table: ""
  captures: []
  probe_reports: []
  reproduction_commands: []
redaction_checked: false
performance:
  resolution: ""
  frame_rate: ""
  paused_scope_p95_ms: null
  playback_scope_hz: null
  p95_frame_time_without_scopes_ms: null
  p95_frame_time_with_scopes_ms: null
  peak_resident_bytes: null
  concurrent_surfaces: null
  thermal_state: ""
external_monitor:
  display_name: ""
  connection_method: ""
  display_mode_millihz: null
  presentation_size: ""
  signal_or_simulation: ""
  app_pts_skew_ms: null
  dropped_frames: null
  physical_latency_ms: null
  hdmi_signal_capture: unavailable
```

For P1-C, record 1080p30 scope and playback results on the declared reference device, with the same scene and renderer for the with/without-scopes comparison. Record 4K separately. Include staging and concurrent-surface memory when measurable. No target in this template is a claimed result; the proxy performance fields remain unmeasured until a device run supplies them.

## 4. Decisions needed before the run

| # | Decision | Blocks | Source |
|---|---|---|---|
| 1 | How to force `onTimeout`. The app has no hook. | Gate 4, step 4 | EX-6 |
| 2 | How to create load and pressure. The app has no simulation hook. | Gates 1 (CT-1.6, CT-1.7), 5 | CT-5.3, CT-5.4 |
| 3 | Golden-frame and audio tolerances. The PRD says "set at the gate"; none is set. | Gates 1, 1A, 4, 7 | CT-1.1, ARCH-4, CT-7.3, AU-15 |
| 4 | Reference frames. The repo has 21 golden export scenes at 4 by 4, scaled to 256 by 256. It has no 4K or 10-minute reference. | Gates 1A, 4 | EX-2 |
| 5 | Android 17 audio rule, on a device that runs Android 12 base. | Gate 3, background | PRD Section 6 |
| 6 | Second device name. | Gate 10 | PRD Section 10, item 6 |
| 7 | Vulkan path and zero-copy prototype are not in the repo. | Gate 1, Part B | CT-1.1, CT-1.2 |
| 8 | Power-loss method. | Gate 6, D | CT-6.8 |
| 9 | Kill method for release builds (`run-as` needs a debug build). | Gate 6, B | PM-4 |
| 10 | Cache budget scaling. The repo uses a fixed 2 GiB default. | Gate 5 | CT-5.5 |
| 11 | Reference display measurement for G6: the meter, the exact device and mode. | Colour gate G6 | PRD Section 10 |
| 12 | Which HDR TV chain and which SDR TV to qualify for E01–E12. | Colour gate G4 | PRD Section 13 |

The PRD test plan names the power-loss test CT-6.1; the Phase 6 table and PRD 1A name it CT-6.8. This runbook uses CT-6.8.

## 5. Results log

Keep logs outside the repo so the working tree stays clean. One row per item:

| Gate and item | Date, tester | Commit | APK SHA-256 | Device, HarmonyOS build | Result | Values | Evidence path |
|---|---|---|---|---|---|---|---|
| | | | | | pass / fail / blocked | | |

## 6. Support table by route and output

This table summarises the rows in `docs/colour-support.md` §2, which name the files behind each cell. The states are `planned` (no code path), `implemented` (code on disk, checked by reading), `host-tested` (a test ran on a host and passed), `device-tested` (a named device run is recorded), `instrument-measured` (a meter or independent analyser measurement is recorded) and `not verified` (no run or measurement evidence for that cell).

No cell is `host-tested`. The tests cited in `docs/colour-support.md` §2 were not run in the pass that wrote this table, and the CI run recorded at the top of that file is for commit `af4a66a`, not this working tree. No route has a device record or a meter record, so the device and instrument columns read `not verified` throughout.

| Route | Output | Preview | Program scopes | Export | Precision | Device-tested | Instrument-measured | Limitations |
|---|---|---|---|---|---|---|---|---|
| Software | SDR | implemented | implemented | implemented | implemented | not verified | not verified | Host golden set only; no device capture (`docs/golden-captures.md`). |
| Software | PQ | implemented | implemented | implemented | implemented | not verified | not verified | Preview is an SDR simulation of the master, not a PQ picture. HDR scopes are 10-bit analysis of the signal, not checked against a meter. Export is HEVC or AV1 Main10 P010 only. |
| Software | HLG | implemented | implemented | implemented | implemented | not verified | not verified | Preview is an SDR simulation of the master. HLG scope luminance assumes a 1,000 nit peak and system gamma 1.2 (`docs/known-limits.md` §3). Export is HEVC or AV1 Main10 P010 only. |
| Native GLES | SDR | implemented | implemented | implemented | implemented | not verified | not verified | Shader compilation on a device is not verified. Scopes are CPU replay with no GPU readback. |
| Native GLES | PQ | implemented | implemented | planned | implemented | not verified | not verified | The 10-bit HDR window opens only when requested, and it has not run on a device. No GLES HDR export: HDR delivery is composed by Software. |
| Native GLES | HLG | implemented | implemented | planned | implemented | not verified | not verified | As PQ, with the HLG colourspace. |
| Vulkan | SDR | implemented | implemented | implemented | implemented | not verified | not verified | Export uses the copy route. The experimental encoder-surface route is ineligible. Zero-copy import is not verified on a device. |
| Vulkan | PQ | implemented | implemented | planned | implemented | not verified | not verified | The HDR window opens only when the instance exposes `VK_EXT_swapchain_colorspace` and the device offers a 10-bit BT.2020 swapchain; otherwise the SDR simulation shows. No Vulkan HDR export: PQ and HLG use the Software P010 route. LUT atlases are capped at 4096 texels. |
| Vulkan | HLG | implemented | implemented | planned | implemented | not verified | not verified | As PQ, with the HLG colourspace. |
| Media3 | SDR | implemented | implemented | implemented | not verified | not verified | not verified | Preview is approximate and draws the top layer only. Scopes are native replay, not the Media3 picture. Export is the fallback for an unmanaged 8-bit SDR target when the GLES encoder plan fails. Graded clips are held (`core/tests/export_gates.rs`). Not qualified. |
| Media3 | PQ | implemented | implemented | not verified | not verified | not verified | not verified | Preview is approximate, and its HDR GLSL uses BT.2020 luma. The core route does not select Media3 for a PQ target: HDR targets use Software or hold. Held PQ or HLG frames hold export only on the Media3 fallback; §7 item 1 is the open audit. |
| Media3 | HLG | implemented | implemented | not verified | not verified | not verified | not verified | As Media3 PQ, with the HLG colourspace. |

## 7. Device-only items still open

These items need device or meter evidence. No host test closes them.

1. Held-frame precision audit on the native Software route, on device or by measurement (PRD P0-G.4). The route refuses PQ and HLG held pictures on final export (`core/src/render/software/cover.rs`), but that refusal measures no precision. Re-decoded held frames have no precision or colour measurement (`docs/known-limits.md`, section 6).
2. USB-C to HDMI and direct USB-C display output (PRD §13, EXT-02 and EXT-08; the EXT-08 budgets are in §3 above).
3. E11 device checks: slow HDMI sink, audio route switch, thermal load and EGL fences. The host tests cover only the queue (`core/src/monitor/queue.rs`) and the mailbox (`core/src/monitor/mailbox.rs`). See also `docs/colour-support.md` §11.
4. Lossy budget measurements per codec, profile, bitrate and device. `BUDGETS` in `core/src/export/lossy.rs` is empty, so every lossy delivery is `unqualified`.
5. PQ and HLG independent decoder checks at coded precision on device output (PRD §9, step 5). The host suite in item 9 uses synthetic black fixtures and does not cover device output.
6. Calibrated meter checks for G6 on the exact device and mode (§3 colour gates above; PRD §9, step 7).
7. EXT-04: Vulkan shared texture and fence handoff to the external monitor (PRD EXT-04, single playback clock and two outputs). The fenced shared texture exists for the GL path (`core/src/render/gles/android/shared.rs`). The Vulkan path is not verified.
8. HDR packed-word readback question in the external monitor. Host reading found no CPU readback in `core/src/render/gles/android/monitor.rs` (`Capture::present`) or `shared.rs`. A device trace must confirm that no packed-word readback runs on the HDR window or the external HDR path, and that the packed words reach the panel unchanged.
9. Export-decode suite run on fixtures: `scripts/export-decode-suite.sh OUTPUT_DIR`, as the CI job `export-decode` runs it (`.github/workflows/ci.yml`). That job has not run yet. Record the manifests from the run.
