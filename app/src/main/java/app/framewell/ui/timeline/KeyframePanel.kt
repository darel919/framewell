package app.framewell.ui.timeline

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Clip
import app.framewell.ui.timeline.keyframes.KeyframeContext
import app.framewell.ui.timeline.keyframes.KeyframeList
import app.framewell.ui.timeline.keyframes.KeyframeUiState
import app.framewell.ui.timeline.keyframes.frameDurationUs
import app.framewell.ui.viewer.PreviewViewModel

@Composable
fun KeyframePanel(editor: EditorViewModel, preview: PreviewViewModel, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    val clip = state.selectedClip
    Box(modifier.fillMaxSize().padding(8.dp)) {
        if (clip == null) {
            Text(stringResource(R.string.keyframe_no_clip), style = MaterialTheme.typography.bodyMedium)
        } else {
            KeyframeEditor(editor, preview, clip, frameDurationUs(state.view.fpsNum, state.view.fpsDen))
        }
    }
}

@Composable
private fun KeyframeEditor(editor: EditorViewModel, preview: PreviewViewModel, clip: Clip, frameUs: Long) {
    val playheadUs by preview.positionUs.collectAsStateWithLifecycle()
    val ui = remember(clip.id) { KeyframeUiState() }
    val context = KeyframeContext(
        editor = editor,
        preview = preview,
        clip = clip,
        playheadClipUs = playheadUs - clip.startUs,
        frameUs = frameUs,
        ui = ui,
    )
    KeyframeList(context)
}
