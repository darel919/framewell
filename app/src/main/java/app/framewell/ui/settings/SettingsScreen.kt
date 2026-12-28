package app.framewell.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.ui.controls.IconActionButton
import app.framewell.ui.diagnostics.DiagnosticsSection
import app.framewell.ui.recovery.RecoverySection

@Composable
fun SettingsScreen(editor: EditorViewModel, onBack: () -> Unit, modifier: Modifier = Modifier) {
    val state by editor.state.collectAsStateWithLifecycle()
    Scaffold(
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.settings_title)) },
                navigationIcon = {
                    IconActionButton(
                        icon = Icons.AutoMirrored.Filled.ArrowBack,
                        name = stringResource(R.string.settings_back_name),
                        detail = stringResource(R.string.settings_back_detail),
                        onClick = onBack,
                    )
                },
            )
        },
    ) { padding ->
        LazyColumn(
            modifier = Modifier.padding(padding),
            contentPadding = PaddingValues(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            item { ThemeSection() }
            item { NewVisualClipSizeSection(editor) }
            if (state.directory != null) item { ProjectRendererSection(editor) }
            item { SnapFeedbackSection() }
            item { TheatreBrightnessSection() }
            item { BenchmarkSection(editor) }
            item { StorageSection(editor) }
            item { RecoverySection(editor) }
            item { UpdateSection(editor) }
            item { DiagnosticsSection(editor) }
        }
    }
}
