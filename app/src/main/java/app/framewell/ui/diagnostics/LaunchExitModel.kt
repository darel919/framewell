package app.framewell.ui.diagnostics

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import app.framewell.FramewellApp
import app.framewell.diagnostics.ExitCause
import app.framewell.diagnostics.LastExit
import app.framewell.diagnostics.isAppFault
import app.framewell.diagnostics.reopensAutomatically
import app.framewell.library.ProjectLibrary
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

internal data class LaunchNotice(val cause: ExitCause, val held: Boolean, val reopened: Boolean)

internal class LaunchExitModel(application: Application) : AndroidViewModel(application) {
    private val diagnostics = (application as FramewellApp).diagnostics
    private val lastProject = ProjectLibrary(application).lastOpen
    private val mutableNotice = MutableStateFlow<LaunchNotice?>(null)

    val notice: StateFlow<LaunchNotice?> = mutableNotice.asStateFlow()

    init {
        viewModelScope.launch {
            val previous = diagnostics.awaitPreviousExit()
            mutableNotice.value = previous?.let { noticeFor(it) }
        }
    }

    fun dismiss() {
        mutableNotice.value = null
    }

    private suspend fun noticeFor(exit: LastExit): LaunchNotice? = withContext(Dispatchers.IO) {
        val held = lastProject != null && !exit.reopensAutomatically
        val reopened = lastProject != null && !held
        if (exit.cause.isAppFault || held) LaunchNotice(exit.cause, held, reopened) else null
    }
}
