# Colour support by route

> CI on commit `af4a66a` passed Rust formatting, clippy and tests, and the Android debug and release builds, lint and unit tests. Nothing has been run on a device, so every device statement still holds.

Scope: what each route in the working tree does for colour, how far it is evidenced, and what is still open. Source: PRD §1–4 and §8–11 (sequence, acceptance matrix, qualification, handoff) and the "Required documentation updates" list. Paths are relative to the repository root.

## 1. Status

- Snapshot: branch `feature/professional-nle-v2`, HEAD `4f5fdd0` at session start. The working tree holds uncommitted edits from several workers (export, colour, monitor, proxy). Every claim here was checked by reading the files on disk at the time of writing, not against plans.
- CI compiles, lints and runs the Rust tests. This pass did not run cargo or Gradle on this VPS, and nothing has been run on a device.
- Host tests exist on disk for most rows below and run in CI. Tests added in this pass have not run yet; their first run is the next CI run.
- No colour route is device-tested or instrument-measured.

### Evidence levels

Use these words exactly. A row may only move up a level when the evidence named in the level exists.

| Level | Meaning | Required evidence |
|---|---|---|
| Planned | Stated in the PRD or docs; no code on disk | None |
| Implemented | Code on disk, checked by reading | File paths |
| Host-tested | A test on disk was executed on a host and passed | Command, commit, result |
| Device-tested | Run on a named device with build, renderer and route recorded | Device log, route report |
| Instrument-measured | Measured with a calibrated meter or independent analyser | Instrument, method, values |

Current state: every colour route is Implemented or Planned. None is Host-tested in this pass, Device-tested or Instrument-measured.

## 2. Support by route

Preview and Program scopes come from the native engine unless a row says otherwise. "Export" means the engine's native export path. "Media3" rows use the platform pipeline.

| Route | Preview | Program scopes | Export and delivery | Precision | Device | Level and tests on disk | Limitations |
|---|---|---|---|---|---|---|---|
| Software, SDR sequence | Rec.709 SDR, 8-bit output (`core/src/render/software/`) | SDR replay, 8-bit (`core/src/render/scopes/route.rs`, `Program(Sdr)`) | Native SDR, Rec.709 limited, 8-bit AVC, HEVC or AV1 (`core/src/export/route.rs`) | Colour maths in f64; output 8-bit | None | Implemented. `core/tests/golden_frames.rs`, `core/tests/software_*.rs`, `core/tests/color_rec709.rs`. Not run here. | Golden tolerance is 8 codes (`docs/golden-captures.md`). |
| Software, PQ or HLG master or any HDR clip | SDR simulation of the master through the V2 viewing transform (`core/src/color/master/encode.rs`) | HDR Program: 10-bit analysis of the PQ or HLG signal (`Route::Analyze`, `Depth::Ten`), not checked against a meter. Mixed Program: unavailable (`mixedProgram`) | HDR: Main10 P010 with BT.2020 non-constant-luminance matrix, PQ or HLG, HEVC or AV1 only. SDR target: V2 delivery transform to Rec.709 | Linear BT.2020 composite, 1.0 = 1,000 cd/m² (working scale); output 10-bit for HDR | None | Implemented. `core/src/color/master/tests.rs`, `core/tests/mixed_range_*.rs`, `core/tests/export_route.rs`, `core/tests/compositor_mastered.rs`, `core/tests/compositor_dissolve.rs`. Not run here. | No AVC 10-bit delivery (`DeliveryTarget::build` rejects it). Metadata is written only when verified (`MetadataPolicy::OmitUnverified`); an output that carries HDR metadata gets an `hdrMetadata` finding. |
| GLES native | Rec.709 SDR; HDR masters shown as SDR simulation | Same CPU replay as Software. No GPU readback is used for scopes. | SDR only. HDR delivery goes to Software (`SOFTWARE_HDR_DELIVERY`). | Managed source uploads as RGBA32F; final SDR surface 8-bit | None | Implemented. GLES paths have no pixel test on a device. | Shader compilation on the device is unverified. The GLES probe has not run on a device. |
| Vulkan native | As GLES. Auto tries Vulkan first, then GLES, then Software (`core/src/render/renderer.rs`) | As GLES | SDR only. HDR goes to Software. | Float32 storage buffers; final 8-bit | None | Implemented. `core/src/render/renderer.rs` unit test; `core/tests/renderer_setting.rs`. Not run here. | Zero-copy imports the hardware buffer, but the compositor still uploads CPU pixels. Auto with a passing Vulkan probe and uniform HDR is the known risk (C08). |
| Media3 viewer and fallback | Approximate when a managed sequence uses Media3 (`Transform::Approximate`). The fallback engine draws top-layer picture only, no grade, effects or transitions. | Native replay, not the Media3 picture | Graded clips are held because their stages are not observed (`core/tests/export_gates.rs`). Managed delivery needs a native renderer. | Platform-managed; 8-bit, or HDR keep mode for HDR targets (`app/.../export/EncodingSettings.kt`) | None | Implemented. `core/tests/export_gates.rs`. | Not qualified. Mixed `ColorInfo` is unsupported by the Media3 compositor. PQ and HLG masters with a graphics white other than 203 cd/m² preview on Software instead (`core/src/render/renderer.rs`). |
| Source tap, HDR picture | Not a preview | Analysed at 10-bit from the native decoder (`Source` → `Ten`) | Not a delivery | 10-bit decode; P010 confirmed by the decoder | None | Implemented. `core/src/render/scopes/tests.rs`, `core/tests/render_phase2_scope.rs`. | Scope accuracy against a meter is not measured. |
| Clip tap | SDR clip: replay. HDR clip: 10-bit analysis of its signal (`Route::Analyze`). | Not a Program tap | Not a delivery | 8-bit replay; 10-bit for HDR | None | Implemented. `core/src/render/scopes/tests_replay.rs`. | HDR clip analysis is not checked against a meter. |
| Simulation tap | Not a preview | 8-bit SDR replay of the simulation output for SDR and HDR masters. Mixed masters are unavailable (`mixedProgram`); unresolved masters (`unresolvedMaster`) | Not a delivery | 8-bit | None | Implemented. `core/src/render/scopes/tests.rs`. | The simulation is 8-bit display quantised, so its scope is not a master measurement. |
| Proxies, native and Media3 fallback | SDR 8-bit BT.709 limited H.264. A verified proxy is used offline (`app/.../editor/SourceOverlay.kt` calls `ProxyVerifier.verdict`). | Not a Program tap | Not a master. Proxies never satisfy the original-media gate (`core/tests/export_originals.rs`). | 8-bit | None | Implemented. `core/tests/media_decisions.rs`, `core/src/media/proxy/plan.rs` unit test. | Native output not inspected on a device. HDR-coded legacy proxies are regenerated. Segment joins are not device-tested. |
| External Program monitor | 8-bit RGB on the external surface. On OpenGL ES, Software and Vulkan, a PQ or HLG master is sent as 10-bit RGB only after EGL and the surface confirm the BT.2020 colourspace, dataspace and depth. Otherwise the output is a labelled SDR simulation. | Monitor does not change scopes on the software path (host test, E12). Device E12 is open. | None | 8-bit SDR; 10-bit PQ or HLG on a confirmed OpenGL ES, Software or Vulkan surface | None | Implemented. Host tests: `core/src/monitor/state_tests.rs`, `measurements.rs`, `colour.rs`, `core/src/monitor/program.rs`, `core/src/render/software/program_words.rs`. Android and Vulkan shader code is compiled only in CI. | HDR output is written for all three routes and has not run on a device. The Vulkan HDR shader has not been compiled here (no glslc). The physical HDMI link, TV processing latency and TV HDR decoding are not measured. Media3 has no second output. |
| Golden export row (diagnostic) | Not a preview | Not applicable | Software scenes encoded as AVC, 8 Mbit/s, BT.709 limited, 256×256 block upscale | 8-bit | None | Implemented. `core/tests/golden_frames.rs`. | 18 opaque scenes are checked. 3 transparent scenes are missing. Not run on a device. |
| Stills (JPEG, PNG, HEIF) | Colour evidence read from the first 256 KiB. sRGB or Display P3 from the signal or ICC profile; otherwise sRGB base layer | Not applicable | HDR delivery holds on a gain map, dynamic metadata, an HDR or unsupported HEIF colour signal, or an unsupported profile (`export/route.rs`, `still_problem`) | sRGB or Display P3 base | None | Implemented. `core/src/color/still/tests.rs` (HEIF fixtures are synthetic bytes), `core/tests/export_mixed_range.rs`. Not run here. | HEIF reads the primary item's `colr` box (nclx or ICC) and the presence of a gain-map auxiliary item (auxiliary type containing `gainmap`; other gain-map encodings are not classified). HEIF Dolby Vision (`dvcC`, `dvvC`) on the primary item is detected and holds HDR delivery. HDR10+ in HEIF is detected from the ST 2094-40 SEI in the primary item's first 4 MiB of bitstream when the still is read from a file path (`core/src/color/still/heif_item.rs`, `hevc_sei.rs`), which holds HDR delivery as dynamic metadata. A SEI beyond that window, or a suffix SEI after the first slice, is not seen, so no SEI proves nothing. The content-URI path reads only the 256 KiB head, so a SEI past that is not seen there. Tested on synthetic bytes only, including a file-based test with the SEI past the old 64 KiB window. Two `colr` boxes that disagree, including an nclx with an ICC profile, are unsupported. A damaged or oversized PNG `iCCP` profile is reported unsupported. |

