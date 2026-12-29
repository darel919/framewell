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
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.NewVisualClipSizePreferences
import app.framewell.engine.ProjectCommand
import app.framewell.model.NewVisualClipSize

@Composable
fun NewVisualClipSizeSection(editor: EditorViewModel) {
    val state by editor.state.collectAsStateWithLifecycle()
    val context = LocalContext.current.applicationContext
    val preferences = remember(context) { NewVisualClipSizePreferences(context) }
    var appDefault by remember(preferences) { mutableStateOf(preferences.size) }

    SettingsSection(R.string.new_visual_clip_size_title) {
        Text(stringResource(R.string.new_visual_clip_size_default_label), style = MaterialTheme.typography.titleSmall)
        AppDefaultSizeChoices(appDefault) {
            appDefault = it
            preferences.size = it
        }

        if (state.directory != null) {
            Text(stringResource(R.string.new_visual_clip_size_project_label), style = MaterialTheme.typography.titleSmall)
            ProjectSizeChoices(state.view.newVisualClipSize, !state.session.readOnly, editor)
        }
    }
}

@Composable
private fun AppDefaultSizeChoices(selected: NewVisualClipSize, onSelect: (NewVisualClipSize) -> Unit) {
    SizeChoice(R.string.new_visual_clip_size_fit, R.string.new_visual_clip_size_fit_detail, selected == NewVisualClipSize.fit) {
        onSelect(NewVisualClipSize.fit)
    }
    SizeChoice(R.string.new_visual_clip_size_fill, R.string.new_visual_clip_size_fill_detail, selected == NewVisualClipSize.fillFrame) {
        onSelect(NewVisualClipSize.fillFrame)
    }
    SizeChoice(R.string.new_visual_clip_size_original, R.string.new_visual_clip_size_original_detail, selected == NewVisualClipSize.originalSize) {
        onSelect(NewVisualClipSize.originalSize)
    }
    SizeChoice(
        R.string.new_visual_clip_size_blurred,
        R.string.new_visual_clip_size_blurred_detail,
        selected == NewVisualClipSize.blurredBackground,
    ) {
        onSelect(NewVisualClipSize.blurredBackground)
    }
}

@Composable
private fun ProjectSizeChoices(
    selected: NewVisualClipSize?,
    enabled: Boolean,
    editor: EditorViewModel,
) {
    SizeChoice(
        R.string.new_visual_clip_size_use_app_default,
        R.string.new_visual_clip_size_use_app_default_detail,
        selected == null,
        enabled,
    ) {
        editor.applyProject(ProjectCommand.SetNewVisualClipSize(null))
    }
    ProjectSizeChoice(NewVisualClipSize.fit, R.string.new_visual_clip_size_fit, R.string.new_visual_clip_size_fit_detail, selected, enabled, editor)
    ProjectSizeChoice(NewVisualClipSize.fillFrame, R.string.new_visual_clip_size_fill, R.string.new_visual_clip_size_fill_detail, selected, enabled, editor)
    ProjectSizeChoice(NewVisualClipSize.originalSize, R.string.new_visual_clip_size_original, R.string.new_visual_clip_size_original_detail, selected, enabled, editor)
    ProjectSizeChoice(
        NewVisualClipSize.blurredBackground,
        R.string.new_visual_clip_size_blurred,
        R.string.new_visual_clip_size_blurred_detail,
        selected,
        enabled,
        editor,
    )
}

@Composable
private fun ProjectSizeChoice(
    size: NewVisualClipSize,
    @StringRes label: Int,
    @StringRes detail: Int,
    selected: NewVisualClipSize?,
    enabled: Boolean,
    editor: EditorViewModel,
) {
    SizeChoice(label, detail, selected == size, enabled) {
        editor.applyProject(ProjectCommand.SetNewVisualClipSize(size))
    }
}

@Composable
private fun SizeChoice(
    @StringRes label: Int,
    @StringRes detail: Int,
    selected: Boolean,
    enabled: Boolean = true,
    onSelect: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .defaultMinSize(minHeight = 48.dp)
            .selectable(selected = selected, enabled = enabled, role = Role.RadioButton, onClick = onSelect),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = null, enabled = enabled)
        Column(modifier = Modifier.padding(start = 8.dp)) {
            Text(stringResource(label), style = MaterialTheme.typography.bodyLarge)
            Text(stringResource(detail), style = MaterialTheme.typography.bodySmall)
        }
    }
}
