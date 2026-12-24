package app.framewell.ui.titles

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.PressGestureScope
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private val NUDGE_TARGET = 48.dp
private const val PRESSED_ALPHA = 0.12f
private const val LONG_PRESS_DELAY_MS = 400L
private const val REPEAT_INTERVAL_MS = 80L

@Composable
fun NudgeButton(icon: ImageVector, name: String, onStep: () -> Unit, onRelease: () -> Unit) {
    val step by rememberUpdatedState(onStep)
    val release by rememberUpdatedState(onRelease)
    val source = remember { MutableInteractionSource() }
    val pressed by source.collectIsPressedAsState()
    val pressedColor = MaterialTheme.colorScheme.onSurface.copy(alpha = PRESSED_ALPHA)
    Box(
        Modifier
            .size(NUDGE_TARGET)
            .background(if (pressed) pressedColor else Color.Transparent, CircleShape)
            .semantics {
                role = Role.Button
                contentDescription = name
                onClick(label = name) {
                    step()
                    release()
                    true
                }
            }
            .pointerInput(source) {
                detectTapGestures(onPress = { at -> holdToRepeat(source, at, step, release) })
            },
        contentAlignment = Alignment.Center,
    ) {
        Icon(imageVector = icon, contentDescription = null)
    }
}

private suspend fun PressGestureScope.holdToRepeat(
    source: MutableInteractionSource,
    at: Offset,
    step: () -> Unit,
    release: () -> Unit,
) {
    val press = PressInteraction.Press(at)
    source.emit(press)
    step()
    coroutineScope {
        val repeater = launch {
            delay(LONG_PRESS_DELAY_MS)
            while (true) {
                step()
                delay(REPEAT_INTERVAL_MS)
            }
        }
        tryAwaitRelease()
        repeater.cancel()
    }
    source.emit(PressInteraction.Release(press))
    release()
}
