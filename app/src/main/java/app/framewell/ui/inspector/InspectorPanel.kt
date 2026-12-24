package app.framewell.ui.inspector

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import java.io.File

@Composable
fun InspectorPanel(editor: EditorViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val clip = state.selectedClip
    if (clip == null) {
        EmptyInspector(modifier)
    } else {
        ClipInspector(clip, state.directory, editor, modifier)
    }
}

@Composable
private fun EmptyInspector(modifier: Modifier) {
    Box(modifier.fillMaxSize().padding(16.dp), contentAlignment = Alignment.Center) {
        Text(
            stringResource(R.string.inspector_empty),
            style = MaterialTheme.typography.bodyMedium,
            textAlign = TextAlign.Center,
        )
    }
}

@Composable
private fun ClipInspector(clip: Clip, directory: File?, editor: EditorViewModel, modifier: Modifier) {
    val edit: ClipEdit = { change -> editor.editClip(clip.id, change) }
    val untitled = stringResource(R.string.clip_untitled)
    Column(
        modifier = modifier.verticalScroll(rememberScrollState()).padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Text(
            clip.name.ifBlank { untitled },
            style = MaterialTheme.typography.titleMedium,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        TransformSection(clip, edit)
        when (clip.kind) {
            ClipKind.media -> MediaClipSections(clip, directory, editor, edit)
            ClipKind.adjustment -> LutSection(clip, directory, editor)
            ClipKind.title, ClipKind.caption -> TitleSection(clip, edit)
        }
        CompositeSection(clip, edit)
        ClipActionsSection(clip, editor)
    }
}

@Composable
private fun MediaClipSections(clip: Clip, directory: File?, editor: EditorViewModel, edit: ClipEdit) {
    SpeedSection(clip, editor, edit)
    AudioSection(clip, edit)
    ChromaKeySection(clip, edit)
    LutSection(clip, directory, editor)
}
