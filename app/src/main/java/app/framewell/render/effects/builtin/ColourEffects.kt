package app.framewell.render.effects.builtin

import app.framewell.render.effects.AlphaConvention
import app.framewell.render.effects.EffectDescription
import app.framewell.render.effects.EffectParameter
import app.framewell.render.effects.StageSlot

internal val chromaKeyEffect = EffectDescription(
    id = "chromaKey",
    version = 1,
    slot = StageSlot.ChromaKey,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = listOf(
        EffectParameter("similarity", "Similarity", 0f..1f, 0.01f, 0.4f),
        EffectParameter("smoothness", "Smoothness", 0f..1f, 0.01f, 0.1f),
        EffectParameter("spill", "Spill", 0f..1f, 0.01f, 0.2f),
    ),
)

internal val gradeEffect = EffectDescription(
    id = "grade",
    version = 1,
    slot = StageSlot.Grade,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = listOf(
        EffectParameter("saturation", "Saturation", 0f..2f, 0.01f, 1f),
        EffectParameter("hueDegrees", "Hue (°)", -180f..180f, 1f, 0f),
        EffectParameter("lightness", "Lightness", -0.5f..0.5f, 0.01f, 0f),
    ),
)

internal val curveEffect = EffectDescription(
    id = "curve",
    version = 1,
    slot = StageSlot.Curve,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = emptyList(),
)

internal val lutEffect = EffectDescription(
    id = "lut",
    version = 1,
    slot = StageSlot.Lut,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = listOf(
        EffectParameter("lutIntensity", "LUT intensity", 0f..1f, 0.01f, 1f),
    ),
)

internal val maskEffect = EffectDescription(
    id = "mask",
    version = 1,
    slot = StageSlot.Mask,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = listOf(
        EffectParameter("centerX", "Centre X", 0f..1f, 0.01f, 0.5f),
        EffectParameter("centerY", "Centre Y", 0f..1f, 0.01f, 0.5f),
        EffectParameter("width", "Width", 0.01f..1f, 0.01f, 0.5f),
        EffectParameter("height", "Height", 0.01f..1f, 0.01f, 0.5f),
        EffectParameter("rotation", "Rotation (°)", -180f..180f, 1f, 0f),
        EffectParameter("feather", "Feather", 0f..1f, 0.01f, 0f),
    ),
)

internal val grainEffect = EffectDescription(
    id = "grain",
    version = 1,
    slot = StageSlot.Grain,
    alpha = AlphaConvention.clipStage,
    needsBackdrop = false,
    needsSecondInput = false,
    parameters = listOf(
        EffectParameter("amount", "Grain amount", 0f..1f, 0.01f, 0.5f),
        EffectParameter("size", "Grain size", 0.5f..3f, 0.01f, 1f),
        EffectParameter("chroma", "Grain color", 0f..1f, 0.01f, 0.5f),
    ),
)
