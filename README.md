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

## Screen layout

The timeline stays on screen in both orientations. A project shows two panes at most: the editor and one side panel for Media, Inspector, Keyframes, Color, Audio, Captions or Effects. Below 600 dp wide, the panel replaces the viewer and the timeline stays. There is no bottom bar. Hold the round button at the bottom right, drag sideways to Edit, Color, Audio, Captions or Effects, and release.

On wide screens the Source Monitor (media, with In and Out marks) sits left of the Program Monitor (timeline); narrower screens switch between them. Theatre mode shows the Program Monitor full screen. Video tracks can be locked or hidden; audio tracks can be locked, soloed or disabled. A video file with sound lands as linked video and audio clips that can be unlinked. Keyframes have one row per property with a stopwatch, a draggable lane and an easing graph. Clips on video tracks take fade in and fade out transitions.

Themes: follow system, light and OLED dark. The screen stays on during playback and export, and for 10 minutes after the last touch; then the system timeout applies.

## Export

Every export counts the frames in the finished video and saves nothing if one is missing. You can set the video bitrate and watch the frames as they render.

## Slow motion

Clips slowed down with smoothing on get motion-compensated in-between frames, estimated on the GPU by block matching. This runs during export only, because it cannot keep up with playback; the preview shows source frames. Expect artifacts where one object covers or uncovers another, and on fine repeating patterns.

## Film grain

Grain is built from a random-disc (Boolean) model of film emulsion, after Newson, Delon and Galerne (https://www.ipol.im/pub/art/2017/192/article_lr.pdf), generated in the Rust core and redrawn on every frame. It is strongest in the midtones and fades out toward black, white and pure colours. It works on media clips and adjustment layers.

## Tested

On a Huawei MatePad Mini (MLR-W09, Android 12, 2560x1600), with a debug build:

- Import, insert, split, moving a clip between tracks, preview at 30 fps, both themes, portrait and landscape.
- Frame-exact H.264 1080p exports at 30 and 60 fps, including layered timelines. Burnt-in frame numbers matched the source.
- Film grain, LUT and LUT intensity, adjustment layer opacity, keyframed opacity, caption drag and corner resize.
- Motion-compensated slow motion, fades, linked audio and video, audio solo, bins, source In and Out marks, relinking and theatre mode.
- Audio-only export, EDL, OTIO and FCPXML export, and the device benchmark.

On an Android 12 arm64 emulator, before the layout redesign: proxies, damaged-file and moved-source handling, audio effects, recovery after a force stop, and the minified release build.

## Not tested

- The release build on the MatePad (it builds, but was not installed there).
- A two hour session, 4K or HDR export, USB card readers and microphone recording.
- Curve grading and ducking on a device.
- Opening the exported timeline files in other editors.

## Known gaps

- On HiSilicon devices, preview of two or more video layers shows only the top layer at each moment. The viewer says so. Export composites every layer.
- A clip imported from a file whose audio is longer than its video holds the last frame for the difference.
- Blend modes have no effect.
- No model-based frame interpolation (PRD TL-8).
- Keyframes have no hold easing, and the keyframe lanes do not zoom.
- Fade transitions on a clip with sound fade its audio too. There are no other transition types.
- No automatic captions, background removal, tracking or stabilisation.
- Scopes and waveforms read the ungraded source frame.
- A blocked export does not resume by itself.
- Some messages are English only.
