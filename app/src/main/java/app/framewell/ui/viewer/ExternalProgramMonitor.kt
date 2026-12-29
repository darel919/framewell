package app.framewell.ui.viewer

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import app.framewell.editor.EditorViewModel
import app.framewell.model.Project
import app.framewell.monitor.ProgramMonitor
import java.io.File
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

internal val LocalProgramMonitor = staticCompositionLocalOf<ProgramMonitor?> { null }

@Composable
internal fun ExternalProgramMonitor(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    content: @Composable () -> Unit,
) {
    val activity = LocalActivity.current
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    val monitor = remember(activity, preview) { mutableStateOf<ProgramMonitor?>(null) }
    DisposableEffect(activity, lifecycle, preview) {
        if (activity == null) return@DisposableEffect onDispose {}
        val controller = ProgramMonitor(
            activity = activity,
            gpuSink = preview.openGl::monitor,
            softwareHdr = preview.softwareHdrRequest,
            latestSoftwareFrame = { preview.programSoftwareFrame.value },
            playheadUs = { preview.positionUs.value },
            externalProgramReason = preview.externalProgramReason,
            localTiming = preview.frameTiming,
            blackout = preview.programBlackout,
            storeBlackout = { preview.programBlackout = it },
        )
        monitor.value = controller
        val observer = LifecycleEventObserver { _, _ ->
            controller.resume(lifecycle.currentState.isAtLeast(Lifecycle.State.RESUMED))
        }
        lifecycle.addObserver(observer)
        controller.resume(lifecycle.currentState.isAtLeast(Lifecycle.State.RESUMED))
        onDispose {
            lifecycle.removeObserver(observer)
            controller.close()
            preview.setExternalProgram(false, null)
            monitor.value = null
        }
    }

    LaunchedEffect(editor, preview, monitor.value) {
        preview.bind(editor)
        val controller = monitor.value ?: return@LaunchedEffect
        launch { preview.programSoftwareFrame.collect { controller.softwareFrame(it) } }
        launch {
            controller.state.map { state ->
                val active = state?.show == true
                active to state?.outputSize?.getOrNull(1)?.takeIf { active }
            }.distinctUntilChanged().collect { (active, outputHeight) ->
                preview.setExternalProgram(active, outputHeight)
            }
        }
        combine(
            editor.state,
            preview.softwareActive,
            preview.openGl.active,
            preview.externalSoftwareActive,
            preview.externalProgramReason,
        ) { state, software, gpu, externalSoftware, reason ->
            val programSoftware = externalSoftware || (software && reason == null)
            ProgramInput(state.directory, state.view, programSoftware, gpu && reason == null)
        }.distinctUntilChanged().collect { controller.program(it.directory, it.project, it.software, it.gpu) }
    }

    CompositionLocalProvider(LocalProgramMonitor provides monitor.value, content = content)
}

private data class ProgramInput(val directory: File?, val project: Project, val software: Boolean, val gpu: Boolean)
