package app.framewell.color.autocorrect

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
internal sealed interface AutoColorOutcome {
    @Serializable
    @SerialName("corrected")
    data class Corrected(val correction: ColorCorrection, val warnings: Set<AutoColorWarning>) : AutoColorOutcome

    @Serializable
    @SerialName("noSignal")
    data object NoSignal : AutoColorOutcome

    @Serializable
    @SerialName("noFrames")
    data object NoFrames : AutoColorOutcome
}

@Serializable
internal enum class AutoColorWarning {
    @SerialName("lowLight") LowLight,
    @SerialName("clipping") Clipping,
}
