package app.framewell.render.scopes

import app.framewell.playback.PreviewFiles

internal object ScopeAnalyzer {
    fun analyzeTap(
        projectJson: String,
        timeUs: Long,
        tap: String,
        clipId: String,
        sources: Long,
        files: PreviewFiles,
    ): Scopes? = ScopeLayout.decode(ScopeNative.analyzeTap(projectJson, timeUs, tap, clipId, sources, files))
}
