package app.framewell.ui.viewer

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.playback.coversUs
import app.framewell.render.visual.GradeUnavailable
import app.framewell.ui.viewer.guides.GuideOverlay
import app.framewell.ui.viewer.overlay.TitleOverlay

private val PictureBorderWidth = 1.dp

@Composable
fun ViewerPanel(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    onTheatre: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by editor.state.collectAsStateWithLifecycle()
    val playhead by preview.positionUs.collectAsStateWithLifecycle()
    val frameTiming by preview.frameTiming.collectAsStateWithLifecycle()
    val simplified by preview.simplified.collectAsStateWithLifecycle()
    val layerUnavailable by preview.layerUnavailableSpans.collectAsStateWithLifecycle()
    val unavailable by preview.unavailableSpans.collectAsStateWithLifecycle()
    val held by preview.heldSpans.collectAsStateWithLifecycle()
    val graded by GradeUnavailable.unavailableClipIds.collectAsStateWithLifecycle()
    val guides by preview.guides.collectAsStateWithLifecycle()
    val software by preview.softwareActive.collectAsStateWithLifecycle()
    val softwareFallback by preview.softwareFallback.collectAsStateWithLifecycle()
    val externalSoftware by preview.externalSoftwareActive.collectAsStateWithLifecycle()
    val native by preview.openGl.active.collectAsStateWithLifecycle()
    val failure by preview.rendererFailure.collectAsStateWithLifecycle()
    val display by preview.display.collectAsStateWithLifecycle()
    val playing by preview.playing.collectAsStateWithLifecycle()
    val softwareFrame by preview.softwareFrame.collectAsStateWithLifecycle()
    val settings by preview.settings.collectAsStateWithLifecycle()
    val referenceSpans by preview.referenceSpans.collectAsStateWithLifecycle()
    val comparison = preview.comparison
    val pinnedReference = comparison.reference
    val comparing = comparison.showing
    val diagnostic = comparison.diagnostic
    LaunchedEffect(editor) { preview.bind(editor) }
    val project = state.view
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
    val pictureRatio = pictureAspectRatio(project.width, project.height)
    val comparisonContext = listOf(
        pinnedReference?.identity?.target,
        pinnedReference?.identity?.displayAdaptation,
        pinnedReference?.identity?.zoom,
        project.activeSequence.colourPolicy,
        project.activeSequence.width,
        project.activeSequence.height,
        status.transform,
        display,
        settings.scale,
        softwareFrame != null,
        softwareFrame?.project?.activeSequence?.colourPolicy,
        softwareFrame?.project?.activeSequence?.width,
        softwareFrame?.project?.activeSequence?.height,
    )
    val comparable = remember(comparisonContext) {
        val reference = pinnedReference
        val current = softwareFrame
        reference != null && current != null && referenceIsComparable(reference, current, project, status, display, settings.scale)
    }
    val activeReference = pinnedReference
    val currentFrame = softwareFrame
    val showComparison = comparing && comparable && activeReference != null && currentFrame != null
    val visibleReference = activeReference?.takeIf { showComparison }
    val inspectionTime = if (showComparison) currentFrame?.takeIf { it.project == project }?.timeUs else playhead
    val inspection = if (diagnostic != null && !playing && !settings.effectsDisabled && inspectionTime != null) {
        rememberSoftwareInspection(project, inspectionTime, diagnostic = diagnostic)
    } else {
        null
    }
    val diagnosticPicture = inspection as? InspectionPicture.Ready
    val routeAvailable = referenceSpans.coversUs(playhead)
    val routeActive = settings.referenceRoute && routeAvailable
    Column(modifier = modifier.fillMaxSize()) {
        Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
            val pictureModifier = Modifier.align(Alignment.Center).aspectRatio(pictureRatio)
            if (visibleReference != null && currentFrame != null) {
                ReferenceSplitPicture(preview, visibleReference, currentFrame, pictureModifier, diagnosticPicture)
            } else if (diagnostic != null && diagnosticPicture != null) {
                DiagnosticPicture(diagnosticPicture, diagnostic, pictureModifier)
            } else {
                PreviewPicture(preview, pictureModifier)
            }
            if (isHeldAt(held, playhead)) HeldValueCover(pictureModifier)
            PictureFrame(pictureModifier)
            if (!showComparison) {
                GuideOverlay(guides, project.width, project.height)
                TitleOverlay(editor = editor, preview = preview, modifier = Modifier.fillMaxSize())
            }
            Column(modifier = Modifier.align(Alignment.TopStart).padding(8.dp)) {
                ViewerStatusLine(status, proxyWarning = proxyWarningAt(state.proxyWarnings.spans, playhead))
                if (simplified) SimplifiedNotice(Modifier)
                ReferenceControls(
                    hasReference = pinnedReference != null,
                    comparing = comparing,
                    canPin = software && softwareFrame != null,
                    comparable = comparable,
                    onPin = {
                        preview.softwareFrame.value?.let {
                            pinReference(it, project, status, display, settings.scale)
                        }?.let {
                            comparison.reference = it
                            comparison.showing = true
                        }
                    },
                    onCompare = { comparison.showing = !comparing },
                    onClear = comparison::clearReference,
                )
                DiagnosticControls(diagnostic, playing, inspection) { comparison.diagnostic = it }
                ReferenceRouteChip(
                    available = routeAvailable,
                    checked = settings.referenceRoute,
                    onToggle = preview::setReferenceRoute,
                )
            }
            if (routeActive) ReferenceRouteNotice(Modifier.align(Alignment.TopCenter).padding(8.dp))
            if (software && !showComparison) {
                SoftwareNotice(
                    externalSoftware,
                    softwareFallback,
                    preview::useProjectRenderer,
                    Modifier.align(Alignment.BottomStart).padding(8.dp),
                )
            }
            val matteUnavailable = software && softwareFrame?.takeIf { it.project == project }?.matteUnavailable == true
            if (matteUnavailable || isEffectsUnavailableAt(unavailable, playhead) || isLayerUnavailableAt(layerUnavailable, playhead)) {
                Column(
                    modifier = Modifier.align(Alignment.BottomEnd).padding(8.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    if (matteUnavailable) EffectsUnavailableNotice(label = R.string.matting_preview_unavailable)
                    if (isEffectsUnavailableAt(unavailable, playhead)) EffectsUnavailableNotice()
                    if (isLayerUnavailableAt(layerUnavailable, playhead)) LayerUnavailableNotice()
                }
            }
            if (frameTiming.dropping) DroppingFramesWarning(Modifier.align(Alignment.TopEnd).padding(12.dp))
        }
        ViewerTransport(
            preview = preview,
            timecode = formatTimecode(playhead, project.frameRate),
            onTheatre = onTheatre,
        )
    }
    failure?.let { RendererFailureDialog(it, onRetry = preview::retryRenderer, onSwitch = preview::switchToSoftwareRenderer, onDismiss = preview::dismissRendererFailure) }
}

