package app.framewell.ui.grade

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.ColorGrade
import app.framewell.model.LutKind
import app.framewell.model.Media

internal enum class ScopeOrigin(@StringRes val labelRes: Int, @StringRes val noteRes: Int) {
    Source(R.string.grade_scope_source, R.string.grade_scope_source_note),
    Graded(R.string.grade_scope_graded, R.string.grade_scope_graded_note),
}

internal data class GradeLook(
    val clip: Clip,
    val color: ColorGrade,
    val lutPath: String?,
    val lutKind: LutKind,
    val lutIntensity: Float,
) {
    companion object {
        fun of(clip: Clip): GradeLook = GradeLook(clip, clip.color, clip.lutPath, clip.lutKind, clip.lutIntensity)
    }
}

internal data class ScopeRequest(
    val media: Media?,
    val sourceUs: Long,
    val playing: Boolean,
    val look: GradeLook?,
)

internal sealed interface ScopeOutcome {
    data object Pending : ScopeOutcome
    data object NoFrame : ScopeOutcome
    data object Failed : ScopeOutcome
    class Ready(val frame: ScopeFrame) : ScopeOutcome
}
