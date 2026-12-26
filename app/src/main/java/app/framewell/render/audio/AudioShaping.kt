package app.framewell.render.audio

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Track
import app.framewell.render.fadeGain
import app.framewell.render.timeline.ClipSegment
import app.framewell.render.timeline.modelJson
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

private const val MICROS_PER_SECOND = 1_000_000L

@Serializable
internal data class ShapingPlan(
    val gain: Float,
    val leftGain: Float,
    val rightGain: Float,
    val fadeInUs: Long,
    val fadeOutUs: Long,
    val clipOffsetUs: Long,
    val clipDurationUs: Long,
)

internal class AudioShaping(private val plan: ShapingPlan) {
    fun apply(samples: FloatArray, frameCount: Int, firstFrame: Long, sampleRate: Int) {
        for (frame in 0 until frameCount) {
            val timeUs = plan.clipOffsetUs + (firstFrame + frame) * MICROS_PER_SECOND / sampleRate
            val envelope = plan.gain * fadeAt(timeUs)
            samples[frame * 2] *= envelope * plan.leftGain
            samples[frame * 2 + 1] *= envelope * plan.rightGain
        }
    }

    private fun fadeAt(timeUs: Long): Float =
        fadeGain(timeUs, plan.clipDurationUs, plan.fadeInUs, plan.fadeOutUs)

    companion object {
        fun of(track: Track, segment: ClipSegment): AudioShaping {
            val reply = askCore("render", "audioShaping") {
                put("clip", modelJson(Clip.serializer(), segment.clip))
                put("trackGainDb", track.gainDb)
                put("trackPan", track.pan)
                put("segmentStartUs", segment.startUs)
            }
            return AudioShaping(CoreJson.format.decodeFromJsonElement(ShapingPlan.serializer(), reply))
        }
    }
}