@Composable
private fun SoftwareNotice(external: Boolean, fallback: String?, onSwitchBack: () -> Unit, modifier: Modifier) {
    Surface(
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(6.dp),
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
    ) {
        Column {
            Text(
                text = stringResource(
                    when {
                        external -> R.string.program_monitor_software_preview
                        fallback != null -> rendererReason(fallback)
                        else -> R.string.renderer_software_notice
                    },
                ),
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
            )
            if (!external) TextButton(onClick = onSwitchBack) { Text(stringResource(R.string.renderer_use_project)) }
        }
    }
}

@Composable
private fun PictureFrame(modifier: Modifier) {
    Box(modifier.border(PictureBorderWidth, MaterialTheme.colorScheme.outline))
}

@Composable
private fun SimplifiedNotice(modifier: Modifier) {
    Surface(
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(6.dp),
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.85f),
    ) {
        Text(
            text = stringResource(R.string.viewer_simplified_preview),
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.error,
            modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
        )
    }
}

@Composable
private fun DroppingFramesWarning(modifier: Modifier) {
    Icon(
        imageVector = Icons.Filled.Warning,
        contentDescription = stringResource(R.string.viewer_dropping_frames),
        tint = MaterialTheme.colorScheme.error,
        modifier = modifier.size(16.dp),
    )
}
