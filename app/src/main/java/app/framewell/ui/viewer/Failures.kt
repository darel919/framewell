package app.framewell.ui.viewer

import android.content.Context
import app.framewell.FramewellApp
import app.framewell.diagnostics.LogLevel

fun Context.logFailure(title: String, error: Throwable) {
    (applicationContext as FramewellApp).diagnostics.record(LogLevel.ERROR, "viewer", "$title: $error")
}
