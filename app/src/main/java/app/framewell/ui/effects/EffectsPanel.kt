package app.framewell.ui.effects

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.TrackKind
import app.framewell.ui.inspector.LutSection
import java.io.File

@Composable
fun EffectsPanel(editor: EditorViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val clip = state.selectedClip
    val visual = clip?.takeIf { it.kind == ClipKind.media || it.kind == ClipKind.adjustment }
    val videoLayer = clip?.takeIf { state.view.trackOfClip(it.id)?.kind == TrackKind.video }
    Column(
        modifier = modifier.verticalScroll(rememberScrollState()).padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        AddAdjustmentButton(clip, editor)
        videoLayer?.let { TransitionsSection(it, editor) }
        visual?.let { ClipEffects(it, state.directory, editor) }
        if (visual == null && videoLayer == null) {
            Text(stringResource(R.string.effects_empty), style = MaterialTheme.typography.bodyMedium)
        }
    }
}

@Composable
private fun ClipEffects(clip: Clip, directory: File?, editor: EditorViewModel) {
    if (clip.kind == ClipKind.adjustment) LayerOpacity(clip, editor)
    LutSection(clip, directory, editor)
    FilmGrainSection(clip, editor)
}
