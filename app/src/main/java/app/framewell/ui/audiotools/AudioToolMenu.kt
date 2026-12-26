package app.framewell.ui.audiotools

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.SyncAlt
import androidx.compose.material.icons.filled.VolumeOff
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.ui.controls.ToolbarItem

internal enum class AudioTool { RemoveSilences, SyncBySound }

private const val MIN_SYNC_TRACKS = 2

@Composable
internal fun audioToolItems(project: Project, selected: Clip?, onOpen: (AudioTool) -> Unit): List<ToolbarItem> {
    val removable = selected != null && hasAudio(project, selected)
    val syncable = audioCandidates(project).map { it.track.id }.distinct().size >= MIN_SYNC_TRACKS
    return listOf(
        ToolbarItem(
            Icons.Filled.VolumeOff,
            stringResource(R.string.audiotools_remove_silences),
            { onOpen(AudioTool.RemoveSilences) },
            enabled = removable,
        ),
        ToolbarItem(
            Icons.Filled.SyncAlt,
            stringResource(R.string.audiotools_sync_by_sound),
            { onOpen(AudioTool.SyncBySound) },
            enabled = syncable,
        ),
    )
}
