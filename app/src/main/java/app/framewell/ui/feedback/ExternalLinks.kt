package app.framewell.ui.feedback

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import app.framewell.R
import app.framewell.editor.EditorViewModel

fun openExternal(context: Context, editor: EditorViewModel, intent: Intent) {
    try {
        context.startActivity(intent)
    } catch (error: ActivityNotFoundException) {
        reportFailure(context, editor, R.string.open_link_failed, error)
    }
}
