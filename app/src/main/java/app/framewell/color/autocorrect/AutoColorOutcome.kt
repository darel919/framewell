package app.framewell.color.autocorrect

internal sealed interface AutoColorOutcome {
    data class Corrected(val correction: ColorCorrection, val warnings: Set<AutoColorWarning>) : AutoColorOutcome

    data object NoSignal : AutoColorOutcome

    data object NoFrames : AutoColorOutcome
}

internal enum class AutoColorWarning { LowLight, Clipping }