## 3. Project defaults

A new project has no legacy colour state. Each sequence starts with the policy in `core/src/model/sequence_colour.rs`:

- `version` 1, `intent` Automatic, `legacy` false, `legacyGradeDomain` false, no master.
- Automatic resolves once. The first original video whose effective interpretation is recognised (see §5) sets `automaticMaster` and `originMediaId`. Later clips do not change it (`core/src/interpretation/sequence.rs`, `consider_original`). Test: `first_interpreted_original_locks_automatic_master_in_the_same_edit`.
- An original that is offline or unresolved sets `pendingMediaId`. The sequence stays provisional until the user confirms that clip or chooses a master (`core/src/edit/colour.rs`, `confirm_automatic` and `set_master`).
- An explicit intent (Rec.709, PQ or HLG) takes precedence over Automatic (`SequenceColourPolicy::master`).
- Titles, captions and generators do not resolve the master. Test: `m05_titles_do_not_lock_automatic_and_unknown_first_video_prompts_once`.
- A sequence with no resolved master cannot start a video export: "Choose a sequence colour target before exporting this sequence." Audio-only export skips this gate (`core/tests/export_route.rs`).

Working values reported for each sequence (`core/src/interpretation/sequence.rs`, `sequence_color`):

| Field | Value |
|---|---|
| Working gamut and domain | BT.2020 D65, display-linear |
| Minimum working depth | 16-bit float |
| Reference white | 203 cd/m² for PQ and HLG masters, 100 cd/m² for SDR |
| Graphics white in HDR | 100, 203, 300 or 400 cd/m² per sequence, shown for PQ and HLG masters only. Default 203 cd/m². |
| Peak | 1,000 cd/m² for PQ and HLG; 100 cd/m² for SDR |
| Minimum output depth | 10-bit for PQ and HLG; 8-bit for SDR |
| SDR reference gamma | 2.4; reference black 0 cd/m² |
| HLG | System gamma 1.2, reference display peak 1,000 cd/m², surround 5 cd/m² |
| Tone and gamut mapping | `framewellExponentialShoulder` revision 2 (the id predates the curve, which is now a reciprocal square-root shoulder); `framewellLuminancePivot` revision 1 |
| `workingScaleNits` | Reports the working scale: 1,000 cd/m² for every master (1.0 = 1,000 cd/m²). The reference white is in `referenceWhiteNits`: 100 cd/m² for SDR and 203 cd/m² for PQ or HLG. |

PRD §3.1 asks for a BT.1886 SDR reference and an optional sRGB simulation. The sequence record has a 2.4 gamma field and no sRGB option. No BT.1886 transfer was found on disk.

## 4. Legacy migration

- `FORMAT_VERSION` is 6 (`core/src/model/mod.rs`).
- A project saved at format 5 or earlier, with no sequence colour policy, opens with `{version 1, legacy true, legacyGradeDomain true}` (`core/src/store/migrate.rs`, `legacy_colour`). Test: `v5_projects_open_as_legacy_policy_and_an_explicit_master_upgrades_them`. In a format 4 project, every clip opens on Automatic with no colour tags (`core/tests/migration_v4.rs`).
- Legacy sequences keep their saved content. Test: `legacy_migration_leaves_sdr_pq_hlg_mixed_and_untagged_sequences_unchanged`.
- For a legacy sequence the master is inferred when read (`core/src/render/hdr_display.rs`, `inferred_master`): all SDR gives SDR; a uniform PQ or HLG gives that master; mixed or unresolved transfers give Unresolved.
- Export of a legacy sequence matches the source for HDR presets (`match_source`). Mixed or HDR composition uses Software (`SOFTWARE_LEGACY_COMPOSITION`).
- To upgrade, choose an explicit master. This clears `legacy`. Automatic is refused for a legacy sequence: "choose an explicit master to upgrade legacy colour" (`core/src/edit/colour.rs`, `set_master`). Sequence Settings shows the saved picture against the upgraded one at the playhead, side by side or wipe, before Apply. The upgrade is a timeline command, so Undo restores the legacy policy (`core/src/edit/command.rs`, `undo_scope`).
- Proxies from before the manifest are judged by their tags (`core/src/media/proxy/verdict.rs`). An SDR-tagged proxy of an SDR source is migrated without regeneration. An HDR-coded, untagged, unknown-tag or video-less proxy is not used. When the original is online it is regenerated. Tests: `core/tests/media_decisions.rs`.
- Rollback to a build older than format 6 is not tested. Keep a copy of the project before opening it in a build that writes format 6.

## 5. Manual source interpretation

Each media item carries detected evidence (container, codec, platform) and optional overrides. Evidence is never overwritten by an override (`core/src/interpretation/input.rs`, `effective_input`).

Precedence for each of primaries, transfer, matrix and range:

1. Clip override.
2. Asset override.
3. Detected value.
4. Accepted assumption. This applies only when the detected value is missing or unspecified.
5. Unresolved.

The confidence label is `clipOverride`, `assetOverride`, `detected`, `acceptedAssumption` or `unresolved`. The overall label is the weakest of the four fields.

- An interpretation is recognised for Automatic only when it matches one of these: BT.709 (primaries 1, transfer 1, matrix 0 or 1); PQ (9, 16, matrix 0 or 9); HLG (9, 18, matrix 0 or 9). Matrix 0 is recognised only at full range (`recognized_master`, `core/src/interpretation/input.rs`).
- Apple Log 2 is never detected automatically (test `auto_never_guesses_apple_log_two`, `core/tests/source_profile.rs`). A camera profile is a separate setting.
- An override changes how pixels are read. Editing output tags alone is never a colour conversion. This is the rule for the output side: the requested output signal is built from the target, and nothing else changes the pixels.
- Overrides survive undo and redo (test `clip_override_outranks_asset_override_and_both_survive_undo_and_redo`).
- The input controls are in `app/src/main/java/app/framewell/ui/inspector/SourceInputSection.kt`. No device run has checked them.

## 6. Graphics white

