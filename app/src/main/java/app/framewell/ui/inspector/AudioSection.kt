package app.framewell.ui.inspector

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.time.secondsToUs
import app.framewell.ui.time.usToSeconds

@Composable
fun AudioSection(clip: Clip, hasEmbeddedSound: Boolean, edit: ClipEdit) {
    val maxFadeSeconds = usToSeconds(clip.durationUs).coerceAtLeast(0.1f)
    InspectorSection(R.string.inspector_audio) {
        if (hasEmbeddedSound) {
            SwitchRow(stringResource(R.string.audio_own_sound), !clip.detachedAudio) { on ->
                edit { it.copy(detachedAudio = !on) }
            }
        }
        ValueSlider(stringResource(R.string.audio_gain_label), clip.gainDb, -60f..12f) { v ->
            edit { it.copy(gainDb = v) }
        }
        ValueSlider(stringResource(R.string.audio_pan_label), clip.pan, -1f..1f) { v ->
            edit { it.copy(pan = v) }
        }
        ValueSlider(stringResource(R.string.audio_fade_in_label), usToSeconds(clip.fadeInUs), 0f..maxFadeSeconds) { v ->
            edit { it.copy(fadeInUs = secondsToUs(v)) }
        }
        ValueSlider(stringResource(R.string.audio_fade_out_label), usToSeconds(clip.fadeOutUs), 0f..maxFadeSeconds) { v ->
            edit { it.copy(fadeOutUs = secondsToUs(v)) }
        }
    }
}
