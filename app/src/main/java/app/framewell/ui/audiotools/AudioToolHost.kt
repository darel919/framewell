package app.framewell.ui.audiotools

import androidx.compose.runtime.Composable
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.Project

@Composable
internal fun AudioToolHost(
    tool: AudioTool,
    project: Project,
    selected: Clip?,
    selectedIds: Set<String>,
    onApply: (List<Command>) -> Unit,
    onDismiss: () -> Unit,
) {
    when (tool) {
        AudioTool.RemoveSilences -> {
            val clip = selected ?: return
            val media = project.mediaById(clip.mediaId)?.takeIf { it.hasAudio } ?: return
            RemoveSilencesDialog(project, clip, media, onApply, onDismiss)
        }
        AudioTool.SyncBySound -> SyncBySoundDialog(project, selectedIds, selected?.id, onApply, onDismiss)
    }
}