- The default diffuse and graphics white is 203 cd/m² for PQ and HLG masters (`core/src/color/transfer_constants.rs`, `DIFFUSE_WHITE_NITS`).
- SDR-encoded graphics (titles, captions, generators, SDR stills) and SDR video clips enter through the SDR transform. Their SDR white maps to the selected graphics white in a PQ or HLG composite, applied once per layer on the software, GLES and Vulkan routes. Tests: `core/tests/compositor_mixed_inputs.rs` (`a_title_tagged_pq_is_still_sdr_graphics_white_at_203_nits`, `selected_graphics_white_scales_linear_rgb_once_in_pq_and_hlg`, `a_pq_look_on_sdr_video_sees_the_selected_graphics_white_and_scales_it_once`), `core/tests/compositor_mastered.rs`.
- HDR clips (PQ or HLG) are not rescaled by graphics white (`hdr_video_keeps_its_nits_whatever_the_selected_graphics_white`).
- Managed PQ or HLG previews use Software when native GPU composition is unavailable, including sequences at the default white. Legacy projects can still use Media3 before upgrading their colour policy. The Media3 clip shader lacks the SDR-white mapping used by the managed renderers.
- The control appears only for PQ and HLG masters. An SDR master ignores the stored value. An explicit PQ or HLG delivery of an SDR master keeps its fixed 203 cd/m² SDR-white mapping (`sdrMasterToDiffuseWhite203`).
- PQ and HLG to SDR delivery tone-maps the composited frame using a 203 cd/m² reference white. The graphics setting changes layer luminance before that output transform.
- Graphics do not change the HDR target or block the export (`core/tests/export_route.rs`, `graphics_do_not_change_hdr_target_or_block_the_export`).
- Set **Graphics white in HDR** in Sequence Settings. Undo restores the previous value. Existing sequences without a saved value use 203 cd/m². Changes take effect on subsequent renders and exports. Queued exports use the setting saved in their snapshot.

## 7. SDR simulation

An SDR simulation is a Rec.709 picture computed from an HDR master for viewing on an SDR surface. It is not an HDR picture.

- Calculation: PQ or HLG code to display nits, then `hdr_to_sdr_v2` (`core/src/color/master/tone.rs`) with knee 0.9 and asymptote 100 cd/m², then the Rec.709 OETF. Diffuse white 203 cd/m² maps to about 96.3 cd/m² (`core/src/color/master/encode.rs`, `preview_composite`; `core/src/color/hdr.rs`, `to_rec709_v2`).
- Labels: the viewer reports `hdrPreview` only when its GLES preview surface is HDR and has presented a frame (`surfaceHdr`, reported by `openGlHdrDrawn`). Otherwise it reports `sdrSimulation` with reasons `sdrOutput`, `softwareRenderer`, `displayUnreported`, `displayNotHdr` or `windowNotHdr` (`core/src/render/hdr_display.rs`). The external monitor reports `PqInSdr`, `HlgInSdr` or `MixedInSdr` (`core/src/monitor/colour.rs`). Media3 reports `approximate`.
- Limits: a simulation is never an HDR monitor, never a master, and never the input for an HDR master. No scope measures it. Its 8-bit display quantisation can change on-screen samples.
- A managed PQ or HLG viewer shows the simulation until its GLES preview surface is HDR. On the GLES route, `managed_view` and `hdr_master` request the HDR window once the display reports the master's HDR type. The window is requested while the surface is still undrawn, so that the surface can open. `hdrPreview` appears only after the surface presents a frame (`surfaceHdr`). Software keeps the simulation. Vulkan opens an HDR window only when its probe reports `hdrWindow` and the swapchain confirms the dataspace, otherwise it keeps the simulation. A legacy sequence never requests an HDR window (`decide`).

## 8. Recovery from failed validation

Validation reads the written file and compares it with the expected target (`core/src/export/output_integrity.rs`, `core/src/export/signal.rs`, `core/src/export/colour.rs`).

What is checked: container, sample count, raster, display rotation, frame timing, duration, audio, codec, bit depth, profile, subsampling, primaries, transfer, matrix, range, metadata presence, decoded timestamps and count, decoder format, and the render fault ledger.

Each field reports one reason: `missing`, `unspecified`, `unsupported`, `contradictory`, `mismatch` or `failed`. A missing or unspecified colour field holds the output even when the other fields match. Contradictory container, bitstream and platform values hold the output.

When validation fails, the output is marked `hold`, the first issue is reported with expected and observed values and its source, and the recovery text is "Retry after resolving the reported mismatch. The destination has not been changed."

To recover:

1. Read the reason on the held job.
2. Fix the cause. Set an explicit sequence target. Resolve the source interpretation for the named clip. Restore a missing or changed LUT record. Relink an offline original. Replace a still that carries a gain map or dynamic metadata. Choose an encoder that accepts the target profile.
3. Retry the export. Checkpoints are keyed to the target, route and encoder. Only chunks that still match are reused (`core/tests/export_playback.rs`, `checkpoint_accepts_only_unchanged_chunks_of_the_same_export`).

Publication is the last step. A recorded refusal blocks it even after checkpoint storage (`core/tests/export_gates.rs`, `a_recorded_refusal_survives_checkpoint_storage_and_blocks_publication`). The Kotlin copy to a chosen folder can leave a partial file after a kill. This is in `docs/known-limits.md` §6.

## 9. Routes disabled for safety

Each route below holds or refuses by design. The evidence column lists what must exist before the route is turned back on. Preserve old projects and valid media on rollback. Invalidate only derived data whose identity changed.

| Route | Behaviour now | Evidence needed to restore |
|---|---|---|
| Mixed Program scopes | Unavailable (`mixedProgram`) | A 10-bit Program tap for mixed sequences on the same render plan as export, checked against an independent render on matching frames, and a meter reading |
| 10-bit AVC delivery | Not resolvable | A verified 10-bit AVC encoder, plus bitstream and container checks on the device |
| HDR delivery on GPU renderers | Routed to Software | A GPU output path at 10-bit, parity against Software, and a device run |
| PQ or HLG external output | Written for OpenGL ES, Software and Vulkan, not device-run. Each route is 10-bit only on a confirmed surface, otherwise a labelled simulation | E01–E12 on a named HDR chain for each route, and an independent capture of the HDMI signal (EXT-06) |
| Media3 managed delivery | Held | Observed stage ledger on Media3, and output identical to the native route |
| HDR held frame that cannot meet its precision | Export holds with a message | A held-frame file that passes the PQ or HLG colour-space check on the device (`app/.../render/timeline/HeldFrameFiles.kt`) |
| Missing or changed LUT record | Job holds | Re-import the LUT; the record digest must match `lut.json` |
| HDR still with a gain map, dynamic metadata or unsupported profile | Job holds | An HDR still path that carries or applies the gain map, checked on host and device |
| Sequence without a resolved master | Video export does not start | An explicit master, or a confirmed Automatic clip |

## 10. Colour conventions

These are the conventions the code uses. Where the PRD says something different, the difference is noted.

- **Matrices.** Row-major. `apply(matrix, rgb)` computes `M · rgb` with `M[row][col]` (`core/src/color/gamut.rs`). Test: `bt2020_to_bt709_matrix_matches_an_independent_derivation`.
- **White points.** Rec.709, Rec.2020 and Display P3 use D65 (x 0.3127, y 0.3290). ACES AP0 uses D60. Chromatic adaptation is Bradford (`core/src/color/gamut.rs`).
- **Working gamut.** Linear BT.2020, D65, for mastered composition. Sequence record: `bt2020D65`, `displayLinear`.
- **Composite scale.** A composite value of 1.0 is 1,000 cd/m² for every master, from the single constant `WORKING_WHITE_NITS` (`core/src/color/transfer_constants.rs`). Diffuse white is 0.1 in an SDR master and 0.203 in a PQ or HLG master (`Master::diffuse_white_composite`, `core/src/color/master/space.rs`). Encoders and `to_composite` convert with that constant (`core/src/color/master/{contributor,encode}.rs`). Creative grades, LUT input and exposure stay in the creative domain, where 1.0 is the look white, so their look does not change. Blend modes that assume white (Add, Multiply, Screen, Overlay) take the master's diffuse white as their reference (`core/src/compositor/blend.rs`, `blendWhite` in `core/src/render/gles/shaders/blend.glsl`). CPU, GLES, Vulkan and Media3 read the same constants through `core/src/render/gles/shaders/constants.rs` and `core/src/render/working_space.rs`.
- **PQ.** ST 2084 absolute. `pq_oetf` divides nits by 10,000 (`core/src/color/hdr.rs`). The PQ signal 1.0 is 10,000 cd/m², not 1,000. The default target peak is 1,000 cd/m². Values above 1,000 cd/m² roll off toward 10,000 (`pq_superwhite`). Test: `pq_matches_st2084_vectors_from_black_to_peak`.
- **HLG.** System gamma 1.2 with a 1,000 cd/m² display peak (`hlg_scene_to_display_nits`). Superwhite above 750 cd/m² compresses (`hlg_superwhite`). 75% signal is about 203 cd/m² (`core/src/render/scopes/tests_axis.rs`, `hlg_seventy_five_percent_is_about_203_display_nits`).
- **Rec.709 transfer.** Piecewise OETF and EOTF with a linear segment below 0.018 (`core/src/color/rec709.rs`). The sRGB EOTF is used for Display P3 stills.
- **Non-finite values.** NaN and infinite inputs become 0. Negative inputs become 0 in the HDR and Rec.709 transforms (`finite_nonnegative`, `finite_unit`, `non_negative_finite`). Test: `non_finite_and_negative_inputs_are_black_in_every_transform`.
- **Luma weights.** Scopes use Rec.709 for SDR (0.2126, 0.7152, 0.0722) and BT.2020 for HDR (0.2627, 0.6780, 0.0593) (`core/src/render/scope.rs`). Creative grade saturation and hue rotation use Rec.709 weights (`core/src/render/grade.rs`, `CreativeGradeVersion::Rec709V1`), closing PRD C04.
- **Limited range.** 8-bit luma 16–235 and chroma 16–240. 10-bit luma 64–940 and chroma 64–960. Full range uses 0–255 or 0–1023. Limited-range decode reaches nominal black and white (`core/tests/color_reference.rs`, `limited_and_full_range_neutrals_decode_to_their_endpoints`).
- **Alpha.** The convention at each stage is in `docs/rendering.md`.
- **Precision.** Colour maths on the CPU use f64. GPU paths use float32 storage for managed source. Final SDR surfaces are 8-bit. HDR output is 10-bit P010 from Software only.

