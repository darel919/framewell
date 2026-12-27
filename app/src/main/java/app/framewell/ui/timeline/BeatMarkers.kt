package app.framewell.ui.timeline

import app.framewell.device.BackgroundWork
import android.content.Context
import app.framewell.R
import app.framewell.editor.commandList
import app.framewell.engine.Command
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.ui.viewer.decodeAudioWindow
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.put

private const val BEAT_SAMPLE_RATE = 11_025

suspend fun detectBeatTimesUs(context: Context, media: Media, sourceInUs: Long, sourceSpanUs: Long): LongArray {
    val mono = decodeAudioWindow(context, media, sourceInUs, sourceInUs + sourceSpanUs, BEAT_SAMPLE_RATE, mono = true)
    BackgroundWork.checkpoint(context)
    return withContext(Dispatchers.Default) { NativeCore.detectBeats(mono, BEAT_SAMPLE_RATE) }
}

internal fun beatMarkerCommands(context: Context, clip: Clip, beatsUs: LongArray): List<Command> =
    askCore("interaction", "beatMarkers") {
        put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
        put("beatsUs", JsonArray(beatsUs.map { JsonPrimitive(it) }))
        put("names", JsonArray(beatsUs.indices.map { JsonPrimitive(context.getString(R.string.timeline_beat_name, it + 1)) }))
    }.commandList()
