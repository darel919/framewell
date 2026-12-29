# Golden frame captures

The stored golden cases are 21 scenes. Each is a 4 by 4 software-compositor frame in `core/tests/golden/*.txt`, with a tolerance of 1 code value recorded in the file header, checked per channel by `compare` (`core/src/render/golden.rs`). The block-centre export check is a separate check with a tolerance of 8 code values per channel (`TOLERANCE` in `core/src/render/golden/export.rs`). PRD C09 specifies 8 for that check only, and the code matches it. They are not exportable projects. Scene sources are in `core/src/render/golden/scenes/`. Of the 21, 18 are opaque and 3 contain transparent pixels.

For the partial green column in `chroma_key_green`, the source differs from the key by 0.8 in red and blue. The Rec.709 chroma deltas are `0.8 × 0.7152 / 1.8556` and `0.8 × 0.7152 / 1.5748`. The Euclidean distance, threshold 0.4 and softness 0.1 give 0.765271 coverage. Spill suppression lowers green to 0.96. That coverage over the 0.5 gray backdrop gives full-range 8-bit RGBA `[186, 217, 186, 255]` after rounding.

## Android diagnostics: preview and export rows

The diagnostics screen runs `core/src/render/golden/report.rs` and prints one row per scene and backend:

- GLES and Vulkan rows render the scene on the device and compare it with the stored reference at one code value.
- Export rows encode the scene with the engine's export path, decode the file back, and compare it. The rest of this document covers them.

### Export row

`core/src/render/golden/export.rs` runs these steps for each scene:

1. Render the scene with the software compositor, the same renderer the stored references come from.
2. Upscale the frame in `core/src/render/golden/block.rs`. Each reference pixel becomes one 64 by 64 block of a single colour, so the encoder input is 256 by 256. The stored references do not change.
3. Encode one frame with the first hardware encoder that MediaCodec reports for `video/avc` and that accepts NV12 or I420 input. The encode uses the export path (`core/src/media/ndk/encode.rs`) at 8 Mbit/s and 30 fps, with BT.709 limited range and no profile tag (`Signal::sdr(false)`). The temp file is `golden-export-<scene>.mp4` in the app cache directory (`tempDir`, passed from `ui/diagnostics/DiagnosticsModel.kt`).
4. Decode the MP4 with the NDK decoder (`core/src/media/ndk/video.rs`). A decoded frame of any other size fails the row.
5. Sample the pixel at the centre of each block, 32 pixels in from its top and left edges, and compare it with the stored reference pixel at 8 code values per channel.
6. Delete the temp file. A failed delete is reported as a failure.

Each row has one of three states:

- `pass`: every sampled pixel is within tolerance.
- `fail`: encode or decode returned an error, the decoded size differs, or a channel is outside tolerance. The row gives the reason.
- `missing`: the export cannot be checked. Three scenes are missing because their stored output has transparent pixels, and H.264 keeps no alpha: `transition_cross_dissolve_midpoint`, `transition_wipe_midpoint` and `transition_out_wipe_midpoint`. A device with no hardware H.264 encoder that accepts NV12 or I420 input is also missing.

### E12 external Program monitor capture

Keep the export golden row separate from external-display evidence. For E12, pause on a recorded sequence revision and PTS, then capture the same Program frame with the external monitor enabled and disabled. Preserve the host scope/master comparison and the app-reported PTS skew with the run record. A screenshot of the TV or Android presentation cannot establish HDMI signal format or physical latency; those require an independent capture device or signal analyzer. No external-display capture is available yet, so E12 remains open on hardware.

### Why upscale, and why centres

Many hardware AVC encoders reject a 4 by 4 frame. The 64 by 64 block size gives:

- An encoder input of 256 by 256. Both sides are multiples of 16, the H.264 macroblock size, so no macroblock covers two reference pixels. The 2 by 2 chroma samples do not cross a block edge either, because 64 is even.
- A size chosen in code. The engine's encoder capability record (`route::Encoder`) holds the encoder name, accepted formats and profiles, with no size range. Rust cannot read a per-device minimum from it. No device's reported minimum was checked; the on-device export row is the check.
- Sampling at block centres. Codec ringing sits next to sharp edges, and in the upscaled frame the only sharp edges are the block borders. A centre sample is at least 31 pixels from any border, so ringing does not reach it. Every compared pixel lies in a flat block.

The comparison stays per reference pixel. The sampled frame is 4 by 4 and the tolerance check is the one used before.

### Expected output: the reference pixel