## 11. Acceptance coverage

Test files are relative to `core/`. CI compiles and runs the Rust tests. "Covered" means a host test exercises the row's behaviour at the level named. "Partial" means part of the row has a test, and the status says what is still uncovered and why. "Not covered" means no test checks the row. No row is device-tested or instrument-measured.

### T01–T24

| ID | Requirement | Test on disk | Status |
|---|---|---|---|
| T01 | Rec.709 bars, full and limited; scopes and neutrals | `tests/color_reference.rs` (`rec709_bars_in_full_and_limited_range_read_back_to_the_same_scopes`, `limited_and_full_range_neutrals_decode_to_their_endpoints`), `src/reference/generator/tests.rs` (bar codes) | Partial. Full and limited 8-bit bars give identical scope histograms. Uncovered: device scopes (device). |
| T02 | Genuine 601-tagged SD clip; intentional conversion only | `tests/source_interpretation.rs` (`a_genuine_601_sd_clip_is_neither_auto_locked_nor_read_as_rec709`, `a_601_clip_converts_only_when_the_user_sets_rec709_on_that_clip`) | Covered (host). No device |
| T03 | PQ and HLG clips: matching signal, scopes, exact target tags | `tests/color_reference.rs`, `src/render/scopes/tests_axis.rs`, `tests/export_checks.rs` (`delivery_accepts_only_the_requested_transfer`) | Partial. PQ and HLG signal values and target tags are checked at the export-check level. Uncovered: an independent decode of a real PQ or HLG file (device export) and device scopes. |
| T04 | Override missing tags, undo, save, reopen | `tests/source_interpretation.rs` | Covered |
| T05 | Grade, masked LUT, adjustment, transition; program against target at three timestamps | `tests/golden_frames.rs` (per-scene references, 4×4); `tests/mixed_range_render.rs` (`t05_an_outgoing_dissolve_matches_its_target_at_three_timestamps`); `tests/program_three_timestamps.rs` (`grade_masked_look_adjustment_and_transition_match_an_independent_render_at_three_timestamps`, `masked_grade_look_and_adjustment_match_analytic_values_at_three_timestamps`, `t05_out_dissolve_renders_the_absolute_alpha_at_three_timestamps`); `tests/colour_keying_grade.rs`; `tests/compositor_alpha.rs` | Partial. Analytic values cover the grade, masked LUT, adjustment and out-dissolve at 0.25, 0.6 and 0.9 s, and the grade on translucent text. By analysis, the adjustment check fails on the old adjustment alpha at 0.6 s and 0.9 s (§14). Uncovered: GLES and Vulkan parity (device). Tests added in this pass have not run. |
| T06 | Titles on PQ, P3 photo; master, graphics white and gamut | `tests/compositor_mixed_inputs.rs`, `tests/export_route.rs`, `tests/graphics_white.rs` (`a_title_and_a_display_p3_photo_keep_the_pq_master_in_delivery`), `tests/compositor_graphics.rs` | Partial. Titles over PQ footage and a P3 photo have analytic values through the delivery render. Uncovered: the export route for those titles, and GLES or Vulkan parity (device). Tests added in this pass have not run. |
| T07 | HLG dissolve into PQ with SDR insert; no double tone map | `tests/compositor_dissolve.rs` | Covered (host) |
| T08 | PQ and HLG to SDR, roll-off and Rec.709 signalling | `tests/mixed_range_render.rs` (`t08_pq_and_hlg_preserve_highlight_separation_through_the_sdr_rolloff`), `tests/export_route.rs` | Partial. Host assertions on the render path. Uncovered: decoding an exported file with an independent decoder. `scripts/check-export-decode.sh` covers a synthetic fixture in CI, not a device export. |
| T09 | Change preview monitor and software mode; labels update; hashes stable | `tests/mixed_range_render.rs` (`m12_…`, `t09_changing_the_viewer_route_relabels_…`); `tests/mixed_range_timeline.rs` (`t09_viewer_and_master_hashes_hold_while_the_viewer_route_and_display_change`) | Partial. Labels, master pixels and software viewer pixels are hashed across viewer route and display changes. Uncovered: Media3 output, which the host cannot render, and the preview monitor on a device. |
| T10 | Auto on a Vulkan-capable device with uniform HDR | `tests/renderer_setting.rs`, `src/render/renderer.rs` | Partial. Choice only. Uncovered: the Vulkan probe and the Auto route on a device. |
| T11 | Offline SDR proxy of a PQ original; interpreted once; critical delivery held | `tests/export_originals.rs`, `tests/render_decisions.rs` (`an_offline_verified_sdr_proxy_is_the_source_and_is_not_decoded_as_hdr`) | Partial. Uncovered: offline playback of the proxy on a device. |
| T11a | Old HDR-coded proxy and untagged proxy, online and offline | `tests/media_decisions.rs` (`an_hdr_coded_legacy_proxy_is_regenerated_even_for_an_sdr_source`, `an_untagged_proxy_is_never_trusted_as_sdr`, `an_offline_legacy_proxy_without_its_own_sdr_tags_is_never_read_as_sdr`, `an_offline_verified_sdr_proxy_is_kept_and_migrated_without_its_original`) | Partial. The verdict reads only the proxy and its stored colour, never the original, so offline cases get the same verdicts. Uncovered: the offline device path and migration on a device. |
| T11b | Media3 middle segment, pause, resume and join | `tests/media_decisions.rs` (parity tests), `tests/export_gates.rs` (segment checks) | Partial. Host parity only. Uncovered: Media3 middle-segment encode and decoded colour on a device. |
| T11c | Reopen a verified SDR proxy, then relink its PQ original | `tests/media_decisions.rs` (`a_matching_source_relinks_only_with_its_content_hash`, `cache_identity_follows_the_source_and_its_baked_transform`) | Partial. Uncovered: the window mode and TV picture after relink. These need the Kotlin layer and a device. |
| T12 | Rename or corrupt a conversion LUT mid-job; no publication | `tests/export_lut_hold.rs` (`a_route_accepted_at_admission_holds_when_its_conversion_lut_changes_and_recovers_when_restored`); `src/color/lut.rs` (`a_lut_replaced_at_its_path_stops_matching_the_saved_record`) | Partial. The core route hold is covered: a changed, renamed or removed LUT record holds the route, and restoring the record passes it. Export re-runs this check before the save step (`app/.../export/ExportPipeline.kt`). Uncovered: that Kotlin step, which has no test, and a device run. Replacement at the same path is covered at the record level only. |
| T13 | Shader failure after first chunk; damaged segment invalidated and retried | `tests/export_gates.rs` (`a_shader_failure_after_the_first_chunk_…`), `tests/effect_faults.rs` | Partial. Checkpoint retry keeps chunk 0 and re-records chunk 1 after a clean ledger. Uncovered: a real shader fault and a device encode. |
| T14 | Mutate mux metadata or encoder fallback; fail before publication | `tests/export_checks.rs` (`wrong_primaries_range_matrix_or_coded_depth_hold_output`, `final_mux_must_retain_mandatory_fields_and_faulted_chunks_do_not_pass`) | Covered (host) |
| T15 | Kill during encode, resume after policy edit; no cross-policy chunk reuse | `tests/export_playback.rs`, `tests/forced_kill.rs` | Partial. Uncovered: a process kill during encode, on a device. |
| T16 | Rapid scrub, sequence switch, undo; no stale scopes | `src/render/scopes/tests.rs` (`earlier_seek_or_revision_has_a_different_identity`), `src/render/scopes/tests_replay.rs` (`a_response_computed_before_a_seek_is_late`) | Partial. Host covers response identity for superseded frames. Uncovered: rapid scrubbing and sequence switching in the app (device). |
| T17 | Portrait 9:16, rotated metadata, held frame | `tests/export_geometry.rs` (`a_portrait_nine_by_sixteen_source_scales_to_its_height_with_even_width`); `tests/export_portrait_orientation.rs` (`a_quarter_turn_moves_the_portrait_picture_and_a_full_turn_returns_it`, `a_portrait_hold_samples_the_last_source_frame_under_the_dissolve`); `core/src/export/mp4/tests.rs` (`the_track_matrix_gives_the_upright_rotation_for_each_quarter_turn`); `tests/export_checks.rs` (`an_output_that_is_rotated_or_has_an_unreadable_matrix_holds_output`) | Partial. An MP4 track matrix is read as a quarter-turn rotation, and an output that is rotated or has an unreadable matrix holds. Source rotation is read by the device extractor (`media/source/probe.rs`) and applied in the native decoder layout (`media/ndk/yuv.rs`). Uncovered: that layout step, which has no host test, and any device run. Matroska rotation is not read. The held frame is checked as a `dissolveTail` piece, not in an encoded file. |
| T18 | Switch a project between legacy and managed; reversible | `tests/source_interpretation.rs`, `tests/migration_v4.rs`; `tests/legacy_upgrade_preview.rs` (`a_legacy_sequence_previews_its_upgrade_without_changing_the_saved_project`, `the_upgrade_refuses_an_automatic_master_for_a_legacy_sequence`) | Partial. The A/B preview is host-tested and leaves the saved project unchanged. Uncovered: the Sequence Settings UI and a legacy project opened on a device. |
| T19 | Zero alpha, gradients, superwhite patches | `tests/color_reference_pipeline.rs` (keyed zero alpha stays finite), `tests/mixed_range_render.rs` (`t19_zero_alpha_and_superwhite_layers_stay_finite`), `tests/mixed_range_gradient.rs` (`t19_pq_ramp_…`, `t19_superwhite_…`), `src/color/master/tests.rs` | Partial. Zero alpha stays finite. The 10-bit PQ ramp keeps every code distinct and matches the analytic ST 2084 curve, and superwhite PQ and HLG survive before output mapping. Uncovered: GLES and Vulkan shader output (device). |
| T20 | Long 4K playback and export under memory pressure | Not covered | Not covered. Uncovered: long 4K playback and export under memory pressure (device). |
| T21 | Replace LUT contents at an unchanged path; caches refresh | `src/color/lut.rs` (`a_lut_replaced_at_its_path_stops_matching_the_saved_record`); `src/render/software/decoded.rs` (`replacing_lut_contents_at_the_same_path_refreshes_the_cache`); `tests/mixed_range_identity.rs` (`m16_derived_identity_changes_when_lut_contents_or_codec_configuration_change`) | Partial. The record digest and the software LUT cache are covered, and the derived identity includes the LUT digest. Uncovered: GLES and Vulkan cache refresh and the Kotlin caches (device). |
| T22 | Two sequences with different targets in one project | `tests/export_route.rs` (`two_sequences_with_different_targets_export_their_own_routes`), `tests/mixed_range_sequence.rs` (`m09_…`), `tests/mixed_range_identity.rs`, `tests/mixed_range_timeline.rs` (`t22_and_m11_…`) | Partial. Each sequence's route target is checked. Written frames from two sequences match standalone renders, and editing a sibling leaves the frame unchanged. Uncovered: scopes, route and metadata in the written files (needs an export and a decoder run). |
| T23 | Audio-only export on an unresolved video project | `tests/export_route.rs` (`audio_only_export_skips_an_unresolved_video_colour_gate`) | Covered (host) |
| T24 | Every route against deliberate wrong-colour controls | `tests/export_checks.rs` (`every_delivery_route_fails_its_wrong_colour_controls_for_the_expected_reason`) | Partial. SDR, PQ and HLG routes at the inspection level. Uncovered: encoder output inspected by an independent decoder (needs real encodes). |

