package app.framewell.ui.timeline

import android.content.Context
import app.framewell.engine.NativeCore
import app.framewell.model.Media
import app.framewell.ui.viewer.decodeAudioWindow
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

private const val BEAT_SAMPLE_RATE = 11_025

suspend fun detectBeatTimesUs(context: Context, media: Media, sourceInUs: Long, sourceSpanUs: Long): LongArray {
    val mono = decodeAudioWindow(context, media, sourceInUs, sourceInUs + sourceSpanUs, BEAT_SAMPLE_RATE, mono = true)
    return withContext(Dispatchers.Default) { NativeCore.detectBeats(mono, BEAT_SAMPLE_RATE) }
}
