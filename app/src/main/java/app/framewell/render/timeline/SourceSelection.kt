package app.framewell.render.timeline

import android.net.Uri
import app.framewell.model.Clip
import app.framewell.model.Media
import java.io.File

private const val MIN_SPEED = 0.01f

internal object SourceSelection {
    fun uri(media: Media, useProxies: Boolean): Uri {
        val proxy = media.proxyPath
        return if (proxy != null && (useProxies || media.offline)) Uri.fromFile(File(proxy)) else Uri.parse(media.uri)
    }

    fun playbackSpeed(clip: Clip): Float = clip.speed.coerceAtLeast(MIN_SPEED)
}

internal fun ClipSegment.sourceStartUs(): Long = clip.sourceInUs + sourceOffsetUs(startUs - clip.startUs)

internal fun ClipSegment.sourceEndUs(): Long = clip.sourceInUs + sourceOffsetUs(endUs - clip.startUs)

private fun ClipSegment.sourceOffsetUs(timelineOffsetUs: Long): Long =
    Math.round(timelineOffsetUs * SourceSelection.playbackSpeed(clip).toDouble())
