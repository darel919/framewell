package app.framewell.model

import kotlinx.serialization.EncodeDefault
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.Serializable

const val FORMAT_VERSION = 5
const val FIRST_SEQUENCE_ID = "sequence-main"

@Serializable
enum class MediaKind { video, audio, image }

@Serializable
enum class TrackKind { video, audio }

@Serializable
enum class TrackRole { none, narration, dialogue, music, effects }

@Serializable
enum class ClipKind { media, title, adjustment, caption, generator }

@Serializable
enum class BlendMode { normal, add, multiply, screen, overlay }

@Serializable
enum class TransitionKind { fadeFromBlack, crossDissolve, wipe }

@Serializable
enum class ConformMode { realTime, interpretAtSequenceRate }

@Serializable
enum class SourceProfile { auto, rec709, appleLog2, hlg, pq, unknown }

@Serializable
enum class LutKind { look, conversion }

@Serializable
enum class Renderer { auto, vulkan, openGlEs, software }

@Serializable
enum class ColourStandard { BT709, BT2020, OTHER }

@Serializable
enum class ColourTransfer { SDR, HLG, PQ, OTHER }

@Serializable
data class MediaColour(val standard: ColourStandard, val transfer: ColourTransfer)

@OptIn(ExperimentalSerializationApi::class)
@Serializable
data class Project(
    val formatVersion: Int = FORMAT_VERSION,
    val id: String = "",
    val name: String = "Untitled",
    val media: List<Media> = emptyList(),
    val bins: List<Bin> = emptyList(),
    val activeSequenceId: String = FIRST_SEQUENCE_ID,
    val sequences: List<Sequence> = listOf(Sequence()),
    val nextId: Long = 1,
    @EncodeDefault(EncodeDefault.Mode.NEVER) val renderer: Renderer = Renderer.auto,
) {
    val activeSequence: Sequence get() = sequences.first { it.id == activeSequenceId }
    val sequenceId: String get() = activeSequence.id
    val sequenceName: String get() = activeSequence.name
    val fpsNum: Int get() = activeSequence.fpsNum
    val fpsDen: Int get() = activeSequence.fpsDen
    val width: Int get() = activeSequence.width
    val height: Int get() = activeSequence.height
    val tracks: List<Track> get() = activeSequence.tracks
    val markers: List<Marker> get() = activeSequence.markers
    val durationUs: Long get() = tracks.maxOfOrNull { track -> track.clips.maxOfOrNull { it.endUs } ?: 0L } ?: 0L
    val frameRate: Float get() = fpsNum.toFloat() / fpsDen.coerceAtLeast(1)
    val rate: Rate get() = Rate(fpsNum, fpsDen)
    fun mediaById(id: String?): Media? = media.firstOrNull { it.id == id }
    fun clipById(id: String?): Clip? = tracks.firstNotNullOfOrNull { track -> track.clips.firstOrNull { it.id == id } }
    fun trackOfClip(clipId: String): Track? = tracks.firstOrNull { track -> track.clips.any { it.id == clipId } }

    fun showing(id: String): Project? = when {
        id == activeSequenceId -> this
        sequences.any { it.id == id } -> copy(activeSequenceId = id)
        else -> null
    }
}

@Serializable
data class Sequence(
    val id: String = FIRST_SEQUENCE_ID,
    val name: String = "Sequence 1",
    val fpsNum: Int = 30,
    val fpsDen: Int = 1,
    val width: Int = 1920,
    val height: Int = 1080,
    val tracks: List<Track> = emptyList(),
    val markers: List<Marker> = emptyList(),
    val revision: Long = 0,
)

@Serializable
data class Media(
    val id: String = "",
    val uri: String = "",
    val name: String = "",
    val kind: MediaKind = MediaKind.video,
    val durationUs: Long = 0,
    val sizeBytes: Long = 0,
    val modifiedMs: Long = 0,
    val edgeHash: String = "",
    val width: Int = 0,
    val height: Int = 0,
    val frameRate: Rate? = null,
    val hasAudio: Boolean = false,
    val proxyPath: String? = null,
    val offline: Boolean = false,
    val binId: String? = null,
    val keywords: List<String> = emptyList(),
    @OptIn(ExperimentalSerializationApi::class)
    @EncodeDefault(EncodeDefault.Mode.NEVER)
    val colour: MediaColour? = null,
)

@Serializable
data class Bin(val id: String = "", val name: String = "", val parentId: String? = null, val smartQuery: String? = null)

@Serializable
data class Ducking(
    val sourceTrackId: String = "",
    val thresholdDb: Float = -30f,
    val amountDb: Float = -12f,
    val attackMs: Float = 80f,
    val releaseMs: Float = 400f,
)

