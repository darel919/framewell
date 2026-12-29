# Third-party notices

Everything third party that Framewell uses, and its licence. Updated 2026-12-28. This file is not yet shipped with the APK or the release assets.

## Native libraries and models

| Component | Version or revision | Licence | How it reaches the device |
|---|---|---|---|
| Huawei CANN Kit (HiAI DDK): `libhiai.so`, `libhiai_ir.so`, `libhiai_model_compatible.so` | 6.0.1.0 | Proprietary. Huawei Developers Service Agreement and HiAI service agreement. Its bundled open-source notice is in the DDK package | In the APK. See `docs/huawei-npu-route.md` |
| LLVM libc++ (`libc++_shared.so`) | From Android NDK 29.0.14206865 | Apache-2.0 with LLVM exception | In the APK |
| MediaPipe Selfie Segmenter (TFLite, float16) | version 1 | Apache-2.0 | Downloaded by the app after consent |
| MediaPipe Selfie Segmenter (ONNX, `onnx-community/mediapipe_selfie_segmentation`), converted to `selfie.om` | `be49485c8e027524be38591817fc5cd31bd9d00e` | Apache-2.0 | In the APK |
| Whisper tiny (TFLite, `litert-community/whisper-tiny`) | `9d0bc311c487b282cd37dc846a0a75624e0bcd74` | Apache-2.0 per the model repository; model by OpenAI (MIT) | Downloaded by the app after consent |
| Whisper tiny encoder (ONNX, `onnx-community/whisper-tiny`), converted to `whisper-encoder.om` | `ff4177021cc41f7db950912b73ea4fdf7d01d8e7` | OpenAI Whisper (MIT); the conversion repository states no licence | In the APK |

The Huawei converter (`DDK-tools` 6.0.1.0, proprietary) runs only at build time.

- **Verified** means the licence was read again on 2026-12-25 from a local file: the POM in the Gradle cache, or the `license` field in the crate's `Cargo.toml` under `~/.cargo/registry`.
- **Unverified** means the licence was not read in this pass. Check these before release.

Licence names follow each source file.

## 1. Gradle libraries in the APK

| Artifact | Version | Licence | Status |
|---|---|---|---|
| androidx.compose:compose-bom | 2026.12.00 | Apache License 2.0 | Verified |
| androidx.compose.ui:ui | 1.13.1 | Apache License 2.0 | Verified |
| androidx.compose.material3:material3 | 1.5.0 | Apache License 2.0 | Verified |
| androidx.compose.material:material-icons-extended | 1.7.8 | Apache License 2.0 | Verified |
| androidx.activity:activity-compose | 1.13.1 | Apache License 2.0 | Verified |
| androidx.core:core-ktx | 1.20.0 | Apache License 2.0 | Verified |
| androidx.lifecycle:lifecycle-runtime-compose | 2.11.1 | Apache License 2.0 | Verified |
| androidx.lifecycle:lifecycle-viewmodel-compose | 2.11.1 | Apache License 2.0 | Verified |
| androidx.documentfile:documentfile | 1.1.0 | Apache License 2.0 | Verified |
| androidx.media3: common, exoplayer, transformer, effect, ui, muxer | 1.11.2 | Apache License 2.0 | Verified (POM). Licence text unverified |
| org.jetbrains.kotlinx:kotlinx-serialization-json | 1.9.0 | Apache-2.0 | Verified |
| org.jetbrains.kotlinx:kotlinx-coroutines-android | 1.10.2 | Apache-2.0 | Verified |
| com.google.ai.edge.litert: litert, litert-api, litert-gpu | 2.5.0 | Apache License 2.0 | Verified (POM) |

## 2. Gradle libraries and tools not in the APK

| Artifact | Version | Licence | Status |
|---|---|---|---|
| junit:junit (test scope only) | 4.13.2 | Eclipse Public License 1.0 | Verified. Not in the APK |
| com.android.tools.build:gradle (build tool) | 9.5.3 | Apache License 2.0 | Verified |
| org.jetbrains.kotlin.plugin.compose (build tool) | 2.5.0 | Apache-2.0 | Verified |

