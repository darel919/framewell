# Rendering

Scope: how clip pixels are graded, combined and written in `app/src/main/java/app/framewell/render/`. This page records the working space, the alpha convention and the blend equations for F02 (blend modes and render parity).

Status: partial. The Rust software, OpenGL ES and Vulkan renderers apply the five blend modes. The Media3 paths render Normal only, and the Kotlin UI has no blend-mode control. The outgoing cross-dissolve tail is planned in Rust and built for the Media3 preview and export paths. None of this has been compiled for Android or run on a device in this checkout. The Media3 facts below were checked against the Media3 1.11.2 class files and shaders in the cached AARs.

## Working space

Two paths, chosen by the sequence and the target (`docs/colour-support.md` §3 and §10 give the conventions):

- SDR-only sequence, SDR target: gamma-encoded RGB in [0, 1], composed in the encoded domain. The decoder's transfer function is not removed and there is no linear-light step. This is the Media3 path and the earlier native path.
- PQ or HLG sequence, a sequence with any HDR clip, or an HDR target: linear BT.2020 in float32, composed in Rust (`core/src/color/master/`). Here 1.0 is 1,000 nit for every master (`WORKING_WHITE_NITS` in `core/src/color/transfer_constants.rs`). Diffuse white is 0.1 for an SDR master and 0.203 for a PQ or HLG master. Blend modes take that diffuse white as their reference, and the GLES and Vulkan shaders and the Media3 GLSL strings read the same constants.
- The Media3 SDR clip shader treats its sampled RGB as gamma-encoded Rec.709 and grades those code values directly (`toWorking` is identity). Its HDR shader reads the Media3 linear BT.2020 working image, then `toWorking` converts that sample to PQ or HLG signal code before `grade`; `fromWorking` converts the result back to linear for Media3. The pinned Media3 1.11.2 implementation selects its half-float RGBA pool for `useHdr`. The runtime input texture format, channel precision, and actual output texture format still need device confirmation.
- Native GLES and Software keep their managed composite in linear BT.2020 float32, with 1.0 equal to 1,000 cd/m² for HDR. Their creative grade input is extended-range Rec.709 code derived from that composite. Media3 uses the shared Rec.709 V1 saturation and hue coefficients, but its PQ/HLG grade input is transfer-encoded BT.2020. The coefficient parity is closed; the signal-domain mismatch remains and makes Media3 HDR preview approximate (`docs/known-limits.md` §3).
- HDR delivery and required HDR/SDR output transforms use the Rust mastered path. The Media3 export fallback is limited to 8-bit SDR routes without an HDR contributor or a managed output transform. A Media3 preview is labelled approximate, and a required stage that misses its draw fence remains unavailable or holds export.

## Alpha convention

Media3's compositor is the boundary between two conventions.

| Point in the graph | Alpha convention | Basis |
|---|---|---|
| Decoded video frame | alpha = 1 | Decoder output |
| Still image or gap PNG texture | premultiplied (assumed) | Android bitmaps default to premultiplied, and the upload is raw |
| Clip shader input | un-premultiplied in the shader (`rgb / a`) | `ClipShaderSource.kt` |
| Clip shader output, composited | straight | `opaque = false`, `gl_FragColor = vec4(c, alpha)` |
| Clip shader output, single layer | premultiplied, alpha 1 | `uOpaque` path, colour composited over black |
| Compositor input | straight | `DefaultCompositorGlProgram` calls `glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA)` |
| Compositor accumulation and output | premultiplied (inferred) | Destination colour is weighted by `1 - src.a` and not by destination alpha |
| Composition-level effects | premultiplied | Media3 overlay mix (`getMixColor` in `insert_overlay_fragment_shader_methods.glsl`) treats the background colour as premultiplied |

Rule for new stages: accept frames in the convention the stage receives, and emit the convention its consumer reads.

Known defects in the current code, not fixed here:

1. A title overlay between two composition-level adjustment layers has not been checked for alpha handling.
2. Whether the encoder and the preview surface read alpha below 1 on the final frame as premultiplied has not been verified.

## Stage order inside a clip

1. Source decode (Media3). Retime runs only on export, via `MotionRetimeEffect`.
2. Geometry: position, scale, rotation and crop. Pixels outside the frame or the crop get alpha 0.
3. Chroma key: alpha from chroma distance, then spill suppression.
4. Grade: auto colour lift, gamma and gain first, then the manual lift, gamma and gain, saturation, hue and lightness.
5. Curve, then LUT mixed by intensity.
6. Film grain.
7. Colour and alpha from the transition: fade-from-black multiplies colour, dissolve and wipe multiply alpha. Clip fade and clip opacity multiply alpha last.
8. Per-track adjustment layers above the clip, in the same chain.

