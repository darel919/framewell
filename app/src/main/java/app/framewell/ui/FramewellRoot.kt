package app.framewell.ui

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.framewell.device.response.cache.CacheRelease
import app.framewell.editor.EditorViewModel
import app.framewell.ui.diagnostics.LaunchExitNotice
import app.framewell.ui.editor.EditorScreen
import app.framewell.ui.feedback.MessageHost
import app.framewell.ui.library.LibraryScreen
import app.framewell.ui.portable.ProjectFileImports
import app.framewell.ui.settings.SettingsScreen
import app.framewell.ui.theme.FramewellTheme
import app.framewell.ui.update.UpdatePrompt

@Composable
fun FramewellRoot(incomingProjectFile: Uri?, onProjectFileAccepted: () -> Unit) {
    FramewellTheme {
        val editor: EditorViewModel = viewModel()
        val state by editor.state.collectAsStateWithLifecycle()
        val directory = state.directory
        var settingsOpen by rememberSaveable { mutableStateOf(false) }
        val snackbars = remember { SnackbarHostState() }
        BackHandler(enabled = settingsOpen) { settingsOpen = false }
        DisposableEffect(directory) {
            onDispose { if (directory != null) CacheRelease.projectClosed() }
        }
        Box(Modifier.fillMaxSize()) {
            when {
                settingsOpen -> SettingsScreen(editor, onBack = { settingsOpen = false })
                directory != null -> EditorScreen(editor, directory, onOpenSettings = { settingsOpen = true })
                else -> LibraryScreen(editor, onOpenSettings = { settingsOpen = true })
            }
            SnackbarHost(snackbars, Modifier.align(Alignment.BottomCenter).navigationBarsPadding())
            MessageHost(editor, snackbars)
            ProjectFileImports(editor, incomingProjectFile, onProjectFileAccepted)
            UpdatePrompt(editor)
            LaunchExitNotice(editor)
        }
    }
}
