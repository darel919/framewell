package app.framewell.ui.viewer

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsDraggedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.model.Project
import app.framewell.render.health.isHeldAt
import app.framewell.render.visual.GradeUnavailable
import app.framewell.ui.theme.FramewellDark
import app.framewell.ui.viewer.guides.GuideOverlay
import kotlinx.coroutines.delay

private const val CONTROLS_HIDE_MS = 3_000L

@Composable
fun TheatreMode(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    onExit: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by editor.state.collectAsStateWithLifecycle()
    BackHandler(onBack = onExit)
    ImmersiveSystemBars()
    TheatreBrightness()
    MaterialTheme(colorScheme = FramewellDark) {
        CompositionLocalProvider(LocalContentColor provides MaterialTheme.colorScheme.onBackground) {
            TheatreScreen(state.view, state.proxyWarnings, preview, onExit, modifier)
        }
    }
}

@Composable
private fun TheatreScreen(
    project: Project,
    warnings: ProxyWarnings,
    preview: PreviewViewModel,
    onExit: () -> Unit,
    modifier: Modifier,
) {
    val playing by preview.playing.collectAsStateWithLifecycle()
    val playhead by preview.positionUs.collectAsStateWithLifecycle()
    val guides by preview.guides.collectAsStateWithLifecycle()
    val software by preview.softwareActive.collectAsStateWithLifecycle()
    val softwareFrame by preview.softwareFrame.collectAsStateWithLifecycle()
    val native by preview.openGl.active.collectAsStateWithLifecycle()
    val display by preview.display.collectAsStateWithLifecycle()
    val unavailable by preview.unavailableSpans.collectAsStateWithLifecycle()
    val held by preview.heldSpans.collectAsStateWithLifecycle()
    val graded by GradeUnavailable.unavailableClipIds.collectAsStateWithLifecycle()
    val softwareGrade = software && softwareFrame?.takeIf { it.project == project }?.gradeUnavailable == true
    val status = rememberViewerStatus(
        project,
        ViewerInput(
            software = software,
            media3 = !software && !native,
            display = display,
            proxies = playing,
            gradeUnavailable = graded.isNotEmpty() || softwareGrade || isEffectsUnavailableAt(unavailable, playhead),
        ),
    )
    val scrubSource = remember { MutableInteractionSource() }
    val scrubbing by scrubSource.collectIsDraggedAsState()
    var wakeCount by remember { mutableIntStateOf(0) }
    val controlsShown = rememberControlsShown(wakeCount, scrubbing)
    Box(
        modifier = modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .pointerInput(Unit) { observePresses { wakeCount++ } },
    ) {
        val picture = Modifier.align(Alignment.Center).aspectRatio(pictureAspectRatio(project.width, project.height))
        PreviewPicture(preview = preview, modifier = picture)
        if (isHeldAt(held, playhead)) HeldValueCover(picture)
        GuideOverlay(guides, project.width, project.height)
        ViewerStatusLine(
            status,
            Modifier.align(Alignment.TopStart).padding(16.dp),
            proxyWarning = proxyWarningAt(warnings.spans, playhead),
        )
        if (software && softwareFrame?.takeIf { it.project == project }?.matteUnavailable == true) {
            EffectsUnavailableNotice(Modifier.align(Alignment.BottomEnd).padding(16.dp), R.string.matting_preview_unavailable)
        }
        if (controlsShown) {
            TheatreControls(
                timecode = formatTimecode(playhead, project.frameRate),
                playing = playing,
                playheadUs = playhead,
                durationUs = project.durationUs,
                scrubSource = scrubSource,
                onToggle = preview::togglePlayback,
                onSeek = preview::seekTo,
                onExit = onExit,
            )
        }
    }
}

@Composable
private fun rememberControlsShown(wakeCount: Int, scrubbing: Boolean): Boolean {
    var shown by remember { mutableStateOf(true) }
    LaunchedEffect(wakeCount, scrubbing) {
        shown = true
        if (!scrubbing) {
            delay(CONTROLS_HIDE_MS)
            shown = false
        }
    }
    return shown
}

private suspend fun PointerInputScope.observePresses(onPress: () -> Unit) {
    awaitPointerEventScope {
        while (true) {
            if (awaitPointerEvent(PointerEventPass.Initial).type == PointerEventType.Press) onPress()
        }
    }
}
