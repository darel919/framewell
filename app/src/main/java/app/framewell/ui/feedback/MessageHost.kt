package app.framewell.ui.feedback

import androidx.compose.material3.AlertDialog
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import kotlinx.coroutines.launch

@Composable
fun MessageHost(editor: EditorViewModel, snackbars: SnackbarHostState) {
    var blocker by remember { mutableStateOf<UserMessage.Blocker?>(null) }
    val scope = rememberCoroutineScope()
    LaunchedEffect(editor) {
        editor.messages.collect { message ->
            when (message) {
                is UserMessage.Toast -> scope.launch { snackbars.showSnackbar(message.text) }
                is UserMessage.Blocker -> blocker = message
            }
        }
    }
    blocker?.let { current -> BlockerDialog(current) { blocker = null } }
}

@Composable
private fun BlockerDialog(blocker: UserMessage.Blocker, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(blocker.title, modifier = Modifier.semantics { heading() }) },
        text = { Text(blocker.detail) },
        confirmButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_ok)) } },
    )
}
