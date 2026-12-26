# Golden frame captures

The stored golden cases are 4 by 4 compositor frames in `core/tests/golden/`, not exportable projects. Each has a one-code-value tolerance, the existing compositor tolerance.

## Android diagnostics: preview and export rows

The diagnostics screen runs `core/src/render/golden/report.rs` and prints one row per scene and backend:

- GLES and Vulkan rows render the scene on the device and compare it with the stored reference at one code value.
- Export rows encode the scene with the engine's export path, decode the file back, and compare it. The rest of this document covers them.

### Export row

`core/src/render/golden/export.rs` runs these steps for each scene:

1. Render the scene with the software compositor, the same renderer the stored references come from.
2. Encode one frame with the first hardware encoder that MediaCodec reports for `video/avc` and that accepts NV12 or I420 input. The encode uses the export path (`core/src/media/ndk/encode.rs`) at 8 Mbit/s, 30 fps, BT.709 limited range. The temp file is `golden-export-<scene>.mp4` in the app cache directory.
3. Decode the MP4 with the NDK decoder (`core/src/media/ndk/video.rs`) and read back RGBA.
4. Compare with the expected output below at 8 code values per channel.
5. Delete the temp file. A failed delete is reported as a failure.

Each row has one of three states:

- `pass`: the decoded frame is within tolerance.
- `fail`: encode or decode returned an error, the decoded size differs, or a channel is outside tolerance. The row gives the reason.
- `missing`: the export cannot be checked. Three scenes are missing because their stored output has transparent pixels, and H.264 keeps no alpha: `transition_cross_dissolve_midpoint`, `transition_wipe_midpoint` and `transition_out_wipe_midpoint`. A device with no hardware H.264 encoder that accepts NV12 or I420 input is also missing.

### Expected output: 4:2:0 model

The export is 4:2:0, so each 2 by 2 block shares one chroma value. Comparing the decoded frame with the stored reference directly would need a tolerance of at least 122 codes (`chroma_key_green`), because the ramp, checker and key scenes have chroma detail at pixel scale. A tolerance that large would hide real colour errors.

Instead, the expected value is the stored reference after the same BT.709 limited-range step: luma per pixel, chroma averaged over each 2 by 2 block, and nearest-neighbour upsampling. `core/src/render/golden/yuv420.rs` implements this model in floating point. It does not call `core/src/media/ndk/yuv.rs`, so a matrix or range error in the engine's YUV path shows up as a mismatch.

### Tolerance: 8 code values

The tolerance has two parts. The first is measured. A scratch harness outside the repo copied the arithmetic of `yuv.rs` and ran it on the 18 opaque stored references, with no codec:

- Rounding of the 8-bit YUV planes and the RGB output: at most 2 code values.

The second is not measured:

- Allowance for H.264 quantisation: 6 code values. This is a judgement, not a measurement, and it was not checked on a device.

The tolerance still catches the common colour mismatches. A full-range decode instead of limited range moves more than 8 codes on 13 of the 18 opaque scenes, reaching 20. A BT.601 decode instead of BT.709 moves more than 8 codes on 9 of them, reaching 24.

Calibrate the H.264 allowance on a device before treating a `fail` as a regression. If the flat scenes show codec error above 6 codes, change the constant `TOLERANCE` in `export.rs` and record the device result here.

### Limits

- Not run on a device. No Gradle build or device run was made for the export row. The Rust export code was not compiled for Android in this change; CI's Gradle job is the first compile check.
- The export row renders with the software compositor. It does not cover the GLES surface export or the Vulkan picture export.
- A 4 by 4 frame may be rejected by the encoder or decoder. The row then fails with the reason.
- Alpha is not exported. What an export shows for transparent pixels, compositing over black or not, is not defined by the golden references. This is open.

## File-based captures

`FRAMEWELL_GOLDEN_CAPTURE_DIR` feeds `cargo test --test golden_frames captured_frames_match_every_reference -- --ignored`. The directory must contain every case under each of `software/preview`, `gles/preview`, `vulkan/preview`, `software/export`, `gles/export`, and `vulkan/export`. Name each file after the stored reference, with the `.rgba` extension. Each file is one top-to-bottom, row-major frame of 8-bit RGBA bytes, with no header. The comparator rejects missing files, incorrect byte counts, and any channel differing by more than one code value.

This comparator still uses one code value. It fits captures from a lossless path. A lossy export capture from a directory fails it. The on-device export row above is the lossy check.
