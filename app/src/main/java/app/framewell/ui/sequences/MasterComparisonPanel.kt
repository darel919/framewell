package app.framewell.ui.sequences

import android.content.Context
import android.graphics.Bitmap
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.weight
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.model.ColourIntent
import app.framewell.model.Project
import app.framewell.playback.PreviewFiles
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

private const val HEADER_VALUES = 6
private const val DEBOUNCE_MS = 120L
private const val HALF_DIVIDER = 0.5f
private const val WIPE_LINE_DP = 2f
private val PictureMinHeight = 160.dp
private val comparisonLock = Mutex()

private data class ComparisonCounts(val pixels: Int, val changed: Int, val beforeClipped: Int, val afterClipped: Int)

private sealed interface ComparisonState {
    data object Loading : ComparisonState
    data object Unavailable : ComparisonState
    data class Ready(val bitmap: Bitmap, val counts: ComparisonCounts, val updating: Boolean) : ComparisonState
}

@Composable
internal fun MasterComparisonPanel(
    project: Project,
    chosen: ColourIntent,
    playheadUs: Long,
    beforeLabel: String,
    afterLabel: String,
) {
    var wipe by remember { mutableStateOf(false) }
    var divider by remember { mutableFloatStateOf(HALF_DIVIDER) }
    val context = LocalContext.current.applicationContext
    val mode = layoutWire(wipe)
    val state by produceState<ComparisonState>(ComparisonState.Loading, project, chosen, playheadUs, mode, divider) {
        delay(DEBOUNCE_MS)
        value = (value as? ComparisonState.Ready)?.copy(updating = true) ?: ComparisonState.Loading
        value = loadComparison(context, project, chosen, playheadUs, mode, divider)
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(R.string.colour_compare_title), style = MaterialTheme.typography.bodyMedium)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            LayoutOption(stringResource(R.string.colour_compare_side_by_side), selected = !wipe) { wipe = false }
            LayoutOption(stringResource(R.string.colour_compare_wipe), selected = wipe) { wipe = true }
        }
        ComparisonImage(state, wipe, divider)
        Row(Modifier.fillMaxWidth()) {
            Text(beforeLabel, modifier = Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
            Text(
                afterLabel,
                modifier = Modifier.weight(1f),
                style = MaterialTheme.typography.bodySmall,
                textAlign = TextAlign.End,
            )
        }
        if (wipe) WipeSlider(divider) { divider = it }
        Text(stringResource(R.string.colour_compare_approximation), style = MaterialTheme.typography.bodySmall)
        ComparisonReadout(state, playheadUs)
    }
}

private fun layoutWire(wipe: Boolean): String = if (wipe) "wipe" else "sideBySide"

@Composable
private fun LayoutOption(label: String, selected: Boolean, onSelect: () -> Unit) {
    Row(
        modifier = Modifier
            .heightIn(min = 48.dp)
            .selectable(selected = selected, role = Role.RadioButton, onClick = onSelect),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = null)
        Text(label, style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun WipeSlider(divider: Float, onChange: (Float) -> Unit) {
    val label = stringResource(R.string.colour_compare_wipe_position)
    Slider(
        value = divider,
        onValueChange = onChange,
        valueRange = 0f..1f,
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .semantics { contentDescription = label },
    )
}

@Composable
private fun ComparisonImage(state: ComparisonState, wipe: Boolean, divider: Float) {
    when (state) {
        ComparisonState.Loading -> Column(
            Modifier.fillMaxWidth().heightIn(min = PictureMinHeight),
            verticalArrangement = Arrangement.Center,
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            CircularProgressIndicator()
            Text(stringResource(R.string.colour_compare_loading), style = MaterialTheme.typography.bodySmall)
        }
        ComparisonState.Unavailable -> Text(
            stringResource(R.string.colour_compare_failed),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.error,
        )
        is ComparisonState.Ready -> ReadyPicture(state.bitmap, wipe, divider)
    }
}

@Composable
private fun ReadyPicture(bitmap: Bitmap, wipe: Boolean, divider: Float) {
    val image = remember(bitmap) { bitmap.asImageBitmap() }
    Box(Modifier.fillMaxWidth().aspectRatio(bitmap.width.toFloat() / bitmap.height.toFloat())) {
        Image(
            bitmap = image,
            contentDescription = stringResource(R.string.colour_compare_picture),
            modifier = Modifier.fillMaxSize(),
            contentScale = ContentScale.FillBounds,
        )
        if (wipe) WipeLine(divider)
    }
}

@Composable
private fun WipeLine(divider: Float) {
    Canvas(Modifier.fillMaxSize()) {
        val x = size.width * divider
        drawLine(
            color = Color.White,
            start = Offset(x, 0f),
            end = Offset(x, size.height),
            strokeWidth = WIPE_LINE_DP.dp.toPx(),
        )
    }
}

@Composable
private fun ComparisonReadout(state: ComparisonState, playheadUs: Long) {
    when (state) {
        ComparisonState.Loading -> Unit
        ComparisonState.Unavailable -> Text(
            stringResource(R.string.colour_compare_unmeasured),
            style = MaterialTheme.typography.bodySmall,
        )
        is ComparisonState.Ready -> Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(stringResource(R.string.colour_compare_playhead, playheadUs / 1_000L), style = MaterialTheme.typography.bodySmall)
            Text(
                stringResource(R.string.colour_compare_changed, state.counts.changed, state.counts.pixels),
                style = MaterialTheme.typography.bodySmall,
            )
            Text(
                stringResource(
                    R.string.colour_compare_clipped,
                    state.counts.beforeClipped,
                    state.counts.afterClipped,
                    state.counts.pixels,
                ),
                style = MaterialTheme.typography.bodySmall,
            )
            if (state.updating) Text(stringResource(R.string.colour_compare_updating), style = MaterialTheme.typography.bodySmall)
        }
    }
}

private suspend fun loadComparison(
    context: Context,
    project: Project,
    chosen: ColourIntent,
    playheadUs: Long,
    mode: String,
    divider: Float,
): ComparisonState = try {
    withContext(Dispatchers.IO) {
        comparisonLock.withLock { renderComparison(context, project, chosen, playheadUs, mode, divider) }
    }
} catch (cancelled: CancellationException) {
    throw cancelled
} catch (_: Exception) {
    ComparisonState.Unavailable
}

private fun renderComparison(
    context: Context,
    project: Project,
    chosen: ColourIntent,
    playheadUs: Long,
    mode: String,
    divider: Float,
): ComparisonState.Ready = PreviewFiles(context).use { files ->
    val sources = NativeCore.openSources()
    val values = try {
        NativeCore.masterComparisonFrame(
            CoreJson.format.encodeToString(Project.serializer(), project),
            playheadUs,
            comparisonRequestJson(chosen, mode, divider),
            sources,
            files,
        )
    } finally {
        NativeCore.closeSources(sources)
    }
    ComparisonState.Ready(
        bitmap = pictureOf(values),
        counts = countsOf(values),
        updating = false,
    )
}

private fun comparisonRequestJson(chosen: ColourIntent, mode: String, divider: Float): String = buildJsonObject {
    put("intent", chosen.name)
    put("mode", mode)
    put("divider", divider)
}.toString()

private fun pictureOf(values: IntArray): Bitmap =
    Bitmap.createBitmap(values, HEADER_VALUES, values[0], values[0], values[1], Bitmap.Config.ARGB_8888)

private fun countsOf(values: IntArray): ComparisonCounts = ComparisonCounts(
    pixels = values[2],
    changed = values[3],
    beforeClipped = values[4],
    afterClipped = values[5],
)