### M01–M15

| ID | Requirement | Test on disk | Status |
|---|---|---|---|
| M01 | Insert PQ and HLG between SDR clips; SDR stays locked | `tests/mixed_range_sequence.rs` (`m01_…`, `m01_pq_and_hlg_inserted_…`); `tests/mixed_range_timeline.rs` (`m01_inserted_pq_and_hlg_clips_render_their_own_patches_…`, `m01_highlight_recovery_…`) | Partial. The master stays locked, SDR frames are bitwise unchanged after the inserts, and each inserted clip renders equal to its patch rendered alone. The 1,000 and 2,000 nit PQ and 203 and 721 nit HLG patches stay distinct after mapping, and recovery changes the 2,000 nit patch. Uncovered: absolute SDR shoulder values, which are checked only as relations, and GPU renderers (device). |
| M02 | Two SDR clips in ten PQ clips, majority reversed; PQ survives | `tests/mixed_range_sequence.rs` (`m02_and_m03_…`), `src/color/master/tests.rs` (`a_pq_patch_at_1000_nits_survives_a_pq_master_unchanged`) | Covered (host) |
| M03 | M02 in HLG | `tests/mixed_range_sequence.rs` (`m02_and_m03_…`) | Covered (host) |
| M04 | Ten SDR clips around two HDR clips; remove HDR; reopen | `tests/mixed_range_sequence.rs` (`m04_…`) | Covered (host) |
| M05 | Titles first; probe completion reversed; prompt once | `tests/mixed_range_sequence.rs` (`m05_…`) | Covered (host) |
| M06 | Dissolve matched whites across SDR, PQ and HLG with translucent overlay | `tests/mixed_range_render.rs` (`m06_…`, five dissolve steps) | Partial. No pulse or tint at five dissolve steps over PQ and HLG with a 50% shade. Uncovered: GPU renderers and a meter. |
| M07 | Recover highlights; reset; save and reopen | `tests/mixed_range_render.rs` (`m07_…`), `tests/highlight_recovery_reopen.rs` (`highlight_recovery_survives_save_and_reopen_and_reset_returns_the_default`, `m07_recovered_highlights_…`) | Partial. Pixels match after save and reopen, and a saved reset renders the default. Uncovered: GLES and Vulkan preview and the Kotlin pre-mapping controls (device). |
| M08 | Export SDR-only range of PQ and HDR-only range of SDR | `tests/mixed_range_delivery.rs` (both `m08_…`) | Partial. Route targets are checked for both ranges. Uncovered: file tags in the written files (needs an export and a decoder run). |
| M09 | Duplicate, change target, cancel, apply, undo, redo during queued export | `tests/mixed_range_sequence.rs` (`m09_…`: duplicate, queued snapshot, master-change undo and redo); `core/src/export/queue.rs` (admission, cancel and retry tests) | Partial. Core decides admission (busy, invalid window, missing snapshot), per-sequence workspace keys, what a cancel discards and what a retry clears. Uncovered: the Kotlin adapter (`ExportService.kt`, `ExportJobFactory.kt`) and the cancel UI, which have no test and no device run. |
| M10 | Freeze HDR at a transition; reverse retime; resume across chunks | `core/tests/m10_reverse.rs`, `tests/mixed_range_identity.rs`, `tests/playback_dissolve_tail.rs` | Host cases cover reverse source mapping, PQ hold selection and compositing, checkpoint reuse on the same direction, and a hold when no compatible native encoder is available. The Media3 tail does not carry PQ or HLG holds (`media3Carries` is false, `tests/playback_dissolve_tail.rs`), so that route holds the export. An 8-bit SDR hold is carried at the transition's source timestamp. Android decoder seeking, real HDR chunk resume and device playback remain unverified. |
| M11 | Share an asset across two sequences; paste a grade | `tests/mixed_range_identity.rs` (`m11_…`), `tests/interaction_paste.rs` (`a_grade_and_lut_pasted_from_another_sequence_keep_their_authored_domain`), `tests/mixed_range_timeline.rs` (`t22_and_m11_…`) | Partial. The source key is target-independent and the derived key is target-specific. A shared asset renders the same in a PQ and an SDR sequence as it does alone. Uncovered: the app's shared decode cache, which is Kotlin and has no host test. |
| M12 | HDR TV connected; tablet to SDR simulation; TV removed | `tests/mixed_range_render.rs` (`m12_…`); `src/monitor/state_tests_lifecycle.rs` (`removing_an_hdr_tv_keeps_the_pq_master_and_returns_the_local_view_exactly`) | Partial. Removing the TV returns the local path to its no-TV value and keeps the PQ master. Uncovered: Program scopes and output samples on a device, and a TV removed during playback. |
| M13 | Sequential, random-seek and resumed renders around a flash | `tests/mixed_range_identity.rs` (`m13_…`), `tests/mixed_range_render.rs` (`m13_renders_around_a_flash_…`), `tests/mixed_range_seek_resume.rs` (`sequential_random_seek_and_resumed_renders_produce_the_same_pixels_around_a_flash`) | Partial. Compositor pixels match across sequential, random-order and resumed renders with a fresh decoder, and shots either side of the flash stay identical. The decoder is a stub. Uncovered: real decode, hardware seek and the app's resume path (device). |
| M14 | Unsupported dynamic metadata with a compatible base layer | `tests/mixed_range_identity.rs` (`m14_…`) | Covered (host) |
| M15 | Pinned reference and clipping diagnostics during export | `tests/mixed_range_identity.rs` (`m15_…`: reference match rules; export intent returns no diagnostics); `tests/mixed_range_timeline.rs` (`m15_clipping_overlays_…`) | Partial. Export refuses clipping overlays, and the deliverable is bitwise unchanged after an overlay render. Uncovered: the clean TV output and overlay visibility on a device. |

