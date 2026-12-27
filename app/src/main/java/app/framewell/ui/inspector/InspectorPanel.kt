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
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.TrackKind
import app.framewell.ui.viewer.PreviewViewModel

@Composable
fun InspectorPanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val clip = state.selectedClip
    if (clip == null) {
        EmptyInspector(modifier)
    } else {
        val media = state.view.mediaById(clip.mediaId)
        val hasEmbeddedSound = state.view.trackOfClip(clip.id)?.kind == TrackKind.video && media?.hasAudio == true
        ClipInspector(clip, media, hasEmbeddedSound, editor, preview, modifier)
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
private fun ClipInspector(
    clip: Clip,
    media: Media?,
    hasEmbeddedSound: Boolean,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    modifier: Modifier,
) {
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
            ClipKind.media -> MediaClipSections(clip, media, hasEmbeddedSound, editor, preview, edit)
            ClipKind.adjustment -> Unit
            ClipKind.generator -> GeneratorSection(clip, edit)
            ClipKind.title, ClipKind.caption -> TitleSection(clip, edit)
        }
        CompositeSection(clip, edit)
        ClipActionsSection(clip, editor)
    }
}

@Composable
private fun MediaClipSections(
    clip: Clip,
    media: Media?,
    hasEmbeddedSound: Boolean,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    edit: ClipEdit,
) {
    StabiliseSection(clip, media, editor)
    MattingSection(clip, media, editor)
    if (media?.kind == MediaKind.video) SourceInputSection(clip, media, editor)
    if (media?.kind == MediaKind.image) StillInputSection(clip, media)
    SourceProfileSection(clip, editor)
    SpeedSection(clip, media, editor, preview, edit)
    AudioSection(clip, hasEmbeddedSound, edit)
    ChromaKeySection(clip, edit)
}