Each block is one colour in RGB, so its chroma is the reference pixel's own chroma. Subsampling 4:2:0 averages chroma only over blocks that already match, so it changes nothing. The expected value is the stored reference pixel itself.

The earlier model averaged chroma over each 2 by 2 block of the 4 by 4 frame, in `yuv420.rs`. It existed only to absorb chroma detail at pixel scale, which the upscale removes, so the module is gone.

Colour states at each step:

- Stored reference: 8-bit RGBA, SDR.
- Encoder input: 8-bit 4:2:0 YUV, BT.709 matrix, limited range (Y 16 to 235, chroma 16 to 240).
- Decoded output: 8-bit RGBA.

Between the reference and the decoded pixel remain the 8-bit rounding of Y, Cb and Cr, and the rounding of RGB. That is the rounding term in the tolerance below. The expected value does not call `core/src/media/ndk/yuv.rs`, so a matrix or range error in the engine's YUV path shows up as a mismatch.

### Tolerance: 8 code values

The tolerance has two parts.

- Rounding, measured in an earlier pass: at most 2 code values. A scratch harness outside the repo, not kept, copied the arithmetic of `yuv.rs` (BT.709 limited-range encode with 8-bit rounding, decode, RGB rounding). It ran on the 18 opaque stored references with uniform blocks and no codec. The largest error was 2, on `blend_normal` and `blend_overlay`. The earlier 4:2:0 model gave 2 too, so this term did not change.
- Codec allowance, judgement: 6 code values. This is not measured and was not checked on a device.

The tolerance stays at 8. Removing the chroma model did not change the measured rounding term, and a smaller allowance for the codec would be a guess that could fail good devices. Calibrate the allowance on a device: if a flat scene fails with more than 6 codes of error, record the device result here before changing `TOLERANCE` in `export.rs`.

The same harness shows that the tolerance still catches the common colour mismatches, measured against the reference pixels:

- A full-range decode instead of limited range moves more than 8 codes on 14 of the 18 scenes, reaching 20. The earlier 4:2:0 model gave 13 scenes and 20 codes.
- A BT.601 decode instead of BT.709 moves more than 8 codes on 12 of them, reaching 33. The earlier model gave 9 scenes and 24 codes.

Some mismatches stay within tolerance and go unnoticed. A full-range mismatch stays at 2 codes or fewer on `grade_auto_then_manual`, `grade_curve_knot`, `grade_lift_gamma_gain` and `grade_lightness_quarter`. A BT.601 mismatch stays at 8 codes or fewer on those four and on `lut_intensity_full` and `lut_intensity_zero`.

### Limits

- Not run on a device. No Gradle build or device run was made for the export row. The Rust export code was not compiled for Android in this change; CI's Gradle job is the first compile check.
- Host checks in the earlier pass: `block.rs` and its two host tests were compiled and run in a scratch crate outside the repo with `rustc`, and linted with clippy. The full `core` crate was not built with cargo, because only 2 GB was available on the VPS and cargo needs 4 GB. CI runs `cargo test` and `cargo clippy -D warnings`.
- The export row renders with the software compositor. It does not cover the GLES surface export or the Vulkan picture export.
- A 256 by 256 frame may still be rejected by an encoder or decoder. The row then fails with the reason. Size ranges in `route::Encoder` would let Rust pick a size per device, but the Kotlin side would need to report them.
- Alpha is not exported. What an export shows for transparent pixels, compositing over black or not, is not defined by the golden references. This is open.
- The stored scenes cover SDR. Record independent expected values and the derivation before updating a reference for an intentional transform change.
- Patterned fixtures now cover 4:2:0 edges, chroma siting, 10-bit packing, range, matrix and transfer (`core/tests/color_420_fixture.rs`, `core/tests/color_420_sdr_fixture.rs`). Lossy budgets are not measured. `core/src/render/golden/lossy.rs` returns `Unqualified` for any route without a budget (`judge`, `Verdict::Unqualified`). It returns `Unmeasured` only when a budget exists but a sample split is missing or one of its parts has no samples. No route has a budget yet (`BUDGETS` is empty in `core/src/export/lossy.rs`). A lossy delivery is disclosed as `lossyAccuracyNotQualified` and is not held: the qualification is recorded in the render decision and does not set the export decision (`core/src/export/route/decision.rs`, `core/src/export/output_integrity.rs`). The 601 and 709 numbers in "Tolerance" came from a scratch harness outside the repo. The section below has the replacement evidence.

