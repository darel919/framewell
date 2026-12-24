package app.framewell

import android.app.Application
import app.framewell.diagnostics.Diagnostics
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

class FramewellApp : Application() {
    private val foregroundState = MutableStateFlow(false)
    val foreground: StateFlow<Boolean> = foregroundState.asStateFlow()
    val diagnostics by lazy { Diagnostics(this) { foregroundState.value = it } }

    override fun onCreate() {
        super.onCreate()
        diagnostics.start()
    }
}