The compositor then combines tracks in track order. Composition-level adjustment layers and title overlays run after it.

## Adding a built-in effect

An effect is one module in `core/src/render/effects/`, with one line in `builtin_effects()` (`catalogue.rs`). The module declares its id, parameters and ranges, `in_use` (used by the fallback check) and `pass` (the GPU pass it draws, or none). Passes run in `Shader` enum order, so a new stage must sit at its place in the chain.

The GPU stage is still declared outside the module. Add the `Shader` variant to `ALL` and give it GLSL in `core/src/render/gles/shaders/stages.rs`, bind its uniforms in `core/src/render/gles/android/uniforms.rs`, and add its Vulkan asset in `core/src/render/vulkan/mod.rs` if it samples one. Transform-backed parameters are also read and written by id through `transform_field` (`core/src/render/effects/mod.rs`). The Kotlin inspector section is still written by hand.

## Blend equations

Notation: backdrop colour `Cb`, backdrop alpha `ab`. Source colour `Cs`, source alpha `as` after clip opacity and coverage. Colours are straight and gamma-encoded. The result is straight, as `composite` returns it.

```
ar  = as + ab - as*ab
Cr' = (1 - ab)*as*Cs + (1 - as)*ab*Cb + as*ab*B(Cb, Cs)
Cr  = Cr' / ar          (straight output, when ar > 0)
```

| Mode | `B(Cb, Cs)` |
|---|---|
| normal | `Cs` |
| add | `min(1, Cb + Cs)` |
| multiply | `Cb * Cs` |
| screen | `Cb + Cs - Cb * Cs` |
| overlay | `Cb <= 0.5 ? 2*Cb*Cs : 1 - 2*(1 - Cb)*(1 - Cs)` |

Properties that follow from the formula:

- Normal reduces to premultiplied "over".
- With `ab = 0`, no layer with content beneath, every mode equals Normal. Export's transparent clock sequence has alpha 0, so a single track has nothing to blend with.
- With `as = 0` the backdrop is unchanged. With `ab = 1` the result is `(1 - as)*Cb + as*B`, so opacity mixes linearly between the backdrop and the full mode result.

## Implementation

- `core/src/compositor/blend.rs` implements the equations (`composite`). The software renderer uses it through `core/src/compositor/stack.rs`.
- The OpenGL ES renderer passes the mode index (`blend_index`, `core/src/render/gles/shaders/mod.rs`) as the `mode` uniform to `blend.glsl`. Vulkan uses the same shader table and uniform block (`core/src/render/vulkan/mod.rs`).
- The renderer probe compares all five modes with the software renderer (`core/src/render/probe/exercise.rs`). It has not run on a device.
- The Kotlin inspector offers no blend-mode control, and the Media3 paths render Normal only.

## Preview and export parity

Preview (`playback/CompositionPreviewEngine.kt`) and export (`export/TimelineRenderer.kt`) both build their composition with `CompositionFactory.build`. Sequence layout, effect order, output size and timing come from the same code. Export adds `ExportPreviewEffect`, which passes frames through unchanged and also draws a side preview.

## Path status

| Path | Graph | Blend modes | Outgoing dissolve tail | Notes |
|---|---|---|---|---|
| Export, with a video track | `MultipleInputVideoGraph` with `DefaultVideoCompositor` | Normal only | Yes, a tail sequence | The clock sequence is added whenever an export frame rate is set, so the composition always has two or more inputs |
| Preview, layered (two or more picture tracks, or any cross-dissolve tail) | `MultipleInputVideoGraph`, set in `CompositionPreviewEngine` | Normal only | Yes, a tail sequence | Not used when `SurfaceDecoderQuirk` forces the fallback engine |
| Preview, single track, no cross-dissolve tail | `SingleInputVideoGraph`, the `CompositionPlayer` default | Nothing beneath, so Normal | Not needed | A project with a tail takes the layered row |
| Preview fallback (ExoPlayer) | None, top layer only | Not rendered | Not rendered | Clips play without grade, effects, adjustments or transitions. Only titles are drawn, over black (`playback/FallbackPlaylist.kt`) |

Native renderers are not in this table. Auto picks Vulkan, then OpenGL ES, then Software (`core/src/render/renderer.rs`). Per-route status is in `docs/colour-support.md` §2.

