package app.framewell.ui.settings

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.ProjectCommand
import app.framewell.model.Renderer
import app.framewell.playback.RendererChoice
import app.framewell.playback.rendererChoices
import app.framewell.ui.viewer.rendererDetail
import app.framewell.ui.viewer.rendererLabel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
fun ProjectRendererSection(editor: EditorViewModel) {
    val state by editor.state.collectAsStateWithLifecycle()
    if (state.directory != null) RendererSettings(editor, state.view.renderer)
}

@Composable
private fun RendererSettings(editor: EditorViewModel, selected: Renderer) {
    val choices by produceState(initialValue = emptyList<RendererChoice>()) {
        value = withContext(Dispatchers.Default) { rendererChoices() }
    }
    SettingsSection(R.string.renderer_section_title) {
        choices.forEach { choice ->
            RendererRow(choice, selected = choice.renderer == selected) {
                editor.applyProject(ProjectCommand.SetRenderer(choice.renderer))
            }
        }
    }
}

@Composable
private fun RendererRow(choice: RendererChoice, selected: Boolean, onSelect: () -> Unit) {
    val colour = if (choice.available) {
        MaterialTheme.colorScheme.onSurface
    } else {
        MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.38f)
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .defaultMinSize(minHeight = 48.dp)
            .selectable(selected = selected, enabled = choice.available, role = Role.RadioButton, onClick = onSelect),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = null, enabled = choice.available)
        Column(modifier = Modifier.padding(start = 8.dp)) {
            Text(stringResource(rendererLabel(choice.renderer)), style = MaterialTheme.typography.bodyLarge, color = colour)
            supportingText(choice)?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = colour) }
        }
    }
}

@Composable
private fun supportingText(choice: RendererChoice): String? {
    val reason = choice.reason
    if (reason != null) return stringResource(reasonLabel(reason))
    val detail = rendererDetail(choice.renderer) ?: return null
    return stringResource(detail)
}

@StringRes
private fun reasonLabel(reason: String): Int = when (reason) {
    "vulkanNotBuilt" -> R.string.renderer_reason_vulkan_not_built
    else -> R.string.error_unexpected
}
