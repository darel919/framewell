package app.framewell.ui.export

import androidx.annotation.StringRes
import androidx.compose.runtime.saveable.listSaver
import app.framewell.R
import app.framewell.export.ExportRange
import app.framewell.model.Rate
import java.util.Locale
import kotlin.math.roundToLong

private const val MICROS_PER_SECOND = 1_000_000.0

internal sealed interface RangeInput {
    data object Whole : RangeInput

    data class Span(val range: ExportRange) : RangeInput

    data class Invalid(@StringRes val message: Int) : RangeInput
}

internal data class RangeDraft(val inText: String = "", val outText: String = "") {
    fun parse(sequenceDurationUs: Long): RangeInput {
        if (inText.isBlank() && outText.isBlank()) return RangeInput.Whole
        val start = if (inText.isBlank()) 0L else (secondsToUs(inText) ?: return invalidNumber())
        val end = if (outText.isBlank()) sequenceDurationUs else (secondsToUs(outText) ?: return invalidNumber())
        return when {
            end > sequenceDurationUs -> RangeInput.Invalid(R.string.delivery_range_error_bounds)
            start >= end -> RangeInput.Invalid(R.string.delivery_range_error_order)
            else -> RangeInput.Span(ExportRange(start, end))
        }
    }

    companion object {
        val saver = listSaver<RangeDraft, String>(
            save = { draft -> listOf(draft.inText, draft.outText) },
            restore = { saved -> RangeDraft(saved[0], saved[1]) },
        )

        fun of(range: ExportRange): RangeDraft = RangeDraft(secondsText(range.startUs), secondsText(range.endUs))

        private fun invalidNumber(): RangeInput = RangeInput.Invalid(R.string.delivery_range_error_number)

        private fun secondsText(us: Long): String = "%.6f".format(Locale.ROOT, us / MICROS_PER_SECOND)
    }
}

internal fun RangeInput.snapped(rate: Rate, sequenceDurationUs: Long): RangeInput = when (this) {
    is RangeInput.Span -> range.snappedTo(rate, sequenceDurationUs).let { snapped ->
        if (snapped.durationUs > 0L) RangeInput.Span(snapped) else RangeInput.Invalid(R.string.delivery_range_too_short)
    }
    else -> this
}

private fun secondsToUs(text: String): Long? = text.trim()
    .replace(',', '.')
    .toDoubleOrNull()
    ?.takeIf { seconds -> seconds.isFinite() && seconds >= 0.0 }
    ?.let { seconds -> (seconds * MICROS_PER_SECOND).roundToLong() }