## Why the Media3 paths do not render blend modes

- `DefaultVideoCompositor` is `final`. It blends each input with the fixed GL function listed above. `OverlaySettings` offers alpha scale, anchors, scale, rotation and an HDR luminance multiplier. There is no per-input blend mode.
- `MultipleInputVideoGraph` creates its `DefaultVideoCompositor` inside `initialize()`. Callers cannot supply a compositor.
- Preview can supply a graph through `CompositionPlayer.Builder.setVideoGraphFactory(VideoGraph.Factory)`. The only caller is `playback/CompositionPreviewEngine.kt`.
- Export cannot supply a graph. `VideoSampleExporter` chooses between `MultipleInputVideoGraph.Factory` and `SingleInputVideoGraph.Factory` itself, and `Composition.Builder` has no graph setter.
- Transformer's other multi-input route is `PacketConsumerVideoSampleExporter`. It takes a `RenderingPacketConsumer` and a `HardwareBufferJniWrapper`, which needs native EGL and AHardwareBuffer calls.

## Outgoing cross dissolve

`crossDissolve` on a clip's incoming edge ramps that clip's alpha (`ClipShaderSource.kt`, mode 2). The clips on one track are sequential, so the previous clip has ended when the ramp starts. To show it underneath, the Media3 paths add a video-only tail sequence to the track.

- The rule is shared with the Rust renderers: `reference/timeline/dissolve.rs` (`dissolve_end_us`, `outgoing_of`). The incoming clip needs a `crossDissolve` `transitionIn`. The outgoing clip is the non-adjustment clip on the same track that ends where the incoming clip starts. Both must play as picture (media that carries video, or a generator). Titles and adjustment layers produce no tail.
- The tail covers the incoming clip's start up to the transition duration, cut at the incoming clip's end. `playback/dissolve.rs` plans it and the `dissolveTail` op returns it as pieces that fill the whole render window: transparent gaps, footage of the outgoing clip, generator frames, or a held frame.
- Footage keeps playing while the outgoing source has frames left. The boundary is found by bisecting `source_time` against the last source frame (`duration - 1`). From there the last frame is held, as `covers_at` does in the software renderer. A live piece or a hold shorter than one sequence frame is merged into its neighbour, so the switch point can move by up to one frame.
- A still image outgoing clip never runs out, so it is one footage piece.
- Interactive held frames use the source PTS and retain a labelled preview approximation when only SDR precision is available. Native Software export selects a high-precision source decode at the mapped held-frame PTS rather than carrying a Media3 frame; a missing or unsupported decode holds the export. Host coverage checks reversed PQ output at a planned chunk resume with a synthetic decoder and restored ledger. Android decoder precision and colour measurements remain unverified (P0-G M10).
- The tail sequence sits directly below its track's sequence, because `DefaultCompositorGlProgram.drawFrame` draws the list from the last frame to the first, which makes the first sequence the top layer. It has no audio, so the audio mix is unchanged.
- Tail items take the outgoing clip's visual effects and the adjustment layers beneath them, at the same timeline times. The outgoing clip's own fade-out and `transitionOut` are evaluated past its end, so they are fully applied: the tail is invisible, or black for a fade-from-black out. The Rust renderers do the same.
- Any tail makes the composition composited (`opaque` is false), so the incoming alpha ramp blends over the tail instead of over black.
- `playback/engine.rs` `needs_layering` is true when any picture track has a tail, whatever the render window. A track with a tail always gets a tail sequence, filled with gaps when the window misses the dissolve, so the preview graph choice and the sequence count agree.
- The fallback preview engine still draws no transitions.

## Preview decode (software, OpenGL ES and Vulkan)

Preview pictures come from the engine, not from `MediaMetadataRetriever`. `render/sources/` holds one `Sources` set per preview (a handle from `NativeCore.openSources`). It keeps one stream per source location for as long as that source is in the frame, and drops a stream the first frame it is not used.

