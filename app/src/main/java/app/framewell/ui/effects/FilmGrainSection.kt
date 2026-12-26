package app.framewell.ui.effects

import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.model.EffectDeclarations
import app.framewell.model.FilmGrain
import app.framewell.ui.controls.ValueSlider
import app.framewell.ui.inspector.ClipEdit
import app.framewell.ui.inspector.InspectorSection
import app.framewell.ui.inspector.editClip

@Composable
fun FilmGrainSection(clip: Clip, editor: EditorViewModel) {
    val edit: ClipEdit = { change -> editor.editClip(clip.id, change) }
    InspectorSection(R.string.effects_film_grain) {
        val grain = clip.filmGrain
        if (grain == null) {
            OutlinedButton(onClick = { edit { it.copy(filmGrain = FilmGrain()) } }) {
                Text(stringResource(R.string.effects_add_grain))
            }
        } else {
            GrainControls(grain, edit)
        }
    }
}

@Composable
private fun GrainControls(grain: FilmGrain, edit: ClipEdit) {
    ValueSlider(stringResource(R.string.effects_grain_amount), grain.amount, EffectDeclarations.Grain.amount.range) { value ->
        edit { it.copy(filmGrain = it.filmGrain?.copy(amount = value)) }
    }
    ValueSlider(stringResource(R.string.effects_grain_size), grain.size, EffectDeclarations.Grain.size.range) { value ->
        edit { it.copy(filmGrain = it.filmGrain?.copy(size = value)) }
    }
    ValueSlider(stringResource(R.string.effects_grain_color), grain.chroma, EffectDeclarations.Grain.chroma.range) { value ->
        edit { it.copy(filmGrain = it.filmGrain?.copy(chroma = value)) }
    }
    TextButton(onClick = { edit { it.copy(filmGrain = null) } }) {
        Text(stringResource(R.string.effects_remove_grain))
    }
}