## 3. Cargo crates in `core/Cargo.lock`

Source: `license` field of each crate's `Cargo.toml`. "Build-time" marks proc-macro and build-script crates.

| Crate | Version | Licence | Role |
|---|---|---|---|
| bytes | 1.12.2 | MIT | Indirect |
| cesu8 | 1.1.0 | Apache-2.0/MIT | Indirect |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | Indirect |
| combine | 4.6.10 | MIT | Indirect |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 | Indirect |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | Indirect |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | Indirect |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | Direct |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | Indirect |
| digest | 0.11.3 | MIT OR Apache-2.0 | Indirect |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 | Indirect |
| itoa | 1.0.19 | MIT OR Apache-2.0 | Indirect |
| jni | 0.21.1 | MIT/Apache-2.0 | Direct |
| jni-sys | 0.3.1 | MIT OR Apache-2.0 | Indirect |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | Indirect |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | Indirect, build-time |
| libc | 0.2.192 | MIT OR Apache-2.0 | Indirect |
| log | 0.4.35 | MIT OR Apache-2.0 | Indirect |
| memchr | 2.8.4 | Unlicense OR MIT | Indirect (MIT option used) |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | Indirect, build-time |
| quote | 1.0.47 | MIT OR Apache-2.0 | Indirect, build-time |
| regex-lite | 0.1.9 | MIT OR Apache-2.0 | Direct |
| same-file | 1.0.6 | Unlicense/MIT | Indirect |
| serde | 1.0.230 | MIT OR Apache-2.0 | Direct |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | Indirect |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | Indirect, build-time |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | Direct |
| [serde_ignored](https://crates.io/crates/serde_ignored/0.1.14) | 0.1.14 | MIT OR Apache-2.0 | Direct; rejects ignored fields when reading persisted project records |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | Direct |
| syn | 2.0.119 | MIT OR Apache-2.0 | Indirect, build-time |
| syn | 3.0.10 | MIT OR Apache-2.0 | Indirect, build-time |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | Indirect |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | Indirect, build-time |
| typenum | 1.20.1 | MIT OR Apache-2.0 | Indirect |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | Indirect, build-time |
| walkdir | 2.5.1 | Unlicense/MIT | Indirect |
| zmij | 1.0.23 | MIT | Indirect |

## 4. Unverified

| Item | Why unverified | Action before release |
|---|---|---|
| 12 Windows-only Cargo crates: winapi-util 0.1.11, windows-link 0.2.1, windows-sys 0.45.0 and 0.61.2, windows-targets 0.42.2, windows_aarch64_gnullvm, windows_aarch64_msvc, windows_i686_gnu, windows_i686_msvc, windows_x86_64_gnu, windows_x86_64_gnullvm, windows_x86_64_msvc (all 0.42.2) | Sources are not on this machine. Reached only through `cfg(windows)`, so the Android build does not compile them | Read the licences from the crate sources or `cargo metadata` |
| Media3 1.11.2 licence text | Only the POM licence name was read | Read the Apache-2.0 text from the Media3 release |
| Transitive Gradle dependencies | Gradle was not run. The cache holds more POMs than the declared set | Run a Gradle dependency report and repeat the check |
| Kotlin serialization plugin 2.5.0 and Gradle wrapper 9.9.4 | Listed in `licence-check.md`, not re-read in this pass | Re-read the POM or distribution `LICENSE` |
| Android NDK 29.0.14206865 and Rust toolchain | Build tools, not read. The NDK's libc++ is listed above | Read the NDK and Rust standard library notices before release |

## 5. Not third-party licences, still open

- Codec patent pool terms and AV1 royalty status are not checked (PRD section 11.3 and open question 5).
- The project itself is AGPL-3.0-only. Its licence statement needs review before release.