- A video source is an NDK `MediaCodec` decoder (`media/ndk/video.rs`) that stays open between frames. Playback reads forward through it without a seek. It seeks, with a codec flush, when the requested time is earlier than a picture it already passed, or more than one second past the last decoded one. A seek restarts at the previous sync sample and drops pictures until the requested frame, so a seek lands on the exact frame.
- The decoder keeps at most three decoded pictures. After each frame it fills the queue without waiting, so the hardware decodes the next pictures while the renderer works.
- A still image is decoded once by `playback/PreviewFiles.kt` (`BitmapFactory`, a Java-only API) and reused while it stays in the frame. `PreviewFiles.open` hands the engine a file descriptor. The media extractor duplicates it, so Kotlin closes its copy on the next open or on release.
- `releaseSources` drops every decoder and is called on unload and on memory pressure. `closeSources` ends the set.
- Software preview frames stay in Rust-owned reusable buffers while the editor or Program output holds a frame handle. The first `width × height` words are 8-bit Rec.709 SDR ARGB; an HDR request reserves a five-word header followed by packed 10-bit RGB plus 2-bit alpha words in BT.2020 with PQ or HLG transfer when that output is available. Surface upload premultiplies the SDR RGB code values by alpha and makes them opaque in an RGBA8 staging buffer.
- Each CPU copy of a picture is logged by `trace::cpu_copy` under the logcat tag `FramewellTrace`: `decoder-output` (codec buffer to memory), `picture-to-argb` (YUV to ARGB), `still-decode`, `still-reuse`, `gpu-upload` (ARGB pixels to the renderer) and `software-composite`.
- The pictures still reach the renderers as ARGB pixels. Handing the codec output to the GPU as an `AHardwareBuffer` without those copies needs a texture input in the OpenGL ES and Vulkan renderers, which is not built. Until then the `gpu-upload` and `picture-to-argb` lines appear for every video frame.
- Not run on a device. The 100-seek frame-counter check and the trace review are still open.

## Preview audio and clock (software, OpenGL ES and Vulkan)

Sound and the clock for these previews come from `playback/transport/`, not from a Media3 player. The same `audio/mixdown/` mixer feeds native export and preview.

- `Transport` mixes the active sequence from the playhead to the end. Per clip it applies gain, pan, fades, clip effects and track effects, decoded sequentially through `media/ndk/pcm.rs`. A worker thread fills a 400 ms ring buffer. The AAudio data callback (`media/ndk/audio_out.rs`, power-saving mode, 48 kHz float stereo) only copies from the ring.
- The audio stream is the master clock. The position is the frames the callback consumed, minus the frames still queued in the device, which `AAudioStream_getTimestamp` reports. The viewer polls it every 33 ms and the picture follows. A stalled mixer holds the picture, and an unplugged output pauses at the same position.
- The stream ends at the project end. `play` at the end restarts from zero. A `seek` within 40 ms of the running position is ignored, so the option change at play and pause does not restart sound.
- Play, pause and seek never wait for decoders. `open` resolves one file descriptor per audible source on the JNI thread. Decoders open on the worker thread.
- Audio focus is a Java-only API, so `playback/AudioFocus.kt` requests and abandons it. The loss rule is `pauses_on_focus_change`, a Rust op.
- Rust decides the route per project (`engineMixesAudio`, `audio::mixdown::engine_mixes_all`). Speed changes, speed keyframes and ducking are mixed by the engine. A clip with a speed that is not finite and positive keeps the Media3 audio-only player. No project plays without sound. A mix or decode failure raises the renderer failure dialog.
- Not run on a device. Sync of a flash and a tone at 5 s, the 10-run play and pause log, and the audio-focus cases are still open.

## Work still required for the Media3 blend path (outside `render/`)

1. A `VideoGraph.Factory` that composites with a blend program. It reads the accumulated backdrop from a ping-pong pair of framebuffer textures, applies the equations above in premultiplied form, and releases its GL objects on cancel and on error.
2. Inject that factory into preview at `playback/CompositionPreviewEngine.kt`.
3. For export, choose one: a Transformer hook that accepts a graph factory (none exists in 1.11.2), the hardware-buffer exporter with native helpers, or an export path in `export/` that renders frames without Transformer.
4. Golden tests for each mode at 0%, 50% and 100% opacity over a known backdrop, checked against the equations with a declared 8-bit tolerance. Preview and export are compared on the same frames.
5. Device run of the outgoing dissolve: a clip with handles, a clip cut at the end of its source, a still, a generator and a speed-keyed clip, in preview and export. A preview and export pair on the same frames is also needed.

## Verification status

- Checked: Media3 1.11.2 class signatures with `javap` (common, effect and transformer), the blend arguments of `DefaultCompositorGlProgram`, the Media3 overlay shader source, and the repository's shader and composition code.
- Checked by reading in the colour pass: `core/src/compositor/blend.rs` against the equations above, and the mode wiring for OpenGL ES and Vulkan.
- Not run: Gradle build, Cargo tests (the build machine's memory limit), unit tests, golden tests, GL and Vulkan execution, and device runs.
