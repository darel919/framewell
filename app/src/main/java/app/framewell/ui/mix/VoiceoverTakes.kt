package app.framewell.ui.mix

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.ui.viewer.formatTimecode

@Composable
internal fun VoiceoverTakes(project: Project, editor: EditorViewModel, enabled: Boolean, record: (String?) -> Unit) {
    var managingId by rememberSaveable(project.id, project.sequenceId) { mutableStateOf<String?>(null) }
    for (track in project.tracks) {
        for (clip in track.clips) {
            val group = clip.voiceover ?: continue
            TextButton(
                onClick = { managingId = clip.id },
                enabled = enabled && !track.locked,
                modifier = Modifier.heightIn(min = 48.dp),
            ) {
                Text(stringResource(
                    R.string.mix_voiceover_takes_at,
                    formatTimecode(group.anchorUs, project.frameRate),
                    group.takes.size,
                ))
            }
        }
    }
    val clip = project.clipById(managingId) ?: return
    VoiceoverTakeDialog(
        clip,
        enabled && project.trackOfClip(clip.id)?.locked == false,
        dismiss = { managingId = null },
        retake = {
            managingId = null
            record(clip.id)
        },
        edit = { command -> editor.applyTo(project.sequenceId, command) },
    )
}

@Composable
private fun VoiceoverTakeDialog(
    clip: Clip,
    enabled: Boolean,
    dismiss: () -> Unit,
    retake: () -> Unit,
    edit: (Command) -> Unit,
) {
    val group = clip.voiceover ?: return
    AlertDialog(
        onDismissRequest = dismiss,
        title = { Text(stringResource(R.string.mix_voiceover_takes)) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                group.takes.forEachIndexed { index, take ->
                    VoiceoverTakeRow(clip, take.mediaId, index + 1, enabled, edit)
                }
            }
        },
        confirmButton = {
            TextButton(onClick = retake, enabled = enabled, modifier = Modifier.heightIn(min = 48.dp)) {
                Text(stringResource(R.string.mix_voiceover_retake))
            }
        },
        dismissButton = {
            TextButton(onClick = dismiss, modifier = Modifier.heightIn(min = 48.dp)) {
                Text(stringResource(R.string.mix_voiceover_take_done))
            }
        },
    )
}

@Composable
private fun VoiceoverTakeRow(clip: Clip, id: String, number: Int, enabled: Boolean, edit: (Command) -> Unit) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        if (clip.mediaId == id) {
            Text(
                stringResource(R.string.mix_voiceover_take_selected, number),
                modifier = Modifier.weight(1f).padding(horizontal = 12.dp),
            )
        } else {
            TextButton(
                onClick = { edit(Command.SelectVoiceoverTake(clip.id, id)) },
                enabled = enabled,
                modifier = Modifier.weight(1f).heightIn(min = 48.dp),
            ) {
                Text(stringResource(R.string.mix_voiceover_take_choose, number))
            }
        }
        IconButton(
            onClick = { edit(Command.DeleteVoiceoverTake(clip.id, id)) },
            enabled = enabled,
            modifier = Modifier.sizeIn(minWidth = 48.dp, minHeight = 48.dp),
        ) {
            Icon(Icons.Filled.Delete, contentDescription = stringResource(R.string.mix_voiceover_take_delete, number))
        }
    }
}