@Serializable
data class Track(
    val id: String = "",
    val name: String = "",
    val kind: TrackKind = TrackKind.video,
    val role: TrackRole = TrackRole.none,
    val locked: Boolean = false,
    val solo: Boolean = false,
    val mute: Boolean = false,
    val gainDb: Float = 0f,
    val pan: Float = 0f,
    val height: Int = 64,
    val ducking: Ducking? = null,
    val effects: List<AudioEffect> = emptyList(),
    val clips: List<Clip> = emptyList(),
)

@OptIn(ExperimentalSerializationApi::class)
@Serializable
data class Clip(
    val id: String = "",
    val kind: ClipKind = ClipKind.media,
    val mediaId: String? = null,
    val name: String = "",
    val startUs: Long = 0,
    val durationUs: Long = 0,
    val sourceInUs: Long = 0,
    val speed: Float = 1f,
    val conformMode: ConformMode = ConformMode.realTime,
    val speedBeforeConform: Float? = null,
    val smoothRetime: Boolean = false,
    val preservePitch: Boolean = true,
    val gainDb: Float = 0f,
    val pan: Float = 0f,
    val fadeInUs: Long = 0,
    val fadeOutUs: Long = 0,
    val linkId: String? = null,
    val detachedAudio: Boolean = false,
    val transform: Transform = Transform(),
    val color: ColorGrade = ColorGrade(),
    val lutPath: String? = null,
    val lutIntensity: Float = 1f,
    @EncodeDefault(EncodeDefault.Mode.NEVER) val lutKind: LutKind = LutKind.look,
    @OptIn(ExperimentalSerializationApi::class)
    @EncodeDefault(EncodeDefault.Mode.NEVER)
    val sourceProfile: SourceProfile = SourceProfile.auto,
    val filmGrain: FilmGrain? = null,
    val chromaKey: ChromaKey? = null,
    val mask: GradeMask? = null,
    val blendMode: BlendMode = BlendMode.normal,
    val transitionIn: Transition? = null,
    @EncodeDefault(EncodeDefault.Mode.NEVER) val transitionOut: Transition? = null,
    val text: TextStyle? = null,
    val generator: Generator? = null,
    val audioEffects: List<AudioEffect> = emptyList(),
    val keyframes: Map<String, List<Keyframe>> = emptyMap(),
    @EncodeDefault(EncodeDefault.Mode.NEVER) val speedKeys: List<Keyframe> = emptyList(),
    @EncodeDefault(EncodeDefault.Mode.NEVER) val stabilisation: Stabilisation? = null,
) {
    val endUs: Long get() = startUs + durationUs
}

@Serializable
data class Stabilisation(val previous: Map<String, List<Keyframe>> = emptyMap())

@Serializable
data class Transform(
    val x: Float = 0f,
    val y: Float = 0f,
    val scale: Float = 1f,
    val rotation: Float = 0f,
    val cropLeft: Float = 0f,
    val cropTop: Float = 0f,
    val cropRight: Float = 0f,
    val cropBottom: Float = 0f,
    val opacity: Float = 1f,
)

@Serializable
data class ColorGrade(
    val lift: List<Float> = listOf(0f, 0f, 0f),
    val gamma: List<Float> = listOf(1f, 1f, 1f),
    val gain: List<Float> = listOf(1f, 1f, 1f),
    val saturation: Float = 1f,
    val hueDegrees: Float = 0f,
    val lightness: Float = 0f,
    val curve: List<List<Float>> = emptyList(),
    val auto: AutoCorrection? = null,
)

@Serializable
data class AutoCorrection(
    val lift: List<Float> = listOf(0f, 0f, 0f),
    val gamma: List<Float> = listOf(1f, 1f, 1f),
    val gain: List<Float> = listOf(1f, 1f, 1f),
)

@Serializable
data class FilmGrain(val amount: Float = 0.5f, val size: Float = 1f, val chroma: Float = 0.5f)

@Serializable
data class ChromaKey(
    val color: List<Float> = listOf(0f, 1f, 0f),
    val similarity: Float = 0.4f,
    val smoothness: Float = 0.1f,
    val spill: Float = 0.2f,
)

@Serializable
data class Transition(val kind: TransitionKind = TransitionKind.fadeFromBlack, val durationUs: Long = 0)

@Serializable
data class TextStyle(
    val content: String = "",
    val size: Float = 64f,
    val colorArgb: Long = 0xFFFFFFFF,
    val backgroundArgb: Long = 0,
    val bold: Boolean = false,
    val x: Float = 0f,
    val y: Float = 0f,
)

@OptIn(ExperimentalSerializationApi::class)
@Serializable
data class Keyframe(
    val timeUs: Long = 0,
    val value: Float = 0f,
    val outX: Float = 0f,
    val outY: Float = 0f,
    val inX: Float = 0f,
    val inY: Float = 0f,
    @EncodeDefault(EncodeDefault.Mode.NEVER) val outEasing: String = "bezier",
)

@Serializable
data class Marker(val id: String = "", val timeUs: Long = 0, val name: String = "", val colorArgb: Long = 0xFF3B82F6)