## Managed colour evidence

These are the PRD §7.2 gates for managed patches, preview against delivery, identity and lossy export. They are metric and gate code plus host tests. No device capture exists yet, so no route has a measured managed-patch result. The numbers below come from std-only `rustc` scratch builds, not `cargo test`. Those builds mount the real `core/src/color/difference/`, `core/src/render/golden/` and `core/src/compositor/frame.rs` files and run the new test files against them.

### Metrics

| Module | Definition |
|---|---|
| `core/src/color/difference/cielab.rs` | BT.709 RGB to XYZ through `gamut::rgb_to_xyz`, with the D65 white from the same matrix. CIE L\*a\*b\* with the standard ε and κ. |
| `core/src/color/difference/ciede2000.rs` | CIEDE2000 with kL = kC = kH = 1, following Sharma, Wu and Dalal (2005). |
| `core/src/color/difference/itp.rs` | ICtCp from BT.2020 linear nits, with the BT.2100 LMS and ICtCp matrices and ST 2084 encoding. ΔEITP = 720 √(ΔI² + ¼ΔCt² + ΔCp²), per BT.2124. |
| `core/src/color/difference/summary.rs` | Mean, p95, maximum and worst coordinate. A NaN sample makes the summary fail its limits. |

### Gates

| Gate | Definition | PRD |
|---|---|---|
| SDR managed patches | Codes decoded with BT.1886 (gamma 2.4, ideal black, white at 1). Mean ΔE00 ≤ 1 and maximum ≤ 3. Codes below zero clamp to black, and codes above one keep the same power law, so clipping shows as a difference. | line 369 |
| HDR managed patches | PQ codes decoded to absolute nits, then mean ΔEITP ≤ 1 and maximum ≤ 3. | line 370 |
| Preview against delivery | The same two gates on matched pre-encode frames of the same size. Both frames must be opaque, and a non-finite sample fails. Monitor adaptation is outside the comparison. | line 371 |
| Identity | Maximum code error ≤ 1 at 8-bit and ≤ 2 at 10-bit. Each channel's minimum and maximum must match within the limit. A non-decreasing reference ramp must stay non-decreasing. | line 367 |
| Lossy | Uniform pixels (all four neighbours identical in the reference) and edge pixels are measured separately. Budgets are keyed by codec, profile, bitrate and device. A route without a budget returns `Unqualified`, not a pass. `Unmeasured` means a budget exists but a sample split is missing (`judge`, `core/tests/color_lossy_budget.rs`). | line 372 |

The limits are the PRD's proposed targets. They have not been loosened.

### Scratch evidence

| Check | Result |
|---|---|
| Sharma 2005 test data, 34 pairs | Every pair is within 4.95 × 10⁻⁵ of the published value, which is the rounding of the four-decimal table. |
| Sharma pair 26 | The published `b2` is −4.0864. An earlier recall of −4.0920 gave ΔE00 1.2595 against the published 1.2630, so the recall was wrong and the implementation was right. The test uses the published value. Source: the Sharma test data file `ciede2000testdata.txt`, fetched from the Rochester site. It was not checked against the 2005 PDF. |
| CIELAB, sRGB primaries | Within 7.8 × 10⁻³ of Lindbloom's sRGB values. The difference comes from the matrix: this code derives the BT.709 matrix from its chromaticities, and Lindbloom uses a rounded four-digit matrix. The test tolerance is 0.01. |
| PQ neutrals | 100, 203, 1,000 and 4,000 cd/m² encode to 0.5080784, 0.5806889, 0.7518271 and 0.9025724. Each is within 4.2 × 10⁻⁷ of the PRD vectors. |
| ΔEITP, neutral 100 and 203 nits | 52.2795, against 720 × (0.580689 − 0.508078) = 52.2799. |
| SDR, one 8-bit code | Mean ΔE00 0.329, maximum 0.403. Pass. |
| SDR, BT.601 decode of BT.709 patches | Mean ΔE00 3.44, maximum 6.67. Fail. |
| HDR, one 10-bit code | Mean ΔEITP 0.704. Pass. |
| HDR, 0.05 PQ code shift | Mean ΔEITP 36.0. Fail. |
| Lossy stress fixture, 8 × 8 with one-pixel checker columns | Uniform patches: 0.0 codes, 24 pixels. Edges: mean 144.1 and maximum 180.2 codes, 40 pixels. This is the 4:2:0 subsampling floor on a deliberately hostile fixture, not a typical scene. |
| Same fixture, BT.601 decode of BT.709 chroma | Uniform patches: mean 9.2 codes against a budget of 0.5. Fail. |
| 8-bit SDR block edges | In a 4 × 4 checker upscaled by 64, no block centre is an edge pixel. The block borders are. |

