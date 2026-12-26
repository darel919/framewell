# Licence check: declared dependencies

Date: 2026-12-25. Baseline: `HEAD` 5b3c980 on `feature/professional-nle-v2`. The dependency declarations match `HEAD` (no uncommitted change to the files below).

Files read:

- `app/build.gradle.kts` (Gradle libraries and the Rust build)
- `build.gradle.kts` (plugin versions)
- `gradle/libs.versions.toml` (version catalog, one entry: junit)
- `gradle/wrapper/gradle-wrapper.properties` (Gradle version)
- `core/Cargo.toml` (4 direct crates) and `core/Cargo.lock` (39 packages: the project crate plus 38 external)

Where licences were read:

- Gradle: the `<licenses>` block of each POM in the local Gradle cache (`~/.gradle/caches/modules-2`). Versions are the ones present in that cache.
- Cargo: the `license` field of each crate's `Cargo.toml` in `~/.cargo/registry/src`.

Not run: Gradle, cargo, cargo-deny, cargo-license. No installs and no network access.

## Summary

- Every declared Gradle library and plugin is Apache-2.0 except junit 4.13.2, which is EPL-1.0. junit is test-only and is not in the APK.
- 26 of the 38 external Cargo packages were read. All are MIT, Apache-2.0, dual MIT/Apache-2.0, Unlicense, or Unicode-3.0. These fit distribution with notices kept.
- 12 Cargo packages are unverified because their sources are not on this machine. All 12 are Windows-only: they are reached only through `cfg(windows)` dependencies, so the Android build does not compile them.
- No third-party notices file was found in the repo, and no in-app licence screen was found in the app sources. Apache-2.0 and MIT require their notices to travel with the distribution, so one is needed before release.

## Flags

| # | Item | Licence | Why flagged | Action |
|---|---|---|---|---|
| 1 | `junit:junit` 4.13.2 (`gradle/libs.versions.toml:2,5`; `app/build.gradle.kts:100`) | EPL-1.0 | Not in the Apache-2.0, MIT, BSD or LGPL set | Test scope only (`testImplementation`). Not in the APK. No action unless it is ever shipped. |
| 2 | 12 Windows-only Cargo packages (list in section 3) | unverified | Licence text not readable locally | Not compiled for `aarch64-linux-android`. Read their licences from the crate sources once they are fetched, or from `cargo metadata`, with approval for the download. |
| 3 | Project licence: AGPL-3.0-only (`LICENSE`; `README.md:3`; `core/Cargo.toml:5`) | AGPL-3.0-only | Not a dependency. Listed because CT-RC-4 requires a reviewed licence statement before release | Review the statement before release. The dependencies here are permissive, so they can ship in an AGPL-3.0 distribution under the usual reading. This table is not legal advice and does not replace a licence review. |
| 4 | Unicode-3.0 (`unicode-ident` 1.0.27) and Unlicense (`memchr`, `same-file`, `walkdir`) | Permissive, outside the four named families | Not flagged as incompatible. Listed so the notices file covers them | Include in the notices file. |
| 5 | Media3 1.11.2 licence text | Apache-2.0 per each POM | The PRD's open question 4 asks for the licence text to be read. Not read in this pass | Read the Apache-2.0 text from the Media3 release before release. |

## Items this check does not cover

These are open items from CT-RC-4. They need documents or decisions, not local metadata.

- Codec patent pool terms for an app that exposes encode (PRD open question 5). Not checked.
- AV1 royalty status (PRD section 11.3). Not checked. The app offers an AV1 preset when a hardware AV1 encoder is found (`app/src/main/java/app/framewell/export/ExportPresets.kt:65`, `app/src/main/java/app/framewell/export/EncoderCatalog.kt:9`).
- Huawei SDK terms (CT-7.2). No Huawei library is declared in the files checked. CT-7.2 applies before any is added. `docs/decisions.md:136` records the same requirement.
- Transitive Gradle dependencies. Gradle was not run, so the resolved graph was not produced. The local cache holds 361 POMs, including artifacts this repo does not declare (for example `org.tensorflow`, `org.bouncycastle`, `com.google.crypto.tink`). They are not counted here. To close this, run a Gradle dependency report on a machine with the Android SDK and repeat this check.
- Build tools (not dependencies, not shipped in the APK): Gradle 9.9.4 is Apache-2.0 (distribution `LICENSE` read). The Android NDK 29.0.14206865 and the Rust toolchain were not read.
- `app/build.gradle.kts:26` names `androidx.test.runner.AndroidJUnitRunner`, but no androidTest dependency is declared. No instrumented test runs from this build file.

## 1. Gradle: declared libraries and plugins

| Artifact | Version | Declared at | In APK | Licence (POM) | Result |
|---|---|---|---|---|---|
| androidx.compose:compose-bom | 2026.12.00 | `app/build.gradle.kts:82` | sets versions | Apache-2.0 | OK |
| androidx.compose.ui:ui | 1.13.1 (BOM) | `:83` | yes | Apache-2.0 | OK |
| androidx.compose.material3:material3 | 1.5.0 (BOM) | `:84` | yes | Apache-2.0 | OK |
| androidx.compose.material:material-icons-extended | 1.7.8 (BOM) | `:85` | yes | Apache-2.0 | OK |
| androidx.activity:activity-compose | 1.13.1 | `:86` | yes | Apache-2.0 | OK |
| androidx.core:core-ktx | 1.20.0 | `:87` | yes | Apache-2.0 | OK |
| androidx.lifecycle:lifecycle-runtime-compose | 2.11.1 | `:88` | yes | Apache-2.0 | OK |
| androidx.lifecycle:lifecycle-viewmodel-compose | 2.11.1 | `:89` | yes | Apache-2.0 | OK |
| androidx.documentfile:documentfile | 1.1.0 | `:90` | yes | Apache-2.0 | OK |
| androidx.media3: media3-common, -exoplayer, -transformer, -effect, -ui, -muxer | 1.11.2 | `:91` to `:96` | yes | Apache-2.0 (each POM) | OK (licence text: flag 5) |
| org.jetbrains.kotlinx:kotlinx-serialization-json | 1.9.0 | `:97` | yes | Apache-2.0 | OK |
| org.jetbrains.kotlinx:kotlinx-coroutines-android | 1.10.2 | `:98` | yes | Apache-2.0 | OK |
| junit:junit | 4.13.2 | `gradle/libs.versions.toml:5`; `app/build.gradle.kts:100` | no (test only) | EPL-1.0 | FLAG 1 |

