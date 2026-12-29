package app.framewell.ui.grade

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.Project
import app.framewell.render.scopes.Scopes
import app.framewell.ui.viewer.ScopeRenderSettings

internal enum class ScopeTap(
    val wire: String,
    @StringRes val labelRes: Int,
    @StringRes val noteRes: Int,
) {
    Source("source", R.string.grade_scope_source, R.string.grade_scope_note_source),
    Clip("clip", R.string.grade_scope_clip, R.string.grade_scope_note_clip),
    Program("program", R.string.grade_scope_program, R.string.grade_scope_note_program),
    Simulation("simulation", R.string.grade_scope_simulation, R.string.grade_scope_note_simulation),
}

internal data class ScopeRequest(
    val project: Project,
    val tap: ScopeTap,
    val clipId: String,
    val timeUs: Long,
    val playing: Boolean,
    val proxyRevision: String,
    val previewDegraded: Boolean,
    val renderSettings: ScopeRenderSettings?,
) {
    val cadence: String get() = if (playing) CADENCE_PLAYBACK else CADENCE_PAUSED

    companion object {
        const val CADENCE_PAUSED = "paused"
        const val CADENCE_PLAYBACK = "playback"
    }
}

internal sealed interface ScopeOutcome {
    data object Pending : ScopeOutcome
    data object Failed : ScopeOutcome
    class Unavailable(val route: ScopeRoute) : ScopeOutcome
    class Ready(val route: ScopeRoute, val scopes: Scopes, val images: ScopeBitmaps) : ScopeOutcome
}

internal data class ScopeSnapshot(val request: ScopeRequest?, val outcome: ScopeOutcome)