### Not verified

- The gates are not yet applied to GLES, Vulkan, software or export renders. The on-device export row keeps its 8-code block-centre check, and its tolerance is unchanged.
- Lossy budgets are unmeasured for every codec, profile, bitrate and device. A route without a budget is reported as `Unqualified`, not `Unmeasured` (`core/src/render/golden/lossy.rs`, `judge`). The AVC block-centre check stays the only lossy check.
- The new test files were not compiled inside the crate. The scratch builds mount the metric, gate and fixture code but not the compositor. The translucent-over-backdrop test in `golden_frames.rs` uses `compose` and was checked only against the pattern in `color_reference_pipeline.rs`. CI's `cargo test` is the first compile of all of them.
- Clippy has not been run on the new code.
- The export does not carry alpha, so the three transparent golden scenes stay `missing` on the export row. The translucent test covers the flatten step before encoding, not the export path.

## File-based captures

`FRAMEWELL_GOLDEN_CAPTURE_DIR` feeds `cargo test --test golden_frames captured_frames_match_every_reference -- --ignored`. The directory must contain every case under each of `software/preview`, `gles/preview`, `vulkan/preview`, `software/export`, `gles/export`, and `vulkan/export`. Name each file after the stored reference, with the `.rgba` extension. Each file is one top-to-bottom, row-major frame of 8-bit RGBA bytes, with no header. The comparator rejects missing files, incorrect byte counts, and any channel differing by more than one code value.

This comparator still uses one code value. It fits captures from a lossless path. A lossy export capture from a directory fails it. The on-device export row above is the lossy check.

The comparator is `compare_file` in `core/src/render/golden.rs`. It reads the raw bytes with no header and checks the byte count first.

## Host tests

`core/tests/golden_frames.rs` runs on the host. These are the tests that do not need a device.

| Test | What it checks |
|---|---|
| `analytic_expectations_hold_for_every_case` | Case names are unique, and each case passes its probe checks (`check_probes`). |
| `stored_references_match_every_case` | Each case matches its stored reference (`check_stored`). Regeneration is requested through `golden::regenerate_requested()`. |
| `engine_capture_comparator_covers_the_fixture_catalogue` | Each case's pixels pass `compare`, and a capture one byte short is rejected. |
| `export_block_centres_recover_each_reference_pixel` | Upscaling then sampling block centres returns the source, even when block borders are disturbed. |
| `export_rejects_decoded_frames_of_another_size` | A decoded frame of the wrong size is an error. |
| `captured_frames_match_every_reference` (`#[ignore]`) | The file-based captures in the section above. Needs `FRAMEWELL_GOLDEN_CAPTURE_DIR`. |

These tests were not run for the colour branch under the VPS memory limit. See `docs/colour-support.md` §1.

New host test files for the managed colour gates. Each one is listed with what it checks. None was run under `cargo test` in this change.

| File | What it checks |
|---|---|
| `core/tests/color_difference.rs` | All 34 Sharma ΔE00 pairs, CIELAB primaries, PQ neutrals, ΔEITP scaling and the summary statistics. |
| `core/tests/color_managed_gates.rs` | SDR and HDR gates pass a one-code error and reject a BT.601 decode and a large PQ shift. A non-finite sample and mismatched frames are rejected. |
| `core/tests/color_identity_gate.rs` | The 8-bit and 10-bit identity limits, an 8-bit bottleneck fault, a full-range flip, and a non-monotonic ramp. |
| `core/tests/color_420_sdr_fixture.rs` | Frozen 8-bit patterned codes for BT.709 limited, BT.709 full range and BT.601 limited, the primary luma vector 54/182/18, and induced matrix and range faults. |
| `core/tests/color_420_fixture.rs` | The existing 10-bit BT.2020 fixture, plus a PQ/HLG transfer flip on a neutral patch and the HLG 75% signal at about 203 nits. |
| `core/tests/color_lossy_budget.rs` | The 4:2:0 subsampling floor, uniform against edge split, a BT.601 fault caught by the uniform budget, the `Unmeasured` verdict, budget lookup, and 8-bit block-edge classification. |
| `core/tests/golden_frames.rs` | A translucent layer over an opaque backdrop composites to an opaque pixel with the closed-form colour. |
