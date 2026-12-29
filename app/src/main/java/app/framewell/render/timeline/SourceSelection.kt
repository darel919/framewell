package app.framewell.render.timeline

import android.net.Uri
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Media
import java.io.File
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put

internal object SourceSelection {
    fun uri(media: Media, useProxies: Boolean): Uri {
        val choice = askCore("reference", "sourceSelection") {
            put("media", modelJson(Media.serializer(), media))
            put("useProxies", useProxies)
        }.jsonObject
        val location = choice.stringField("location")
        return if (choice.booleanField("proxy")) Uri.fromFile(File(location)) else Uri.parse(location)
    }

    fun playbackSpeed(clip: Clip): Float = askCore("reference", "playbackSpeed") {
        put("clip", modelJson(Clip.serializer(), clip))
    }.jsonPrimitive.float
}

internal fun ClipSegment.sourceStartUs(): Long = sourceTime(startUs)

internal fun ClipSegment.sourceEndUs(): Long = sourceTime(endUs)

private fun ClipSegment.sourceTime(timelineUs: Long): Long = askCore("reference", "sourceTime") {
    put("clip", modelJson(Clip.serializer(), clip))
    put("timelineUs", timelineUs)
}.jsonPrimitive.long
