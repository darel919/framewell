package app.framewell.render.effects.builtin

import app.framewell.render.effects.AlphaConvention
import app.framewell.render.effects.EffectDescription
import app.framewell.render.effects.StageSlot

internal val fadeEffect = EffectDescription(
    id = "fade",
    version = 1,
    slot = StageSlot.Fade,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = emptyList(),
)

internal val transitionEffect = EffectDescription(
    id = "transition",
    version = 1,
    slot = StageSlot.Transition,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = emptyList(),
)
