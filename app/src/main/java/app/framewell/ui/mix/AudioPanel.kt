package app.framewell.ui.mix

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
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
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.ClipKind
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.ui.viewer.PreviewViewModel

@Composable
fun AudioPanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val voiceover: VoiceoverViewModel = viewModel()
    val project = state.view
    val track = project.tracks.firstOrNull { it.id == state.selectedTrackId }
    val clip = state.selectedClip
    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(8.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        VoiceoverPanel(editor, preview, voiceover)
        TrackMixer(project, preview, editor)
        if (track != null && track.kind == TrackKind.audio) {
            TrackAudioSection(track, project, editor)
        }
        if (clip != null && clip.kind == ClipKind.media) {
            ClipAudioInspector(clip, project.mediaById(clip.mediaId), editor)
        }
    }
}

@Composable
private fun TrackAudioSection(track: Track, project: Project, editor: EditorViewModel) {
    Text(stringResource(R.string.mix_track_effects), style = MaterialTheme.typography.labelLarge)
    AudioEffectEditor(effects = track.effects) { transform ->
        editor.editTrack(track.id) { it.copy(effects = transform(it.effects)) }
    }
    DuckingControls(track, project) { transform -> editor.editTrack(track.id, transform) }
}
