package app.framewell.ui.mix

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.ui.inspector.editClip
import app.framewell.ui.viewer.ParamSlider
import app.framewell.ui.viewer.formatDecimal

internal val CLIP_GAIN_RANGE = -60f..12f
private val PAN_RANGE = -1f..1f
private const val MAX_FADE_MS = 5000f
private const val US_PER_MS = 1000f

@Composable
fun ClipAudioInspector(clip: Clip, media: Media?, editor: EditorViewModel) {
    ParamSlider(
        label = stringResource(R.string.mix_clip_gain),
        value = clip.gainDb,
        range = CLIP_GAIN_RANGE,
        format = ::formatDecimal,
        onCommit = { value -> editor.editClip(clip.id) { it.copy(gainDb = value) } },
    )
    ParamSlider(
        label = stringResource(R.string.mix_clip_pan),
        value = clip.pan,
        range = PAN_RANGE,
        format = ::formatDecimal,
        onCommit = { value -> editor.editClip(clip.id) { it.copy(pan = value) } },
    )
    FadeSliders(clip, editor)
    AudioEffectEditor(effects = clip.audioEffects) { transform ->
        editor.editClip(clip.id) { it.copy(audioEffects = transform(it.audioEffects)) }
    }
    LoudnessRow(clip, media, editor)
}

@Composable
private fun FadeSliders(clip: Clip, editor: EditorViewModel) {
    val fadeRange = 0f..MAX_FADE_MS.coerceAtMost((clip.durationUs / US_PER_MS).coerceAtLeast(1f))
    ParamSlider(
        label = stringResource(R.string.mix_fade_in),
        value = clip.fadeInUs / US_PER_MS,
        range = fadeRange,
        format = ::formatDecimal,
        onCommit = { value ->
            editor.editClip(clip.id) { it.copy(fadeInUs = (value * US_PER_MS).toLong().coerceIn(0L, it.durationUs)) }
        },
    )
    ParamSlider(
        label = stringResource(R.string.mix_fade_out),
        value = clip.fadeOutUs / US_PER_MS,
        range = fadeRange,
        format = ::formatDecimal,
        onCommit = { value ->
            editor.editClip(clip.id) { it.copy(fadeOutUs = (value * US_PER_MS).toLong().coerceIn(0L, it.durationUs)) }
        },
    )
}
