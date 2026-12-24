package app.framewell.ui.media

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.ui.controls.IconActionButton
import app.framewell.ui.mediapool.MediaPoolPanel
import app.framewell.ui.viewer.SourceViewer

@Composable
fun MediaScreen(editor: EditorViewModel, onClose: () -> Unit, modifier: Modifier = Modifier) {
    var selectedId by rememberSaveable { mutableStateOf<String?>(null) }
    BackHandler(onBack = onClose)
    Surface(modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize()) {
            MediaScreenTopBar(onClose)
            MediaScreenBody(
                pool = { MediaPoolPanel(editor, selectedId, { selectedId = it }) },
                monitor = { SourceViewer(editor, selectedId) },
                modifier = Modifier.weight(1f),
            )
        }
    }
}

@Composable
private fun MediaScreenTopBar(onClose: () -> Unit) {
    TopAppBar(
        title = { Text(stringResource(R.string.media_screen_title)) },
        navigationIcon = {
            IconActionButton(
                icon = Icons.AutoMirrored.Filled.ArrowBack,
                name = stringResource(R.string.media_back_name),
                detail = stringResource(R.string.media_back_detail),
                onClick = onClose,
            )
        },
    )
}
