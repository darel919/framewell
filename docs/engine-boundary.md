# Engine boundary and module layout

Scope: where engine code lives, and how Kotlin hands work to Rust. Status: the module layout and
the check are built. The Surface and file-descriptor calls are designed here and not yet built.
Rule source: PRD Section 4B and Appendix A, 3.4 (Darrell, 2026-12-25).

## Rule

- Engine code is Rust in `core/`. It opens, decodes, composites, encodes, muxes and stores media,
  computes colour, effects, scopes, audio and project state, and calls the GPU, the NDK codecs
  and the audio output directly.
- Kotlin is frontend (UI, state that holds no engine rule) or glue (the Java-only list in PRD
  Section 4B.2, recorded in `app/glue-allowlist.txt`). Glue forwards descriptors and values; it
  never handles frame or sample buffers.
- `scripts/check-engine-boundary.sh` enforces this in CI. It fails on a forbidden Media3, MediaCodec,
  MediaExtractor, MediaMuxer, AudioTrack, OpenGL or HardwareBuffer import outside the legacy list,
  on engine Kotlin that is in neither list, on a listed file that no longer exists, and on any
  addition to `app/engine-legacy.txt` against the target branch.
- `app/engine-legacy.txt` lists Kotlin that still holds engine code. Each migration card removes
  its files. It is empty at CT-R.15. It also lists three `ui/viewer` files that import Media3
  (`PlayerSurface.kt`, `PreviewViewModel.kt`, `SourcePlayback.kt`). They move with CT-R.8.

## Module layout in `core/src`

| Path | Status | Holds |
|---|---|---|
| `render/blend.rs` | built | Blend equations for five modes, straight-alpha colour. CPU reference. |
| `render/composite.rs` | built | Layer stack, bottom first, with opacity and blend. CPU reference. |
| `render/gpu/` | built (GLES) | Offscreen GLES 2 compositor. EGL loaded at run time. Vulkan not started (CT-1.1). |
| `playback/stack.rs` | built | `layerStack` request: every picture covering each interval, bottom first. |
| `playback/` | from PR 1 | Fallback covers, frame timing, overlay placement, effect health. |
| `render/plan.rs` | planned (CT-R.2) | One render plan per frame for preview and export. |
| `media/` | planned (CT-R.1) | AMediaExtractor, AMediaCodec, AMediaMuxer, probes, decoder limits. |
| `preview/` | planned (CT-R.8) | Preview engine. Presents to an `ANativeWindow`. |
| `ml/`, `project/`, `editor/` | planned (CT-R.9, CT-R.11, CT-R.12) | As Section 4B.4. |

## JNI boundary

The existing `NativeCore` calls (`openSession`, `dispatch`, `closeSession`) stay. The new calls
are designed as follows. Each is a thin pass-through with no logic in Kotlin.

| Call | Kotlin side | Rust side |
|---|---|---|
| `attachSurface(session, surface): Long` | Passes the `Surface` from the preview view (G9). | `ANativeWindow_fromSurface`, held by the session. Returns a handle. |
| `detachSurface(session, handle)` | Called on surface destroy. | Releases the `ANativeWindow`. Preview stops presenting. |
| `openSourceFd(session, fd): Long` | Obtains the fd from `ParcelFileDescriptor` (G3) and calls `detachFd()`. | Takes ownership. Opens it with `AMediaExtractor_setDataSourceFd`. |
| `openOutputFd(session, fd): Long` | Same, for the export destination (G3). | Takes ownership. Muxes with `AMediaMuxer`. |
| `dispatch(session, request)` | Unchanged. The request and response are JSON for now. | Unchanged. Typed wire schema comes with CT-R.10. |

Rust never calls back into Kotlin for frames. Progress, drop counts and pressure values are read by
polling `dispatch`. Battery, thermal and package values come in as values (G6, G7). Codec names come
in as strings (G8).

## Decoder count

Rust sets how many decoders run at once. The policy lives in `playback/` and `media/`. The
HiSilicon `OMX.hisi.` policy moves from `SurfaceDecoderQuirk` into it. Layered preview opens a
decoder per layer only up to that limit, and the compositor blends the decoded layers. Whether the
limit is 1, 2 or all layers is a device question. It is settled on the MatePad (CT-1.5), not in code.

## What is not built

- `attachSurface`, `openSourceFd` and `openOutputFd`: designed, not written.
- NDK decode, encode and mux: CT-R.1.
- Preview engine and presentation: CT-R.8.
- Engine choice still in Kotlin (`PreviewController.selectEngine`, `CompositionPreviewEngine.needsLayering`): moves with CT-R.8.

## Open allowlist items

Found in review of the first list. The check passes, but these need follow-up cards.

- `engine/NativeCore.kt` is glue (G12), but its audio declarations (`createAudioChain`,
  `processAudio`, `envelopeDb`, `detectBeats`, `integratedLufs`, `waveformPeaks`) take sample
  arrays from Kotlin. Glue may not carry sample buffers (Section 4B.1). Those calls move to the Rust
  audio path with CT-R.5.
- `engine/SubtitleCore.kt` stays legacy. Its wrappers hold the wire mirror (JSON encode and decode),
  which CT-R.10 replaces with generated types.
- `device/UpdateChecker.kt` stays legacy. The HTTP request is glue (G13), but the release parsing
  and comparison are engine logic that moves to Rust. Splitting the file is a follow-up card.
- `device/benchmark/CodecProbe.kt` stays legacy. The `MediaCodecList` read is glue (G8), but the
  capability decisions (instance limits, 4K support) move to Rust. Splitting the file is a follow-up.
- `export/DestinationCopier.kt` is glue. It copies bytes between a file and a content URI. It has no
  frame or sample handling.
