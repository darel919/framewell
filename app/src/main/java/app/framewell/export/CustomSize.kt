package app.framewell.export

import android.media.MediaFormat
import app.framewell.model.Project
import app.framewell.model.Rate
import kotlin.math.min
import kotlin.math.roundToInt

internal sealed interface CustomCheck {
    data object Blank : CustomCheck

    data class Invalid(val problem: CustomProblem) : CustomCheck

    data class Valid(val preset: ExportPreset, val output: OutputSize) : CustomCheck
}

internal sealed interface CustomProblem {
    data object NotANumber : CustomProblem

    data object NotEven : CustomProblem

    data object OutOfRange : CustomProblem

    data class ExceedsSequence(val limit: Int) : CustomProblem

    data class EncoderRefuses(val output: OutputSize) : CustomProblem
}

internal object CustomSize {
    const val MIN_SHORT_EDGE = 128
    const val MAX_SHORT_EDGE = 4320
    private const val FPS = 30
    private const val PREFIX = "custom"
    private const val CODEC_TAG = "h264"
    private const val BITS_PER_SHORT_EDGE_PIXEL = 11_000.0
    private const val MIN_BITRATE = 1_000_000
    private const val MAX_BITRATE = 40_000_000

    fun preset(shortEdge: Int): ExportPreset = ExportPreset(
        id = "$PREFIX-$CODEC_TAG-$shortEdge-$FPS",
        label = "Custom H.264 $shortEdge px $FPS fps",
        shortEdge = shortEdge,
        frameRate = Rate.whole(FPS),
        videoMime = MediaFormat.MIMETYPE_VIDEO_AVC,
        videoBitrate = (shortEdge * BITS_PER_SHORT_EDGE_PIXEL).roundToInt().coerceIn(MIN_BITRATE, MAX_BITRATE),
        videoBitrateRange = MIN_BITRATE..MAX_BITRATE,
        exact = true,
    )

    fun shortEdgeOf(presetId: String): Int? {
        val parts = presetId.split('-')
        val matches = parts.size == 4 && parts[0] == PREFIX && parts[1] == CODEC_TAG && parts[3] == FPS.toString()
        return if (matches) parts[2].toIntOrNull() else null
    }

    fun check(text: String, sequence: Project): CustomCheck {
        if (text.isBlank()) return CustomCheck.Blank
        val shortEdge = text.trim().toIntOrNull() ?: return CustomCheck.Invalid(CustomProblem.NotANumber)
        if (shortEdge !in MIN_SHORT_EDGE..MAX_SHORT_EDGE) return CustomCheck.Invalid(CustomProblem.OutOfRange)
        if (shortEdge % 2 != 0) return CustomCheck.Invalid(CustomProblem.NotEven)
        val candidate = preset(shortEdge)
        val output = candidate.outputFor(sequence)
            ?: return CustomCheck.Invalid(CustomProblem.ExceedsSequence(min(sequence.width, sequence.height)))
        if (!EncoderCatalog.supports(candidate, output)) {
            return CustomCheck.Invalid(CustomProblem.EncoderRefuses(output))
        }
        return CustomCheck.Valid(candidate, output)
    }
}
