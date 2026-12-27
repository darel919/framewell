package app.framewell.ui.inspector

import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.ml.matting.MattingStatus
import app.framewell.ml.matting.mattingStatus
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.TrackKind
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
internal fun MattingSection(clip: Clip, media: Media?, editor: EditorViewModel) {
    val state by editor.state.collectAsStateWithLifecycle()
    val view = state.view
    val track = view.trackOfClip(clip.id) ?: return
    if (track.kind != TrackKind.video) return
    if (media?.kind != MediaKind.video && clip.backgroundMatte == null) return

    val matte = clip.backgroundMatte
    val status by produceState<MattingStatus?>(null, media, matte) {
        value = null
        value = media?.let { withContext(Dispatchers.IO) { mattingStatus(it, matte) } }
    }
    var dialog by remember(view.sequenceId, clip.id) { mutableStateOf(false) }
    InspectorSection(R.string.matting_title) {
        if (matte != null && status?.ready != true) {
            Text(stringResource(R.string.matting_missing))
        }
        if (status?.eligible == false) {
            Text(stringResource(R.string.matting_source_limit))
        }
        if (status?.eligible == true) {
            Button(onClick = { dialog = true }, enabled = !track.locked, modifier = Modifier.heightIn(min = 48.dp)) {
                Text(stringResource(if (matte == null) R.string.matting_generate else R.string.matting_regenerate))
            }
        }
        if (matte != null) {
            TextButton(
                onClick = { editor.applyTo(view.sequenceId, Command.SetBackgroundMatte(clip.id, null)) },
                enabled = !track.locked,
                modifier = Modifier.heightIn(min = 48.dp),
            ) {
                Text(stringResource(R.string.matting_remove))
            }
        }
    }
    if (dialog && media != null) {
        MattingDialog(media, clip.id, view.sequenceId, editor) { dialog = false }
    }
}
