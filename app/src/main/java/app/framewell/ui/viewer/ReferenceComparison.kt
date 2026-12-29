package app.framewell.ui.viewer

import android.graphics.Bitmap
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.res.stringResource
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.R
import app.framewell.model.Project
import app.framewell.playback.SoftwareFrame
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put
import kotlin.math.roundToInt

@Serializable
internal data class ReferenceFrameIdentity(
    val id: String,
    val sequenceId: String,
    val sequenceRevision: Long,
    val timeUs: Long,
    val target: String,
    val displayAdaptation: String,
    val zoom: String,
)

@Serializable
private data class ReferenceComparisonPlan(
    val reference: ReferenceFrameIdentity,
    val current: ReferenceFrameIdentity,
    val divider: Float,
)

internal class ViewerComparison {
    var reference by mutableStateOf<PinnedReference?>(null)
    var showing by mutableStateOf(false)
    var diagnostic by mutableStateOf<ViewerDiagnostic?>(null)

    fun clearReference() {
        reference = null
        showing = false
    }
}

internal data class PinnedReference(val bitmap: Bitmap, val identity: ReferenceFrameIdentity)

internal fun pinReference(
    frame: SoftwareFrame,
    project: Project,
    status: ViewerStatus,
    display: DisplayFacts,
    scale: PreviewScale,
): PinnedReference? {
    val snapshot = runCatching {
        frame.acquire()?.use { pixels ->
            Bitmap.createBitmap(
                pixels.pixels,
                0,
                pixels.width,
                pixels.width,
                pixels.height,
                Bitmap.Config.ARGB_8888,
            )
        }
    }.getOrNull() ?: return null
    return PinnedReference(snapshot, identity(frame, project, status, display, scale))
}

internal fun referenceIsComparable(
    pinned: PinnedReference,
    frame: SoftwareFrame,
    project: Project,
    status: ViewerStatus,
    display: DisplayFacts,
    scale: PreviewScale,
): Boolean = compare(pinned.identity, identity(frame, project, status, display, scale)) != null

@Composable
internal fun ReferenceControls(
    hasReference: Boolean,
    comparing: Boolean,
    canPin: Boolean,
    comparable: Boolean,
    onPin: () -> Unit,
    onCompare: () -> Unit,
    onClear: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Row(modifier, verticalAlignment = Alignment.CenterVertically) {
        TextButton(onClick = onPin, enabled = canPin) {
            Text(stringResource(if (hasReference) R.string.mixed_range_replace_reference else R.string.mixed_range_pin_reference))
        }
        if (hasReference) {
            TextButton(onClick = onCompare, enabled = comparable || comparing) {
                Text(stringResource(if (comparing) R.string.mixed_range_hide_comparison else R.string.mixed_range_show_comparison))
            }
            TextButton(onClick = onClear) { Text(stringResource(R.string.mixed_range_clear_reference)) }
        }
    }
    if (hasReference && !comparable) {
        Text(
            stringResource(R.string.mixed_range_reference_mismatch),
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.error,
        )
    }
}

private fun compare(reference: ReferenceFrameIdentity, current: ReferenceFrameIdentity): ReferenceComparisonPlan? = runCatching {
    val reply = askCore("render", "referenceCompare") {
        put("reference", CoreJson.format.encodeToJsonElement(ReferenceFrameIdentity.serializer(), reference))
        put("current", CoreJson.format.encodeToJsonElement(ReferenceFrameIdentity.serializer(), current))
        put("divider", 0.5f)
        put("intent", "interactive")
    }
    CoreJson.format.decodeFromJsonElement(ReferenceComparisonPlan.serializer(), reply)
}.getOrNull()

private fun identity(
    frame: SoftwareFrame,
    project: Project,
    status: ViewerStatus,
    display: DisplayFacts,
    scale: PreviewScale,
): ReferenceFrameIdentity {
    val snapshot = frame.project ?: project
    val sequence = snapshot.activeSequence
    val policy = sequence.colourPolicy
    val target = listOf(
        policy.version,
        policy.intent,
        policy.automaticMaster,
        "${sequence.width}x${sequence.height}",
    ).joinToString("|")
    val adaptation = listOf(status.transform, display.hdrTypes?.sorted(), display.windowHdr).joinToString("|")
    return ReferenceFrameIdentity(
        id = "${sequence.id}:${sequence.revision}:${frame.timeUs}",
        sequenceId = sequence.id,
        sequenceRevision = sequence.revision,
        timeUs = frame.timeUs,
        target = target,
        displayAdaptation = adaptation,
        zoom = scale.name,
    )
}

@Composable
internal fun ReferenceSplitPicture(
    preview: PreviewViewModel,
    reference: PinnedReference,
    current: SoftwareFrame,
    modifier: Modifier = Modifier,
    diagnostic: InspectionPicture.Ready? = null,
) {
    val referenceImage = reference.bitmap.asImageBitmap()
    val currentImage = diagnostic?.bitmap?.asImageBitmap()
    Box(modifier) {
        if (currentImage == null) SoftwarePicture(preview, Modifier.fillMaxSize())
        Canvas(Modifier.fillMaxSize()) {
            val destination = IntSize(size.width.roundToInt(), size.height.roundToInt())
            if (currentImage == null) {
                clipRect(left = 0f, top = 0f, right = size.width * 0.5f, bottom = size.height) {
                    drawImage(referenceImage, dstSize = destination)
                }
            } else {
                drawImage(referenceImage, dstSize = destination)
                clipRect(left = size.width * 0.5f, top = 0f, right = size.width, bottom = size.height) {
                    drawImage(currentImage, dstSize = destination)
                }
            }
            drawLine(
                color = Color.White,
                start = Offset(size.width * 0.5f, 0f),
                end = Offset(size.width * 0.5f, size.height),
                strokeWidth = 2.dp.toPx(),
            )
        }
        Row(
            modifier = Modifier.align(Alignment.BottomCenter).fillMaxWidth().padding(8.dp),
            verticalAlignment = Alignment.Top,
        ) {
            ReferenceLabel(
                stringResource(
                    R.string.mixed_range_reference_identity,
                    reference.identity.sequenceId,
                    reference.identity.sequenceRevision,
                    reference.identity.timeUs / 1_000L,
                ),
                Modifier.weight(1f),
            )
            val currentId = current.project?.activeSequence?.id.orEmpty()
            val currentRevision = current.project?.activeSequence?.revision ?: 0L
            ReferenceLabel(
                stringResource(
                    R.string.mixed_range_current_identity,
                    currentId,
                    currentRevision,
                    current.timeUs / 1_000L,
                ),
                Modifier.weight(1f),
            )
        }
    }
}

@Composable
private fun ReferenceLabel(text: String, modifier: Modifier) {
    Surface(modifier = modifier.padding(horizontal = 4.dp), color = MaterialTheme.colorScheme.surface.copy(alpha = 0.9f)) {
        Text(text, modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp), style = MaterialTheme.typography.labelSmall)
    }
}
