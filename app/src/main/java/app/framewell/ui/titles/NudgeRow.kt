package app.framewell.ui.titles

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import app.framewell.R

@Composable
internal fun NudgeRow(label: String, value: Float, axis: NudgeAxis, onCommit: (Float) -> Unit) {
    val draft = remember(value, axis) { NudgeDraft(value, axis) }
    val commit: () -> Unit = { draft.settle()?.let(onCommit) }
    val focus = LocalFocusManager.current
    Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        NudgeButton(
            icon = axis.decrease,
            name = stringResource(R.string.text_nudge_decrease, label),
            onStep = { draft.nudge(-1) },
            onRelease = commit,
        )
        OutlinedTextField(
            value = draft.text,
            onValueChange = draft::edit,
            label = { Text(label) },
            singleLine = true,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal, imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
            modifier = Modifier.weight(1f).onFocusChanged { if (!it.isFocused) commit() },
        )
        NudgeButton(
            icon = axis.increase,
            name = stringResource(R.string.text_nudge_increase, label),
            onStep = { draft.nudge(1) },
            onRelease = commit,
        )
    }
}
