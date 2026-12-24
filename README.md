# Framewell

A free video editor for Android tablets. Editing, grading, mixing and export run on the device. Licensed under AGPL-3.0 (see `LICENSE`).

## Build

You need JDK 17 or newer, Android SDK platform 37.1, NDK 29.0.14206865 and Rust with the `aarch64-linux-android` target. Set `sdk.dir` in `local.properties`.

```sh
./gradlew :app:assembleDebug
./gradlew :app:assembleRelease :app:lintDebug
(cd core && cargo test && cargo clippy --all-targets -- -D warnings)
```

The APK is arm64 only and needs Android 12 (API 31) or newer. A release build is unsigned unless you add `keystore.properties` with `storeFile`, `storePassword`, `keyAlias` and `keyPassword`.

## Layout

- `core/`: Rust. Project model, editing commands, undo, atomic saves with rolling backups, EDL, OTIO and FCPXML writers, audio effects, keyframes and LUTs.
- `app/`: Kotlin and Jetpack Compose UI, Media3 preview and export.
- `docs/`: the contracts between the core and the app.

Track order is bottom to top: the first video track is the lowest layer.

## Screen sizes

Layout follows width and height in dp, so it does not depend on pixel density.

- At least 1280 dp wide: source and program viewers sit side by side.
- 840 to 1279 dp wide: they share one pane with tabs.
- Narrower than 840 dp, shorter than 520 dp of editor space, or portrait: one panel at a time.

Toolbars show only as many actions as fit, with a lower cap on small screens. The rest are under "More actions".

## Tested

On a Huawei MatePad Mini (MLR-W09, Android 12, 2560x1600), with a debug build:

- Import, insert, split, moving a clip between tracks, titles and single-layer preview at 30 fps.
- H.264 1080p 30 fps export with every frame of a single-layer timeline, and a two-layer composite.
- `.cube` LUT grading in preview, audio-only export, EDL, OTIO and FCPXML export, and the device benchmark.

On an Android 12 arm64 emulator: proxies, damaged-file and moved-source handling, audio effects, recovery after a force stop or a damaged project file, three screen sizes, and the minified release build.

## Not tested

- The release build on the MatePad.
- A two hour session, 4K media, USB card readers and microphone recording.
- Curve grading and ducking on a device.
- Opening the exported timeline files in other editors.

## Known gaps

- With two or more video or image layers, preview uses a simpler engine that shows the top layer at each moment, on HiSilicon devices from the start and elsewhere after a failure or stall. The viewer says so, and export composites every layer.
- A layered export can end a frame or two before the timeline does.
- Blend modes have no effect.
- Slow motion blends frames. It does not do motion-compensated interpolation, which the PRD requires (TL-7).
- Adjustment layers can be inexact in stacked timelines.
- No automatic captions, background removal, tracking or stabilisation.
- Scopes and waveforms read the ungraded source frame.
- A blocked export does not resume by itself.
- Some messages are English only.