Build plugins and tools (not in the APK):

| Plugin or tool | Version | Declared at | Licence | Result |
|---|---|---|---|---|
| com.android.application (com.android.tools.build:gradle) | 9.5.3 | `build.gradle.kts:3` | Apache-2.0 | OK |
| org.jetbrains.kotlin.plugin.compose | 2.5.0 | `build.gradle.kts:4` | Apache-2.0 | OK |
| org.jetbrains.kotlin.plugin.serialization | 2.5.0 | `build.gradle.kts:5` | Apache-2.0 | OK |
| Gradle wrapper | 9.9.4 | `gradle/wrapper/gradle-wrapper.properties` | Apache-2.0 (distribution `LICENSE`) | OK |

## 2. Cargo: `core/Cargo.lock` (38 external packages)

Direct means listed in `core/Cargo.toml`. Indirect means pulled in by another crate. "Proc macro" marks compile-time crates that do not ship in the library.

| Crate | Version | Role | Licence (crate `Cargo.toml`) | Result |
|---|---|---|---|---|
| bytes | 1.12.2 | Indirect | MIT | OK |
| cesu8 | 1.1.0 | Indirect | Apache-2.0/MIT | OK |
| cfg-if | 1.0.5 | Indirect | MIT OR Apache-2.0 | OK |
| combine | 4.6.10 | Indirect | MIT | OK |
| crc32fast | 1.5.6 | Direct | MIT OR Apache-2.0 | OK |
| itoa | 1.0.19 | Indirect | MIT OR Apache-2.0 | OK |
| jni | 0.21.1 | Direct | MIT/Apache-2.0 | OK |
| jni-sys | 0.3.1 | Indirect | MIT OR Apache-2.0 | OK |
| jni-sys | 0.4.1 | Indirect | MIT OR Apache-2.0 | OK |
| jni-sys-macros | 0.4.1 | Indirect, proc macro | MIT OR Apache-2.0 | OK |
| log | 0.4.35 | Indirect | MIT OR Apache-2.0 | OK |
| memchr | 2.8.4 | Indirect | Unlicense OR MIT | OK (MIT option) |
| proc-macro2 | 1.0.107 | Indirect, build time | MIT OR Apache-2.0 | OK |
| quote | 1.0.47 | Indirect, build time | MIT OR Apache-2.0 | OK |
| same-file | 1.0.6 | Indirect, Windows path | Unlicense/MIT | OK |
| serde | 1.0.230 | Direct | MIT OR Apache-2.0 | OK |
| serde_core | 1.0.230 | Indirect | MIT OR Apache-2.0 | OK |
| serde_derive | 1.0.230 | Indirect, proc macro | MIT OR Apache-2.0 | OK |
| serde_json | 1.0.157 | Direct | MIT OR Apache-2.0 | OK |
| syn | 2.0.119 | Indirect, build time | MIT OR Apache-2.0 | OK |
| syn | 3.0.10 | Indirect, build time | MIT OR Apache-2.0 | OK |
| thiserror | 1.0.69 | Indirect | MIT OR Apache-2.0 | OK |
| thiserror-impl | 1.0.69 | Indirect, proc macro | MIT OR Apache-2.0 | OK |
| unicode-ident | 1.0.27 | Indirect, build time | (MIT OR Apache-2.0) AND Unicode-3.0 | OK (flag 4) |
| walkdir | 2.5.1 | Indirect, Windows path | Unlicense/MIT | OK |
| zmij | 1.0.23 | Indirect | MIT | OK |

The project crate `framewell-core` 0.1.0 is AGPL-3.0-only (flag 3).

## 3. Cargo: unverified (12 packages, not on this machine)

All 12 are reached only through `cfg(windows)` dependencies: `winapi-util` is gated in `walkdir` and `same-file`, and `windows-sys` 0.45.0 is gated in `jni`. The Android target does not compile them.

| Crate | Version | Result |
|---|---|---|
| winapi-util | 0.1.11 | unverified |
| windows-link | 0.2.1 | unverified |
| windows-sys | 0.45.0 | unverified |
| windows-sys | 0.61.2 | unverified |
| windows-targets | 0.42.2 | unverified |
| windows_aarch64_gnullvm | 0.42.2 | unverified |
| windows_aarch64_msvc | 0.42.2 | unverified |
| windows_i686_gnu | 0.42.2 | unverified |
| windows_i686_msvc | 0.42.2 | unverified |
| windows_x86_64_gnu | 0.42.2 | unverified |
| windows_x86_64_gnullvm | 0.42.2 | unverified |
| windows_x86_64_msvc | 0.42.2 | unverified |

## 4. Next steps for this check

1. Add a third-party notices file that lists the Gradle and Cargo licences above, and ship it with the APK or the release assets.
2. Resolve flags 2 and 5, and the open items in the section above.
3. Run a Gradle dependency report and a `cargo metadata` licence read on a machine with the SDK and network access, then update this file.
