package app.framewell.render.effects.builtin

import app.framewell.render.effects.AlphaConvention
import app.framewell.render.effects.EffectDescription
import app.framewell.render.effects.EffectParameter
import app.framewell.render.effects.StageSlot

internal val xParameter = EffectParameter("x", "Position X", -1f..1f, 0.01f, 0f, keyframeable = true)
internal val yParameter = EffectParameter("y", "Position Y", -1f..1f, 0.01f, 0f, keyframeable = true)
internal val scaleParameter = EffectParameter("scale", "Scale", 0.1f..4f, 0.01f, 1f, keyframeable = true)
internal val rotationParameter = EffectParameter("rotation", "Rotation", -180f..180f, 0.01f, 0f, keyframeable = true)
internal val cropLeftParameter = EffectParameter("cropLeft", "Crop left", 0f..0.5f, 0.01f, 0f, keyframeable = true)
internal val cropTopParameter = EffectParameter("cropTop", "Crop top", 0f..0.5f, 0.01f, 0f, keyframeable = true)
internal val cropRightParameter = EffectParameter("cropRight", "Crop right", 0f..0.5f, 0.01f, 0f, keyframeable = true)
internal val cropBottomParameter = EffectParameter("cropBottom", "Crop bottom", 0f..0.5f, 0.01f, 0f, keyframeable = true)
internal val opacityParameter = EffectParameter("opacity", "Opacity", 0f..1f, 0.01f, 1f, keyframeable = true)

internal val geometryEffect = EffectDescription(
    id = "geometry",
    version = 1,
    slot = StageSlot.Geometry,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = listOf(
        xParameter,
        yParameter,
        scaleParameter,
        rotationParameter,
        cropLeftParameter,
        cropTopParameter,
        cropRightParameter,
        cropBottomParameter,
    ),
)

internal val opacityEffect = EffectDescription(
    id = "opacity",
    version = 1,
    slot = StageSlot.Opacity,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = listOf(opacityParameter),
)
