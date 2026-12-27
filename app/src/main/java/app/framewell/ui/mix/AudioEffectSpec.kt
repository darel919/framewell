package app.framewell.ui.mix

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.AudioEffect

internal class EffectParam(
    @StringRes val label: Int,
    val range: ClosedFloatingPointRange<Float>,
    val value: Float,
    val write: (Float) -> AudioEffect,
)

internal val DEFAULT_EFFECTS: List<AudioEffect> = listOf(
    AudioEffect.Eq(),
    AudioEffect.Compressor(),
    AudioEffect.Reverb(),
    AudioEffect.Delay(),
    AudioEffect.Chorus(),
    AudioEffect.Flanger(),
    AudioEffect.Distortion(),
    AudioEffect.Denoise(),
    AudioEffect.Limiter(),
    AudioEffect.StereoWidth(),
)

private val EQ_RANGE = -12f..12f
private val UNIT_RANGE = 0f..1f
private val FEEDBACK_RANGE = 0f..0.95f
private val RATE_RANGE = 0.05f..5f

@StringRes
internal fun AudioEffect.labelRes(): Int = when (this) {
    is AudioEffect.Eq -> R.string.mix_effect_eq
    is AudioEffect.Compressor -> R.string.mix_effect_compressor
    is AudioEffect.Reverb -> R.string.mix_effect_reverb
    is AudioEffect.Delay -> R.string.mix_effect_delay
    is AudioEffect.Chorus -> R.string.mix_effect_chorus
    is AudioEffect.Flanger -> R.string.mix_effect_flanger
    is AudioEffect.Distortion -> R.string.mix_effect_distortion
    is AudioEffect.Denoise -> R.string.mix_effect_denoise
    is AudioEffect.Limiter -> R.string.mix_effect_limiter
    is AudioEffect.StereoWidth -> R.string.mix_effect_stereo_width
}

internal fun AudioEffect.params(): List<EffectParam> = when (this) {
    is AudioEffect.Eq -> eqParams()
    is AudioEffect.Compressor -> compressorParams()
    is AudioEffect.Reverb -> reverbParams()
    is AudioEffect.Delay -> delayParams()
    is AudioEffect.Chorus -> chorusParams()
    is AudioEffect.Flanger -> flangerParams()
    is AudioEffect.Distortion -> distortionParams()
    is AudioEffect.Denoise -> denoiseParams()
    is AudioEffect.Limiter -> limiterParams()
    is AudioEffect.StereoWidth -> stereoWidthParams()
}

private fun AudioEffect.Eq.eqParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_eq_low, EQ_RANGE, lowDb) { copy(lowDb = it) },
    EffectParam(R.string.mix_eq_mid, EQ_RANGE, midDb) { copy(midDb = it) },
    EffectParam(R.string.mix_eq_high, EQ_RANGE, highDb) { copy(highDb = it) },
)

private fun AudioEffect.Compressor.compressorParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_comp_threshold, -60f..0f, thresholdDb) { copy(thresholdDb = it) },
    EffectParam(R.string.mix_comp_ratio, 1f..20f, ratio) { copy(ratio = it) },
    EffectParam(R.string.mix_comp_attack, 0.1f..200f, attackMs) { copy(attackMs = it) },
    EffectParam(R.string.mix_comp_release, 10f..1000f, releaseMs) { copy(releaseMs = it) },
    EffectParam(R.string.mix_comp_makeup, 0f..24f, makeupDb) { copy(makeupDb = it) },
)

private fun AudioEffect.Reverb.reverbParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_reverb_room, UNIT_RANGE, room) { copy(room = it) },
    EffectParam(R.string.mix_wet, UNIT_RANGE, mix) { copy(mix = it) },
)

private fun AudioEffect.Delay.delayParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_delay_time, 1f..2000f, timeMs) { copy(timeMs = it) },
    EffectParam(R.string.mix_delay_feedback, FEEDBACK_RANGE, feedback) { copy(feedback = it) },
    EffectParam(R.string.mix_wet, UNIT_RANGE, mix) { copy(mix = it) },
)

private fun AudioEffect.Chorus.chorusParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_mod_rate, RATE_RANGE, rateHz) { copy(rateHz = it) },
    EffectParam(R.string.mix_mod_depth, 0f..20f, depthMs) { copy(depthMs = it) },
    EffectParam(R.string.mix_wet, UNIT_RANGE, mix) { copy(mix = it) },
)

private fun AudioEffect.Flanger.flangerParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_mod_rate, RATE_RANGE, rateHz) { copy(rateHz = it) },
    EffectParam(R.string.mix_mod_depth, 0f..10f, depthMs) { copy(depthMs = it) },
    EffectParam(R.string.mix_delay_feedback, FEEDBACK_RANGE, feedback) { copy(feedback = it) },
    EffectParam(R.string.mix_wet, UNIT_RANGE, mix) { copy(mix = it) },
)

private fun AudioEffect.Distortion.distortionParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_distortion_drive, 1f..20f, drive) { copy(drive = it) },
    EffectParam(R.string.mix_wet, UNIT_RANGE, mix) { copy(mix = it) },
)

private fun AudioEffect.Denoise.denoiseParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_denoise_tonal, 0f..200f, tonalHz) { copy(tonalHz = it) },
    EffectParam(R.string.mix_denoise_rumble, 20f..200f, rumbleCutoffHz) { copy(rumbleCutoffHz = it) },
    EffectParam(R.string.mix_denoise_broadband, UNIT_RANGE, broadband) { copy(broadband = it) },
)

private fun AudioEffect.Limiter.limiterParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_limiter_ceiling, -30f..0f, ceilingDb) { copy(ceilingDb = it) },
    EffectParam(R.string.mix_comp_release, 1f..1000f, releaseMs) { copy(releaseMs = it) },
)

private fun AudioEffect.StereoWidth.stereoWidthParams(): List<EffectParam> = listOf(
    EffectParam(R.string.mix_stereo_width, 0f..2f, width) { copy(width = it) },
)
