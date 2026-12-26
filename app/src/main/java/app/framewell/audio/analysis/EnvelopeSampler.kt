package app.framewell.audio.analysis

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

@Serializable
private data class PeakWindow(val first: Long, val last: Long)

@Serializable
private data class EnvelopeSpan(val startUs: Long, val durationUs: Long)

@Serializable
private data class SampleRequest(val clip: Clip, val peaksOriginUs: Long, val peakHopUs: Long, val hopUs: Long)

fun sourcePeakRange(clip: Clip, peakHopUs: Long): LongRange {
    val data = askCore("audioTools", "sourcePeakRange") {
        put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
        put("peakHopUs", peakHopUs)
    }
    val window = CoreJson.format.decodeFromJsonElement(PeakWindow.serializer(), data)
    return window.first..window.last
}

fun sampleTimelineEnvelope(
    peaks: FloatArray,
    peaksOriginUs: Long,
    peakHopUs: Long,
    clip: Clip,
    hopUs: Long,
): AudioEnvelope {
    val data = askCore("audioTools", "envelopeSpan") {
        put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
        put("peaksOriginUs", peaksOriginUs)
        put("peakHopUs", peakHopUs)
        put("peakCount", peaks.size)
    }
    val span = CoreJson.format.decodeFromJsonElement(EnvelopeSpan.serializer(), data)
    val request = CoreJson.format.encodeToString(
        SampleRequest.serializer(),
        SampleRequest(clip, peaksOriginUs, peakHopUs, hopUs),
    )
    val values = AudioAnalysisNative.sampleEnvelope(peaks, request)
    return AudioEnvelope(span.startUs, span.durationUs, hopUs, values)
}