### E01–E12

The monitor tests are in `core/src/monitor/` (`state_tests.rs`, `measurements.rs`, `geometry.rs`, `colour.rs`). No Kotlin unit test covers the external monitor.

| ID | Requirement | Test on disk | Status |
|---|---|---|---|
| E01 | Launch with TV attached, paused midway; still appears | `src/monitor/state_tests_lifecycle.rs` (`a_tv_attached_before_launch_shows_the_paused_frame_without_play`) | Partial. The monitor selects the attached TV and takes the paused frame without Play. Uncovered: the Android window and a real or simulated display. |
| E02 | HDMI plugged during playback and unplugged while scrubbing | `src/monitor/state_tests.rs` (`disconnect_and_reused_display_id_ignore_old_surface_callbacks`, `hdmi_plugged_mid_playback_…`) | Partial. Plugging in follows the program without resetting it. Unplugging while scrubbing drops late frames, and replugging resumes. Uncovered: physical HDMI hot-plug, audio and Android callbacks (device). |
| E03 | Grade, trim, step, undo, switch sequence; TV tracks | `src/monitor/state_tests_lifecycle.rs` (`grade_trim_and_undo_keep_the_program_surface_and_a_sequence_switch_drops_stale_frames`) | Partial. Same-sequence edits keep the surface, and a sequence switch drops frames from the old one. Uncovered: step and inspector changes, and the TV picture on a device. |
| E04 | Thirty attach and remove cycles | `src/monitor/state_tests.rs` (`thirty_attach_and_remove_cycles_never_let_a_stale_surface_submit`) | Partial. State machine only. Uncovered: physical attach and removal, and surface creation during removal (device). |
| E05 | Rotate, change TV mode, sleep and wake, recreate activity | `src/monitor/state_tests.rs` (`inaccessible_preferred_display_falls_back_and_resize_ignores_old_submissions`) | Partial. Resize only. Uncovered: rotation, TV mode change, sleep and wake, and activity recreation (device). |
| E06 | Portrait, anamorphic, square and landscape fixtures | `src/monitor/geometry.rs` (`fits_portrait_landscape_and_rotated_anamorphic_pictures`) | Covered (host geometry) |
| E07 | Every colour combination in EXT-06 | `src/monitor/colour.rs` (`only_matching_verified_hdr_surfaces_accept_hdr_frames`) | Partial. Output-path table only. Uncovered: each colour combination on an HDR chain, checked with a capture (device). |
| E08 | Two displays; remove active; Off; reconnect | `src/monitor/state_tests.rs` (`selection_uses_platform_order_excludes_host_and_keeps_equivalent_window`) | Partial. Host covers selection order and fallback. Uncovered: real displays, the Off setting and reconnection in the app (device). |
| E09 | Lock, background, switch projects, Blackout | `src/monitor/state_tests.rs` (`project_boundary_blackout_and_off_reject_in_flight_frames`, `background_and_blackout_…`) | Partial. Project switch and blackout reject in-flight frames. Background and resume drop old frames, and blackout does not resume by itself. Uncovered: Android lock and background callbacks and project close in Kotlin (device). |
| E10 | Mirror-only device, unsupported adapter, rejected presentation | `src/monitor/colour.rs` (unverified surfaces are `Unavailable`) | Partial. Unverified surfaces are unavailable (`colour.rs`). Uncovered: mirror-only and rejected presentations on a device. |
| E11 | Slow HDMI sink, audio route switch, thermal load | Not covered | Not covered. Uncovered: a slow HDMI sink, an audio route change and thermal load (device). |
| E12 | Same paused frame with external output on and off | `src/monitor/state_tests_lifecycle.rs` (`external_output_changes_leave_the_local_program_identity_and_path_unchanged`); `src/render/scopes/tests_replay.rs` (`external_output_and_program_scopes_read_identical_master_codes`) | Partial. Toggling the external output, blackout, pattern, selection or viewing leaves the local program identity and path unchanged. On the software path, the external PQ words equal the local delivery frame, the scope histogram of those codes equals the local histogram, and the local frame is unchanged after output is turned off. Uncovered: GPU readback, the HDMI signal and the TV, which need a device. |

## 12. Handoff ledger (PRD §11)

Host results come from CI, which compiles and runs the Rust tests. This pass did not run cargo or Gradle locally, so the tests added in this pass have not run yet. Device and route for every row: unverified.

