package app.framewell.ui.feedback

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.export.ExportService
import app.framewell.export.ExportState
import app.framewell.ui.export.ExportFailureDialog
import kotlinx.coroutines.launch

private val DetailMaxHeight = 360.dp

@Composable
fun MessageHost(editor: EditorViewModel, snackbars: SnackbarHostState) {
    val context = LocalContext.current
    val blockers = remember { mutableStateListOf<UserMessage.Blocker>() }
    val scope = rememberCoroutineScope()
    LaunchedEffect(editor) {
        editor.messages.collect { message ->
            when (message) {
                is UserMessage.Toast -> scope.launch { snackbars.showSnackbar(message.text) }
                is UserMessage.Blocker -> blockers.add(message)
            }
        }
    }
    LaunchedEffect(Unit) {
        ExportService.state.collect { state ->
            exportFailureMessage(context, state)?.let { blockers.add(it) }
        }
    }
    val export by ExportService.state.collectAsStateWithLifecycle()
    val failure = (export as? ExportState.Paused)?.failure
    if (failure != null) ExportFailureDialog(failure)
    blockers.firstOrNull()?.let { current ->
        BlockerDialog(current) { blockers.remove(current) }
    }
}

@Composable
private fun BlockerDialog(blocker: UserMessage.Blocker, onAcknowledge: () -> Unit) {
    AlertDialog(
        onDismissRequest = {},
        properties = DialogProperties(dismissOnBackPress = false, dismissOnClickOutside = false),
        title = { Text(blocker.title, modifier = Modifier.semantics { heading() }) },
        text = {
            Column(Modifier.heightIn(max = DetailMaxHeight).verticalScroll(rememberScrollState())) {
                Text(blocker.detail)
            }
        },
        confirmButton = {
            TextButton(onClick = onAcknowledge) { Text(stringResource(R.string.feedback_acknowledge)) }
        },
    )
}
