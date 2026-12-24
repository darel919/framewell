package app.framewell.ui.viewer

import android.content.Context
import app.framewell.FramewellApp

fun Context.logFailure(title: String, error: Throwable) {
    (applicationContext as FramewellApp).logs.record(title, error.toString())
}