| Requirement | Change on disk | Evidence path | Remaining limitation |
|---|---|---|---|
| P0-A | Partial. Per-field exact tag check with reasons; output hold with recovery text; a rotated output or an unreadable track matrix holds. Independent decoder check runs in CI as the `export-decode` job on a synthetic 10-bit PQ fixture. PQ MaxCLL and MaxFALL are measured from every encoded frame on the software renderer, combined over chunks, written as the `clli` box, and matched on re-read | `core/src/export/signal.rs`, `colour.rs`, `output_integrity.rs`; `core/tests/export_checks.rs`; `scripts/check-export-decode.sh` (independent decoder check); `.github/workflows/ci.yml`; `core/src/export/light/`; `core/src/export/mp4/content_light.rs`; `core/src/export/mp4/light_tests.rs` | Media3 fallback mismatch is checked, but not run. Mastering display (`mdcv`) is not written: the project declares no mastering source, so none is invented. Dynamic metadata is not written. HLG has no static metadata. GPU surface and Media3 paths expose no pixels, so they omit MaxCLL and MaxFALL (PQ currently always takes the software route). The measurement reads the RGB encoder input, before 4:2:0 subsampling and 10-bit quantisation. The host tests for this change have not run yet, and no device export is checked. The script passed locally on the fixture (ffmpeg 7.1.6) and failed on a wrong transfer tag. The CI job has not run yet. Real device exports are not checked. The script does not handle rotation side data. Folder publish (A.7) writes a temporary document, verifies it and renames it when the provider supports rename; otherwise it writes in place and shows a notice. Not run on a device. |
| P0-B | Partial. Render fault ledger, stage observation on native exports, held publication | `core/src/render/fault/`, `core/src/export/native/mod.rs`; `core/tests/export_gates.rs`, `core/tests/effect_faults.rs` | Software preview does not read observed stages (`render_frame_observed`). Media3 graded clips held |
| P0-C | Partial. Evidence record, source interpretation, format 6 migration. Container colour is read from the `moov` sample description for plain and fragmented MP4, and from the Matroska/WebM `Tracks` element for the first video track whose codec matches | `core/src/interpretation/`, `core/src/export/mp4/` (`tests.rs`, fragmented probe), `core/src/export/matroska/` (`ebml.rs`, `tracks.rs`, `mod.rs`, `tests.rs`), `core/src/store/migrate.rs`; `core/tests/source_interpretation.rs`, `migration.rs`, `migration_v4.rs`, `source_profile.rs` | Fragmented files have no sample-level codec evidence; headers come only from the codec configuration box (`avcC`, `hvcC` or `av1C`). Matroska headers come from `CodecPrivate`, and an absent colour field is read as unspecified, so it falls to the §5 rules. Matroska has no sample-level probe and no rotation. The EBML and Tracks parser passed 5 std-only tests under `rustc --test` in a scratch crate; CI compiles and runs the Matroska probe tests. Other containers have none. ICC and siting unverified on device |
| P0-D | Partial. Linear BT.2020 master composite on the PRD 1,000 cd/m² working scale (one constant for CPU, GLES, Vulkan and Media3), V2 transforms, LUT colour space, and `workingScaleNits` | `core/src/color/`, `core/src/render/working_space.rs`, `core/src/interpretation/sequence.rs`; `core/tests/color_*.rs`, `core/src/color/master/tests.rs` | Analytic vectors at 1e-6 cover Rec.709, PQ, HLG, BT.2020 to Rec.709, encoded luma, neutrals and blends (`core/tests/color_independent_vectors.rs`). GLES and Vulkan parity unmeasured |
| P0-E | Managed Clip and Program scopes read the GLES render plan's mastered linear composite, then use the shared target encoder and 10-bit PQ/HLG bins. CPU replay is the labelled fallback; Source HDR remains on the native 10-bit decoder. | `core/src/render/scopes/{capture,measurement,route}.rs`, `core/src/render/gles/android/{mod,texture}.rs`, `app/src/main/java/app/framewell/render/scopes/Scopes.kt`; scope tests | Bounded to preview resolution (at most 1,048,576 pixels). Device readback timing and GLES/software/Vulkan parity have not been verified. Legacy HDR and display simulation remain unavailable. |
| P0-F | Partial. Viewer transform decision; local HDR surface on the OpenGL ES route (`SurfaceView`, RGB10_A2 with BT.2020 PQ or HLG colourspace, confirmed before `hdrPreview`) and on the Vulkan route when the probe reports `hdrWindow` (10-bit A2B10G10R10 swapchain, confirmed after each presented frame); proxy verdict wired into `SourceOverlay.kt` | `core/src/render/hdr_display.rs`, `core/src/render/hdr_display/tests.rs`, `core/src/render/gles/android/{mod,monitor}.rs`, `core/src/render/vulkan/{device,external,window,mod}.rs`, `core/src/render/vulkan/presentation/{mod,ffi}.rs`, `core/src/render/vulkan/surface/preview.rs`, `core/src/render/probe/`, `core/src/render/renderer.rs`, `core/src/jni_api/gles/surface.rs`, `app/.../ui/viewer/OpenGlPicture.kt`, `app/.../playback/OpenGlPlayback.kt`, `app/.../editor/SourceOverlay.kt`; `core/tests/media_decisions.rs` | Host decision tests only. Not compiled or run on a device here (no cargo or gradle). Platform display facts unverified on the MatePad. Software shows the simulation. The Vulkan HDR window is written but not compiled or run here, and `hdrWindow` proves only that the instance advertises the extension. Auto keeps Vulkan only when `hdrWindow` is true, otherwise it prefers OpenGL ES. Overlay stacking over the `SurfaceView` is unchecked. Media3 viewer is approximate |
| EXT-01–08 | Partial. Monitor state, geometry and output path in Rust; Android presentation code in `app/.../monitor/` and `ui/viewer/ExternalProgramMonitor.kt` | `core/src/monitor/`; `core/src/monitor/state_tests.rs`, `geometry.rs`, `colour.rs`; `core/src/render/software/program_words.rs` | E01–E12 not run. PQ and HLG external output is written for OpenGL ES, Software and Vulkan but has not run on a device (PRD §13, see known-limits). In-app EXT-08 counters and timing available. Reference-device budgets remain unmeasured |
| P0-G | Partial. Sequence policy, automatic lock, mixed composition, export gate, viewer | `core/src/model/sequence_colour.rs`, `core/src/interpretation/sequence.rs`, `core/src/edit/colour.rs`, `core/src/export/route.rs`, `core/src/render/mastering.rs`, `core/src/color/master/`; `core/tests/mixed_range_*.rs`, `export_route.rs`, `export_mixed_range.rs`, `compositor_mastered.rs`, `compositor_dissolve.rs` | M10 covered by host cases. HDR held-frame precision and resumed chunks on device remain unverified. Several M rows partial (§11) |
| P1-A | Partial. Still reader, SDR graphics transform, capability over the requested range | `core/src/color/still/`, `core/src/export/route.rs`; `core/src/color/still/tests.rs`, `core/tests/compositor_mixed_inputs.rs`, `export_mixed_range.rs` | HEIF Dolby Vision (`dvcC`, `dvvC`) on the primary item holds HDR delivery. HDR10+ is detected only from a SEI inside the primary item's first 4 MiB when read from a file path, and the first 256 KiB for a content URI. Platform decoding of HEIF pixels is not host-tested or device-tested. Graphics-white parity across renderers awaits device tests |
| P1-B | Partial. LUT records and digest check, LUT colour space, tiled 65-point atlas, native atlas precision; route hold on a changed or missing record | `core/src/color/lut.rs`, `core/src/render/lut/`, `core/src/export/route.rs`; `core/tests/lut_kind.rs`, `render_lut*.rs`, `color_lut_space.rs`, `export_lut_hold.rs` | Conversion LUT strength is fixed at 100%, as the UI states. That is the documented choice for this row; no adjustable strength is built. Native atlas is float32 (`atlasPrecision`). Media3 uploads 8-bit when the GL context lacks half-float storage. The viewer status line now says so (`viewer_status_lut_eight_bit_detail`). Not checked on a device. Replacement at the same path is tested at the record level only |
| P1-C | Partial. Native proxy manifest records the measured matrix, compares it on reuse, and reports matrix changes; version 1 manifests load and migrate without treating the newly recorded field as a mismatch. Media3 fallback | `core/src/media/proxy/`, `core/src/media/ndk/proxy/`, `core/src/export/mp4/`; `core/tests/media_decisions.rs`, `core/src/media/proxy/plan.rs` | Matrix is unavailable for non-MP4 sources and conflicting or unreadable MP4 evidence. Output not inspected on device. Segment joins not run. HDR-coded legacy proxies regenerate. Host tests added but not run here |
| P1-D | Partial. Golden export row, golden comparator, qualification documents | `core/src/render/golden/export.rs`, `core/tests/golden_frames.rs`, `docs/golden-captures.md`, `docs/device-gates.md` | Tolerance 8 not calibrated on a device. A patterned 10-bit BT.2020 limited 4:2:0 P010 fixture exists (`core/tests/color_420_fixture.rs`) and freezes edge siting and the P010 layout; induced matrix, siting, range and depth faults change it. It is uncompressed, so no lossy codec edge pattern is covered |

