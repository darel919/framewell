package app.framewell.playback

import androidx.media3.common.Player
import app.framewell.model.Project
import app.framewell.render.RenderOptions

internal interface PreviewEngine {
    val player: Player

    fun supports(project: Project): Boolean = true

    fun load(project: Project, options: RenderOptions, positionUs: Long)

    fun positionUs(): Long

    fun seekTo(positionUs: Long)

    fun release()
}
