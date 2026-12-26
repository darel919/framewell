# App module contract

Kotlin sources live in `app/src/main/java/app/framewell/`. Read-only for module authors: `model/`, `engine/`, all Gradle files, the manifest. Each author owns one package directory.

## Native calls (`engine.NativeCore`)

`call(json)` returns `{"ok":true,"data":...}`; unwrap with `CoreJson.unwrap`.

| request `type` | fields | data |
|---|---|---|
| `keyframe` | `keys`, `timeUs`, `default` | number |
| `keyframeSeries` | `keys`, `startUs`, `stepUs`, `count`, `default` | numbers |
| `parseCube` | `text` | `{size, rgb:[...]}` (red fastest) |
| `grainAtlas` | none | `{tile, levels, channels, data}` (base64) |
| `curve` | `points` | 256 floats |
| `curveTexels` | `points` | `{width, height, rgba8, rgba16f}`: 256×1 texels, base64 bytes (RGBA8 and RGBA half float) |
| `cubeTexels` | `text` | `{width, height, rgba8, rgba16f}`: width is the cube size, height is size², base64 bytes (red fastest) |
| `ducking` | `sourceDb`, `windowMs`, `ducking` | linear gains per window |
| `pressure` | `input` | `{score, level, minutesToFailure, previewScale}` |

`pressure.input`: `thermalStatus` 0..6, `thermalHeadroom?`, `cpuLoad` 0..1, `memAvailableFraction`, `lowMemory`, `batteryDrainPctPerHour`, `batteryPct`, `charging`. `level` is `Nominal|Warn|Reduce|Pause`.

## Project session requests

The open project session takes one JSON request per call.

| request `type` | fields | result |
|---|---|---|
| `command` | `command`: a scope-tagged `Command` | state |
| `undo` | `sequenceId` | state |
| `redo` | `sequenceId` | state |
| `state` | none | state |
| `export` | `format`: `edl`, `otio` or `fcpxml`; `sequenceId` | the exported text |

- `command` for timeline edits: `{"scope":"timeline","sequenceId":"sequence-main","op":"addTrack","kind":"audio","name":"A2"}`. Project-level edits use `"scope":"project"` and omit `sequenceId`: `{"scope":"project","op":"switchSequence","sequenceId":"sequence-edit"}`. Every timeline command names its target sequence. An unknown id is an error, never a fallback to the active sequence.
- `undo` and `redo` take the sequence the user is editing. Switching sequences is not undoable.
- state: `{project, canUndo, canRedo, restoredFromBackup, readOnly}`. `canUndo` and `canRedo` refer to the active sequence. `project` carries `activeSequenceId` and `sequences`, each with its `revision`.
- `export` fails with `sequence '<id>' not found` for an unknown `sequenceId`. Async work (export, proxy, analysis, caption import, silence removal) must capture the sequence id when it is submitted and must not read the selected sequence when it finishes.
- Read-only projects (saved by a newer format) reject `command`, `undo` and `redo`.

## Public API each package provides

- `media`: `MediaImporter(context).import(uri: Uri, projectDir: File): Media` (suspend; throws `ImportException` with a user message); `ProxyService.enqueue(context, projectDir: File, media: Media)` and `ProxyService.completed: SharedFlow<Pair<String, String>>` (mediaId, proxy path); `ThumbnailCache(context).thumbnail(media: Media, timeUs: Long): Bitmap?` (suspend); `WaveformCache(context).peaks(media: Media): FloatArray` (suspend); `SourceMonitor(context).watch(media: () -> List<Media>): Flow<Set<String>>` (offline media ids); `Relinker(context).matches(media: Media, uri: Uri): Boolean` (suspend).
- `render`: `CompositionFactory(context).build(project: Project, options: RenderOptions): androidx.media3.transformer.Composition` where `data class RenderOptions(val useProxies: Boolean, val heightLimit: Int?, val disableEffects: Boolean = false, val startUs: Long = 0, val endUs: Long? = null, val includeAudio: Boolean = true, val includeVideo: Boolean = true)`.
- `playback`: `PreviewController(context)` with `val player: androidx.media3.common.Player`, `fun update(project: Project, options: RenderOptions)`, `fun seekTo(timeUs: Long)`, `val positionUs: StateFlow<Long>`, `val playing: StateFlow<Boolean>`, `val realtimeFps: StateFlow<Float>`, `val droppingFrames: StateFlow<Boolean>`, `fun play()`, `fun pause()`, `fun release()`.
- `render.scopes`: `ScopeAnalyzer.analyze(frame: Bitmap): Scopes(histogram: IntArray, waveform: Array<IntArray>, vectorscope: Array<IntArray>)`.
- `export`: `data class ExportPreset(val id: String, val label: String, val width: Int, val height: Int, val fps: Int, val videoMime: String, val videoBitrate: Int)`; `ExportPresets.available(): List<ExportPreset>` (only encodable ones); `ExportService.start(context, projectDir: File, preset: ExportPreset, destination: Uri, audioOnly: Boolean = false)`, `ExportService.cancel(context)`, `ExportService.state: StateFlow<ExportState>` where `sealed interface ExportState { Idle; Running(progress: Float, etaSeconds: Long?, note: String?); Paused(reason: String); Blocked(missing: List<String>); Failed(message: String); Done(uri: Uri) }`.
- `device`: `PressureSampler(context).pressure: StateFlow<Pressure>`, `start(scope)`, `stop()`; `data class Pressure(score: Float, level: PressureLevel, minutesToFailure: Float?, previewScale: Float)`; `DeviceBenchmark(context).profile(): DeviceProfile?` and `suspend run(): DeviceProfile` (`maxPreviewHeight`, `maxVideoTracks`, `proxyHeight`, `recordingLatencyUs`, `storageMbPerSec`); `StorageHousekeeper(context)` with `usage()`, `clean(unusedDays)`; `VoiceoverRecorder(context)` with `start(file: File)`, `stop(): File?`, `levelDb: StateFlow<Float>`, `clipping: StateFlow<Boolean>`, `inputName(): String`; `UpdateChecker.latest(): Release?`; `installedVersionName(context): String`.
- `diagnostics`: `Diagnostics(application)` with `start()`, `record(level: LogLevel, subsystem, message)`, `lastExit(): LastExit?`, `exportTo(uri)` (redacted ZIP), `clear()`. Storage is a 2 x 10 MB JSON-lines ring with 7-day retention in app-private `diagnostics/`; `ExitCause` classifies the previous process from ApplicationExitInfo, a crash marker and a clean-shutdown flag.

Projects live in `context.filesDir/projects/<id>/`; caches in `context.cacheDir`. Never write project data to external or OTG storage.
