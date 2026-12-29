package app.framewell.ui.viewer

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import app.framewell.editor.EditorViewModel
import app.framewell.editor.SourceMatch

@Composable
internal fun rememberSourceMatch(editor: EditorViewModel, mediaId: String?, pending: SourceMatch?): SourceMatch? {
    var matched by remember { mutableStateOf<SourceMatch?>(null) }
    LaunchedEffect(mediaId) { matched = null }
    LaunchedEffect(pending) {
        pending?.let {
            matched = it
            editor.consumeSourceMatch()
        }
    }
    return matched
}
