# Golden frame captures

The stored golden cases are 21 scenes. Each is a 4 by 4 software-compositor frame in `core/tests/golden/*.txt`, with a tolerance of 1 code value recorded in the file header. They are not exportable projects. Scene sources are in `core/src/render/golden/scenes/`. Of the 21, 18 are opaque and 3 contain transparent pixels.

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
- No patterned lossy fixture covers the colour cases in PRD §7.2 (edges, chroma siting, 10-bit, range and matrix). The repo has no BT.601, BT.709, PQ or HLG flip detector. The 601 and 709 numbers in "Tolerance" came from a scratch harness outside the repo.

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
