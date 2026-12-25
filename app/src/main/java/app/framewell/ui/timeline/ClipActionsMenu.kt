package app.framewell.ui.timeline

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.size
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.ui.controls.ToolbarItem

fun selectsOnLongPress(selectedIds: Set<String>, clipId: String): Boolean = clipId !in selectedIds

fun selectForClipActions(clip: Clip, ts: TimelineState, actions: TimelineActions) {
    if (selectsOnLongPress(ts.selectedIds, clip.id)) actions.tapClip(clip)
}

@Composable
fun ClipActionsMenu(
    clip: Clip,
    project: Project,
    ts: TimelineState,
    actions: TimelineActions,
    expanded: Boolean,
    onDismiss: () -> Unit,
) {
    val relink = rememberClipRelink(actions)
    val items = clipActionItems(project, clip, ts, actions, relink)
    DropdownMenu(expanded = expanded, onDismissRequest = onDismiss) {
        items.forEach { item ->
            DropdownMenuItem(
                text = { Text(item.label) },
                leadingIcon = { Icon(item.icon, contentDescription = null, modifier = Modifier.size(18.dp)) },
                enabled = item.enabled,
                onClick = {
                    onDismiss()
                    item.onClick()
                },
            )
        }
    }
}

@Composable
fun rememberClipRelink(actions: TimelineActions): (String) -> Unit {
    var target by rememberSaveable { mutableStateOf<String?>(null) }
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        val mediaId = target ?: return@rememberLauncherForActivityResult
        if (uri != null) actions.relink(mediaId, uri)
    }
    return { mediaId ->
        target = mediaId
        picker.launch(arrayOf("*/*"))
    }
}