Mixed-range test files: `core/tests/mixed_range_delivery.rs`, `mixed_range_identity.rs`, `mixed_range_render.rs`, `mixed_range_sequence.rs`, `mixed_range_gradient.rs` and `mixed_range_timeline.rs`. Held-frame code is in `core/src/playback/dissolve.rs`, `HeldFrameFiles.kt` and `TailSequenceBuilder.kt`; §9 covers that route.

## 13. Trust summary

- **Trusted today:** none for colour-critical delivery or measurement on a device.
- **Works with rules, not measured:** SDR export of an SDR sequence on Software, GLES or Vulkan. The rules are on disk and some tests exist. None was run in this pass.
- **Simulation only:** HDR masters in the viewer, and HDR masters on the external monitor whenever the route (OpenGL ES, Software or Vulkan) cannot confirm a 10-bit surface. Those outputs are 8-bit SDR. The Software and Vulkan HDR paths are written but unverified on a device.
- **Held by design:** unresolved masters, unresolvable HDR targets, missing LUT records, unreadable held frames, HDR stills with gain maps or HDR and unsupported HEIF colour signals, and failed final checks.
- **Blocked:** HDR and mixed Program scopes, HDR Clip scopes, Media3 managed delivery, 10-bit AVC delivery.

Smallest next reproductions, in order:

1. Run `cargo test --manifest-path core/Cargo.toml` on CI and record the result for every test named in §11.
2. Export one SDR and one PQ sequence on the MatePad and inspect the files with `ffprobe` and an independent decoder (PRD §9 steps 4–5). `scripts/check-export-decode.sh` covers the decoder step with `--expect-*` tags and `--sample` codes. It runs in CI on a synthetic 10-bit PQ fixture, which does not replace a check of a real device export.
3. Dissolve a PQ clip with a frozen HDR frame and export it, to confirm whether the held frame holds the export (M10).
4. Run E01 with a fake secondary display, then with one real SDR TV, and record the monitor state at each step.
5. Measure one SDR patch set and one PQ patch set with a meter (PRD §9 step 7) before any accuracy claim.

## 14. Audit: keying, grade, alpha and identity

Read against the code and reasoned through by hand. None of this has been compiled or run in this pass. CI must run the tests named below before any row above moves to "Covered".

### Checked, no change needed

- **Keying.** The CPU path (`core/src/render/key.rs`) and `core/src/render/gles/shaders/key.glsl` compute the same BT.709 chroma distance and the same spill rule. The CPU path replaces non-finite input with zero. The GLSL path does not. Tests: `core/tests/colour_keying_grade.rs`.
- **Grade.** The CPU path (`core/src/render/grade.rs`) and `core/src/render/gles/shaders/grade.glsl` run the same steps in the same order: auto balance, lift, gamma, gain, saturation, hue, lightness, clamp. On the GPU the curve runs in its own shader. Analytic tests: `core/tests/colour_keying_grade.rs`.

### Fixed or covered

- **Retime blending.** `interpolate` in `core/src/compositor/interpolation/mod.rs` now blends premultiplied colour and unpremultiplies afterwards. Translucent white against transparent black no longer darkens at the edge. Motion estimation is unchanged. Test: `core/tests/compositor_alpha.rs`.
- **Adjustment layers.** `adjust` in `core/src/compositor/blend.rs` grades the backdrop colour and keeps its alpha. Before, a partly transparent backdrop was raised to full alpha and mixed with ungraded colour. The GLES adjustment path was not changed or reviewed.
- **Translucent text.** Sampling already premultiplies around the filter taps. A grade on translucent text now has a test that acts on the straight colour before compositing. Test: `core/tests/compositor_alpha.rs`.
- **Motion-field cache.** `core/src/render/sources/blend.rs` keys the field on location, source revision, both times and size, so a replaced source invalidates it.
- **Derived identity.** `core/src/render/cache_identity.rs` adds the LUT digest, the tone and gamut mapping revisions, and the codec configuration. `derived_key` has no production caller in this checkout, so only the tests exercise it. Test: `core/tests/mixed_range_identity.rs` (`m16_…`).
- **YUV rotation.** The rotation maths is in `core/src/media/ndk/orientation.rs`. Four host tests pass under a scratch `rustc --test` build. The NDK decoder calls it on Android only.
- **Proxy interpretation (PRD 330).** `interpreted_hdr` in `core/src/reference/timeline/source.rs` is the one rule for whether a media's chosen file is read as HDR. `render/software/plan.rs` and `render/hdr_display.rs` (through `source_hdr`) both use it. The software plan had its own proxy rule before. Test: `core/tests/proxy_interpretation.rs`.
- **Auto Color basis (PRD 318).** `core/src/color/autocorrect/basis.rs` refuses graded and program bases, and HDR source colour, before analysis. `core/src/jni_api/color.rs` takes the basis as JSON from `AutoColorNative.analyze`, and `AutoColorAnalyzer` fills it with the source colour. Test: `core/src/color/autocorrect/tests_basis.rs`.
- **Scope identity (PRD 336).** The scope plan hash includes the digest of each active clip's LUT file, so a LUT replaced at the same path changes the identity. Test: `core/src/render/scopes/tests_identity.rs`.
- **Source revision (PRD 336 and 406).** `update_media` bumps the media source revision when the fingerprint, URI or colour evidence changes, and bumps the sequence revision on those changes and on any proxy or offline change. Thumbnails key on the source revision. Test: `core/tests/media_revision.rs`.
- **Look LUT primaries (PRD 315).** `core/src/render/gles/shaders/lut.glsl` converts Rec.709 to Rec.2020 before a PQ or HLG encode and back after the decode, as `look_in_space` does on the CPU. Before, PQ and HLG looks differed from the CPU path. No test runs the GLSL.
- **Matroska display rotation (PRD 402).** `core/src/export/matroska/tracks.rs` reads the Projection pose roll. A plain rectangular quarter turn reports 0, 90, 180 or 270 degrees, and a track with no Projection reports 0. Anything else reports no rotation. Tests: `core/src/export/matroska/tests.rs`.

### Not done

- **Proxy verification and monitor path (PRD 330).** Rust does not verify a proxy file. The gate is in Kotlin: `SourceOverlay` attaches an offline proxy only when `ProxyVerifier.verdict` reports it usable. The external monitor path was not checked for which file it reads. An offline original with no proxy still sets HDR window mode, as before.
- **Auto Color device check (PRD 318).** The Rust basis guard and its host tests are written but not run. Kotlin still builds the basis from the media colour, and Auto Color has not been run on a device.
- **Invalidation breadth (PRD 336 and 406).** The export route checkpoint includes the digest of each active clip's LUT file (`core/src/export/route/problems.rs`, `lut_checkpoint`), so a LUT rewritten at the same path does not reuse finished chunks on resume. There is no pre-render cache in this checkout, so nothing to invalidate there.
- **Matroska rotation consumer (PRD 402).** The reader now sets `display_rotation`, but nothing reads it for Matroska sources. `core/src/export/colour.rs` checks only MP4 outputs (`Observations::first_issue` verifies the container is `mp4`), and the source probe does not read the field. The roll's sign is not checked against a real Matroska file.
- **Look LUT domain excess (PRD 315).** The PRD's residual claim did not match the code. The GLES Linearize pass and the CPU path both keep pre-grade excess, and both clamp the LUT input to the cube. Only the primaries mismatch was changed (`core/src/render/gles/shaders/lut.glsl`). Whether the look should act on highlights above SDR white, and whether GPU paths should keep domain excess, are design decisions. The Media3 formula in `render/working_space.rs` keeps domain excess and can differ.
- **Verification.** Nothing in this pass was compiled, linted or run. CI must run `cargo test` and clippy with the new tests `core/tests/proxy_interpretation.rs`, `core/tests/media_revision.rs`, `core/src/color/autocorrect/tests_basis.rs`, `core/src/render/scopes/tests_identity.rs` and `core/src/export/matroska/tests.rs`, and must compile `lut.glsl` for GLES and Vulkan.
