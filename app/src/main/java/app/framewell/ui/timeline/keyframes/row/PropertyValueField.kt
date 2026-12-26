package app.framewell.ui.timeline.keyframes.row

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import app.framewell.R
import app.framewell.ui.controls.MIN_TOUCH_TARGET
import app.framewell.ui.timeline.keyframes.KEYFRAME_TOUCH
import app.framewell.ui.timeline.keyframes.SCRUB_SPAN
import app.framewell.ui.timeline.keyframes.VALUE_FIELD_WIDTH
import app.framewell.ui.viewer.formatDecimal

@Composable
internal fun PropertyValueField(
    label: String,
    value: Float,
    range: ClosedFloatingPointRange<Float>,
    onCommit: (Float) -> Unit,
    modifier: Modifier = Modifier,
) {
    var typing by remember { mutableStateOf<String?>(null) }
    val commit by rememberUpdatedState(onCommit)
    val fieldModifier = modifier.width(VALUE_FIELD_WIDTH).height(KEYFRAME_TOUCH)
    if (typing != null) {
        ValueTextEntry(
            initial = typing.orEmpty(),
            range = range,
            modifier = fieldModifier,
            onFinish = { parsed ->
                typing = null
                parsed?.takeIf { it != value }?.let(commit)
            },
        )
    } else {
        ValueScrubBox(
            value = value,
            range = range,
            label = label,
            modifier = fieldModifier,
            onCommit = { commit(it) },
            onEdit = { typing = formatDecimal(it) },
        )
    }
}

@Composable
private fun ValueScrubBox(
    value: Float,
    range: ClosedFloatingPointRange<Float>,
    label: String,
    modifier: Modifier,
    onCommit: (Float) -> Unit,
    onEdit: (Float) -> Unit,
) {
    var draft by remember { mutableStateOf<Float?>(null) }
    LaunchedEffect(value) { draft = null }
    val currentValue by rememberUpdatedState(value)
    val currentCommit by rememberUpdatedState(onCommit)
    val currentEdit by rememberUpdatedState(onEdit)
    val shown = (draft ?: value).coerceIn(range)
    val readout = stringResource(R.string.slider_readout, label, formatDecimal(shown))
    val spanPx = with(LocalDensity.current) { SCRUB_SPAN.toPx() }
    val colors = MaterialTheme.colorScheme
    Box(
        modifier
            .heightIn(min = MIN_TOUCH_TARGET)
            .clip(MaterialTheme.shapes.small)
            .background(colors.surfaceContainerHighest)
            .valueSemantics(readout) { currentEdit(draft ?: currentValue) }
            .pointerInput(Unit) {
                detectTapGestures(onTap = { currentEdit(draft ?: currentValue) })
            }
            .pointerInput(range, spanPx) {
                detectHorizontalDragGestures(
                    onDragStart = { draft = (draft ?: currentValue).coerceIn(range) },
                    onHorizontalDrag = { change, amount ->
                        change.consume()
                        val unitsPerPx = (range.endInclusive - range.start) / spanPx
                        draft = ((draft ?: currentValue) + amount * unitsPerPx).coerceIn(range)
                    },
                    onDragEnd = {
                        val end = draft
                        if (end == null || end == currentValue) {
                            draft = null
                        } else {
                            currentCommit(end)
                        }
                    },
                    onDragCancel = { draft = null },
                )
            },
        contentAlignment = Alignment.Center,
    ) {
        Text(formatDecimal(shown), style = MaterialTheme.typography.labelLarge)
    }
}

@Composable
private fun Modifier.valueSemantics(readout: String, onEdit: () -> Unit): Modifier {
    val editLabel = stringResource(R.string.a11y_value_edit)
    return semantics {
        contentDescription = readout
        onClick(label = editLabel) {
            onEdit()
            true
        }
    }
}

@Composable
private fun ValueTextEntry(
    initial: String,
    range: ClosedFloatingPointRange<Float>,
    modifier: Modifier,
    onFinish: (Float?) -> Unit,
) {
    var text by remember { mutableStateOf(initial) }
    var focused by remember { mutableStateOf(false) }
    val requester = remember { FocusRequester() }
    val focus = LocalFocusManager.current
    val currentFinish by rememberUpdatedState(onFinish)
    val colors = MaterialTheme.colorScheme
    LaunchedEffect(Unit) { requester.requestFocus() }
    BasicTextField(
        value = text,
        onValueChange = { text = it },
        singleLine = true,
        textStyle = MaterialTheme.typography.labelLarge.copy(color = colors.onSurface, textAlign = TextAlign.Center),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal, imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
        cursorBrush = SolidColor(colors.primary),
        decorationBox = { inner -> Box(contentAlignment = Alignment.Center) { inner() } },
        modifier = modifier
            .clip(MaterialTheme.shapes.small)
            .background(colors.surfaceContainerHighest)
            .focusRequester(requester)
            .onFocusChanged { state ->
                if (state.isFocused) {
                    focused = true
                } else if (focused) {
                    currentFinish(text.replace(',', '.').toFloatOrNull()?.takeIf { it.isFinite() }?.coerceIn(range))
                }
            },
    )
}
