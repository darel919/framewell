package app.framewell.engine

import kotlinx.serialization.Serializable

@Serializable
enum class SubtitleFormat { srt, webVtt, assSsa, ttml }

@Serializable
enum class SidecarFormat { srt, webVtt }

@Serializable
enum class SubtitleReason { missingTiming, badTimestamp, endNotAfterStart, emptyText, badEvent, unsupportedTiming }

@Serializable
data class SubtitleCue(val startUs: Long, val endUs: Long, val text: String)

@Serializable
data class MalformedCue(val index: Int, val reason: SubtitleReason)

@Serializable
data class SubtitleReport(
    val malformed: List<MalformedCue> = emptyList(),
    val unsupportedStyles: List<String> = emptyList(),
)

@Serializable
data class SubtitleParse(val cues: List<SubtitleCue> = emptyList(), val report: SubtitleReport = SubtitleReport())

@Serializable
enum class CaptionMode { merge, replace, newTrack }

@Serializable
data class CaptionClipView(val id: String, val caption: Boolean, val startUs: Long, val endUs: Long)

@Serializable
data class CaptionTrackView(val id: String, val name: String, val locked: Boolean, val clips: List<CaptionClipView>)

@Serializable
data class CaptionPlanRequest(
    val cues: List<SubtitleCue>,
    val offsetUs: Long,
    val mode: CaptionMode,
    val tracks: List<CaptionTrackView>,
)

@Serializable
data class CaptionTarget(val trackId: String? = null, val name: String)

@Serializable
data class CaptionPlacement(val target: Int, val startUs: Long, val endUs: Long, val text: String)

@Serializable
data class CaptionPlan(
    val existingCaptions: Int = 0,
    val targets: List<CaptionTarget> = emptyList(),
    val removeClipIds: List<String> = emptyList(),
    val placements: List<CaptionPlacement> = emptyList(),
)

@Serializable
data class SidecarRequest(val format: SidecarFormat, val cues: List<SubtitleCue>)
