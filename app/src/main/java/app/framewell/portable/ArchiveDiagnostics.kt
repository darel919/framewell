package app.framewell.portable

import android.content.Context
import app.framewell.FramewellApp
import app.framewell.diagnostics.LogLevel

internal fun Context.recordArchiveWarning(message: String) {
    (applicationContext as FramewellApp).diagnostics.record(LogLevel.WARN, "portable", message)
}
