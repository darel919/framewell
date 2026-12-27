package app.framewell.render.scopes

import app.framewell.playback.PreviewFiles

internal object ScopeNative {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun analyzeTap(
        projectJson: String,
        timeUs: Long,
        tap: String,
        clipId: String,
        sources: Long,
        files: PreviewFiles,
    ): IntArray
}
