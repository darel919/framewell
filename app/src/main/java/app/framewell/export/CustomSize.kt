package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

internal sealed interface CustomCheck {
    data object Blank : CustomCheck

    data class Invalid(val problem: CustomProblem) : CustomCheck

    data class Valid(val preset: ExportPreset, val output: OutputSize) : CustomCheck
}

internal sealed interface CustomProblem {
    data object NotANumber : CustomProblem

    data object NotEven : CustomProblem

    data class OutOfRange(val min: Int, val max: Int) : CustomProblem

    data class ExceedsSequence(val limit: Int) : CustomProblem

    data class EncoderRefuses(val output: OutputSize) : CustomProblem
}

internal object CustomSize {
    private const val PROBE = "probe"

    fun check(text: String, sequence: Project): CustomCheck {
        val reply = request(text, sequence, encoderAccepts = null)
        if (reply.status != PROBE) return reply.toCheck()
        val accepted = EncoderCatalog.supports(checkNotNull(reply.preset).toPreset(), checkNotNull(reply.output))
        return request(text, sequence, encoderAccepts = accepted).toCheck()
    }

    private fun request(text: String, sequence: Project, encoderAccepts: Boolean?): CustomReply {
        val data = askCore("export", "customCheck") {
            put("text", text)
            put("sourceWidth", sequence.width)
            put("sourceHeight", sequence.height)
            put("encoderAccepts", encoderAccepts)
        }
        return CoreJson.format.decodeFromJsonElement(CustomReply.serializer(), data)
    }
}

@Serializable
internal data class CustomReply(
    val status: String,
    val problem: ProblemWire? = null,
    val preset: PresetWire? = null,
    val output: OutputSize? = null,
) {
    fun toCheck(): CustomCheck = when (status) {
        "blank" -> CustomCheck.Blank
        "valid" -> CustomCheck.Valid(checkNotNull(preset).toPreset(), checkNotNull(output))
        else -> CustomCheck.Invalid(checkNotNull(problem).toProblem())
    }
}

@Serializable
internal data class ProblemWire(
    val kind: String,
    val min: Int? = null,
    val max: Int? = null,
    val limit: Int? = null,
    val output: OutputSize? = null,
) {
    fun toProblem(): CustomProblem = when (kind) {
        "notANumber" -> CustomProblem.NotANumber
        "notEven" -> CustomProblem.NotEven
        "outOfRange" -> CustomProblem.OutOfRange(checkNotNull(min), checkNotNull(max))
        "exceedsSequence" -> CustomProblem.ExceedsSequence(checkNotNull(limit))
        "encoderRefuses" -> CustomProblem.EncoderRefuses(checkNotNull(output))
        else -> error("Unknown custom size problem: $kind")
    }
}
