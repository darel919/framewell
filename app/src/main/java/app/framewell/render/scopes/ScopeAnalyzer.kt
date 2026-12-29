package app.framewell.render.scopes

import app.framewell.playback.PreviewFiles

internal object ScopeAnalyzer {
    fun analyzeTap(
        projectJson: String,
        timeUs: Long,
        tap: String,
        clipId: String,
        heightLimit: Int,
        useProxies: Boolean,
        effects: Boolean,
        nativePreview: Boolean,
        zeroCopy: Boolean,
        renderer: String,
        proxyRevision: String,
        sources: Long,
        files: PreviewFiles,
    ): Scopes? = ScopeLayout.decode(
        ScopeNative.analyzeTap(
            projectJson,
            timeUs,
            tap,
            clipId,
            heightLimit,
            useProxies,
            effects,
            nativePreview,
            zeroCopy,
            renderer,
            proxyRevision,
            sources,
            files,
        ),
    )
}
