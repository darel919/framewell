package app.framewell

import android.view.Window
import android.view.WindowManager
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import app.framewell.export.ExportService
import app.framewell.export.ExportState
import kotlin.time.Duration.Companion.minutes
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

private val IDLE_TIMEOUT = 10.minutes

internal class ScreenAwake(private val window: Window) {
    private val interactions = MutableStateFlow(0L)

    fun touch() {
        interactions.value++
    }

    fun attach(owner: LifecycleOwner) {
        val exporting = ExportService.state.map { it is ExportState.Running }.distinctUntilChanged()
        owner.lifecycleScope.launch {
            owner.repeatOnLifecycle(Lifecycle.State.STARTED) {
                combine(interactions, exporting) { _, busy -> busy }.collectLatest(::holdWhileActive)
            }
        }
    }

    private suspend fun holdWhileActive(busy: Boolean) {
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        if (busy) return
        delay(IDLE_TIMEOUT)
        window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }
}
