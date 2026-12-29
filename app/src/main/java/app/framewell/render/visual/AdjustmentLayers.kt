package app.framewell.render.visual

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.renderCall
import app.framewell.render.timeline.Segment
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.put

internal class PlacedAdjustment(val clip: Clip, val layer: Int, val straightInput: Boolean)

@Serializable
private data class Placement(
    val layer: Int,
    val clipIndex: Int,
    val startUs: Long,
    val endUs: Long,
    val straightInput: Boolean,
)

@Serializable
private data class AdjustmentPlan(val composed: List<Placement>, val perLayer: List<Placement>)

internal class AdjustmentLayers private constructor(
    private val videoTracks: List<Track>,
    val composed: List<PlacedAdjustment>,
    private val perLayer: JsonElement,
) {
    fun layerOf(track: Track): Int = videoTracks.indexOfFirst { it.id == track.id }

    fun beneath(track: Track, segment: Segment, clipOutput: Boolean): List<PlacedAdjustment> {
        val reply = askCore("render", "adjustmentsBeneath") {
            put("placements", perLayer)
            put("layer", layerOf(track))
            put("startUs", segment.startUs)
            put("endUs", segment.endUs)
            put("clipOutput", clipOutput)
        }
        return CoreJson.format.decodeFromJsonElement(ListSerializer(Placement.serializer()), reply)
            .map { resolve(videoTracks, it) }
    }

    companion object {
        fun plan(context: RenderContext, videoTracks: List<Track>): AdjustmentLayers {
            val reply = renderCall("adjustments", context.project) {
                put("videoTrackIds", JsonArray(videoTracks.map { JsonPrimitive(it.id) }))
                put("windowStartUs", context.window.startUs)
                put("windowEndUs", context.window.endUs)
                put("effects", !context.options.disableEffects)
            }
            val plan = CoreJson.format.decodeFromJsonElement(AdjustmentPlan.serializer(), reply)
            return AdjustmentLayers(
                videoTracks = videoTracks,
                composed = plan.composed.map { resolve(videoTracks, it) },
                perLayer = CoreJson.format.encodeToJsonElement(ListSerializer(Placement.serializer()), plan.perLayer),
            )
        }

        private fun resolve(videoTracks: List<Track>, placement: Placement): PlacedAdjustment = PlacedAdjustment(
            clip = videoTracks[placement.layer].clips[placement.clipIndex],
            layer = placement.layer,
            straightInput = placement.straightInput,
        )
    }
}
