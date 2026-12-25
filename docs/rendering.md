# Rendering

Scope: how clip pixels are graded, combined and written in `app/src/main/java/app/framewell/render/`. This page records the working space, the alpha convention and the blend equations for F02 (blend modes and render parity).

Status: partial. Blend modes other than Normal and the outgoing cross-dissolve fade are not rendered. The facts below were checked against the Media3 1.11.2 class files and shaders in the cached AARs. Nothing here has run on a device.

## Working space

- Grading, blending and compositing run on gamma-encoded RGB in [0, 1]. The decoder's transfer function is not removed and there is no linear-light step.
- Grade luma uses Rec.601 weights (0.299, 0.587, 0.114) on encoded values.
- Primaries, transfer functions and HDR conversion are not applied here. They belong to F04.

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

## Blend equations (target)

Notation: backdrop colour `Cb`, backdrop alpha `ab`. Source colour `Cs`, source alpha `as` after clip opacity and coverage. Colours are straight and gamma-encoded. The result is premultiplied.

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

## Shared definition

Only Normal is rendered and the inspector offers no other mode. The equations above are the reference for a future compositor.

## Preview and export parity

Preview (`playback/CompositionPreviewEngine.kt`) and export (`export/TimelineRenderer.kt`) both build their composition with `CompositionFactory.build`. Sequence layout, effect order, output size and timing come from the same code. Export adds `ExportPreviewEffect`, which passes frames through unchanged and also draws a side preview.

## Path status

| Path | Graph | Blend modes | Outgoing dissolve fade | Notes |
|---|---|---|---|---|
| Export, with a video track | `MultipleInputVideoGraph` with `DefaultVideoCompositor` | Normal only | No | The clock sequence is added whenever an export frame rate is set, so the composition always has two or more inputs |
| Preview, layered (two or more picture tracks) | `MultipleInputVideoGraph`, set in `CompositionPreviewEngine` | Normal only | No | Not used when `SurfaceDecoderQuirk` forces the fallback engine |
| Preview, single track | `SingleInputVideoGraph`, the `CompositionPlayer` default | Nothing beneath, so Normal | No | |
| Preview fallback (ExoPlayer) | None, top layer only | Not rendered | Not rendered | Clips play without grade, effects, adjustments or transitions. Only titles are drawn, over black (`playback/FallbackPlaylist.kt`) |

## Why blend modes and the dissolve are not rendered

- `DefaultVideoCompositor` is `final`. It blends each input with the fixed GL function listed above. `OverlaySettings` offers alpha scale, anchors, scale, rotation and an HDR luminance multiplier. There is no per-input blend mode.
- `MultipleInputVideoGraph` creates its `DefaultVideoCompositor` inside `initialize()`. Callers cannot supply a compositor.
- Preview can supply a graph through `CompositionPlayer.Builder.setVideoGraphFactory(VideoGraph.Factory)`. The only caller is `playback/CompositionPreviewEngine.kt`.
- Export cannot supply a graph. `VideoSampleExporter` chooses between `MultipleInputVideoGraph.Factory` and `SingleInputVideoGraph.Factory` itself, and `Composition.Builder` has no graph setter.
- Transformer's other multi-input route is `PacketConsumerVideoSampleExporter`. It takes a `RenderingPacketConsumer` and a `HardwareBufferJniWrapper`, which needs native EGL and AHardwareBuffer calls.
- Cross dissolve: `crossDissolve` ramps only the incoming clip's alpha (`ClipShaderSource.kt`, mode 2). Clips on one track are sequential, so the outgoing clip has already ended. An outgoing fade needs the outgoing tail drawn on a second overlapping sequence, which requires source handles past the out point. Preview would then need the multi-input graph for a single-track edit. That choice is made in `playback/` (`CompositionPreviewEngine.needsLayering`), and the default `CompositionPlayer` graph is single-input.

## Work still required (outside `render/`)

1. A `VideoGraph.Factory` that composites with a blend program. It reads the accumulated backdrop from a ping-pong pair of framebuffer textures, applies the equations above in premultiplied form, and releases its GL objects on cancel and on error.
2. Inject that factory into preview at `playback/CompositionPreviewEngine.kt`.
3. For export, choose one: a Transformer hook that accepts a graph factory (none exists in 1.11.2), the hardware-buffer exporter with native helpers, or an export path in `export/` that renders frames without Transformer.
4. Golden tests for each mode at 0%, 50% and 100% opacity over a known backdrop, checked against the equations with a declared 8-bit tolerance. Preview and export are compared on the same frames.
5. Outgoing dissolve: an overlap sequence, a source-handle check, and a preview routing change.

## Verification status

- Checked: Media3 1.11.2 class signatures with `javap` (common, effect and transformer), the blend arguments of `DefaultCompositorGlProgram`, the Media3 overlay shader source, and the repository's shader and composition code.
- Not run: Gradle build, unit tests, golden tests, GL execution and device runs.
