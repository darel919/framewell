package app.framewell.audio.analysis

import app.framewell.engine.Command
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Marker
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonClassDiscriminator

@Serializable
data class CutTarget(val clip: Clip, val trackLocked: Boolean)

@Serializable
data class CutFollower(val clip: Clip, val trackId: String, val trackLocked: Boolean)

@Serializable
enum class CutRefusal {
    @SerialName("locked") Locked,
    @SerialName("misaligned") Misaligned,
    @SerialName("keyframed") Keyframed,
    @SerialName("nothingToKeep") NothingToKeep,
}

@OptIn(ExperimentalSerializationApi::class)
@Serializable
@JsonClassDiscriminator("status")
sealed interface CutPlan {
    @Serializable @SerialName("ready")
    data class Ready(val commands: List<Command>) : CutPlan

    @Serializable @SerialName("refused")
    data class Refused(val reason: CutRefusal) : CutPlan
}

fun planSilenceCuts(
    targets: List<CutTarget>,
    ranges: List<TimeRange>,
    followers: List<CutFollower> = emptyList(),
    markers: List<Marker> = emptyList(),
): CutPlan {
    val data = askCore("audioTools", "planSilenceCuts") {
        put("targets", CoreJson.format.encodeToJsonElement(ListSerializer(CutTarget.serializer()), targets))
        put("ranges", CoreJson.format.encodeToJsonElement(ListSerializer(TimeRange.serializer()), ranges))
        put("followers", CoreJson.format.encodeToJsonElement(ListSerializer(CutFollower.serializer()), followers))
        put("markers", CoreJson.format.encodeToJsonElement(ListSerializer(Marker.serializer()), markers))
    }
    return CoreJson.format.decodeFromJsonElement(CutPlan.serializer(), data)
}
