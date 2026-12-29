package app.framewell.ui.viewer

import android.content.pm.ActivityInfo
import android.hardware.display.DisplayManager
import android.view.Window
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalConfiguration
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.model.Project
import app.framewell.model.Renderer
import app.framewell.playback.RendererFailure

@Composable
internal fun HdrDisplay(project: Project, preview: PreviewViewModel) {
    val window = LocalActivity.current?.window ?: return
    val software by preview.softwareActive.collectAsStateWithLifecycle()
    val native by preview.openGl.active.collectAsStateWithLifecycle()
    val failure by preview.rendererFailure.collectAsStateWithLifecycle()
    val display by preview.display.collectAsStateWithLifecycle()
    val status = rememberViewerStatus(project, ViewerInput(software = software, display = display, media3 = !software && !native))
    DisplayRefresh(window, preview, software, failure, project.renderer)
    DisposableEffect(window, status.wantsHdrWindow) {
        window.colorMode = if (status.wantsHdrWindow) ActivityInfo.COLOR_MODE_HDR else ActivityInfo.COLOR_MODE_DEFAULT
        preview.openGl.requestHdr(status.wantsHdrWindow)
        preview.reportDisplay(readDisplayFacts(window))
        onDispose { window.colorMode = ActivityInfo.COLOR_MODE_DEFAULT }
    }
}

@Composable
private fun DisplayRefresh(
    window: Window,
    preview: PreviewViewModel,
    software: Boolean,
    failure: RendererFailure?,
    renderer: Renderer,
) {
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    val configuration = LocalConfiguration.current
    LaunchedEffect(window, software, failure, renderer, configuration) { preview.reportDisplay(readDisplayFacts(window)) }
    DisposableEffect(window, lifecycle) {
        val refresh = { preview.reportDisplay(readDisplayFacts(window)) }
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) refresh()
        }
        val manager = window.decorView.context.getSystemService(DisplayManager::class.java)
        val listener = object : DisplayManager.DisplayListener {
            override fun onDisplayAdded(displayId: Int) = refresh()

            override fun onDisplayRemoved(displayId: Int) = refresh()

            override fun onDisplayChanged(displayId: Int) = refresh()
        }
        lifecycle.addObserver(observer)
        manager.registerDisplayListener(listener, null)
        onDispose {
            lifecycle.removeObserver(observer)
            manager.unregisterDisplayListener(listener)
        }
    }
}

private fun readDisplayFacts(window: Window): DisplayFacts = DisplayFacts(
    hdrTypes = window.decorView.display?.hdrCapabilities?.supportedHdrTypes?.toList(),
    windowHdr = window.colorMode == ActivityInfo.COLOR_MODE_HDR,
)
