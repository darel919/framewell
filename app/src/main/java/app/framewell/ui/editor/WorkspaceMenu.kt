package app.framewell.ui.editor

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Apps
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.R

internal val MenuGap = 8.dp
private val MenuBallSize = 56.dp
private val MenuMargin = 16.dp
private val ActivationKeys = setOf(Key.Enter, Key.NumPadEnter, Key.Spacebar)

@Composable
fun WorkspaceMenu(onSelect: (Workspace) -> Unit, modifier: Modifier = Modifier) {
    val menu = remember { WorkspaceMenuState() }
    val geometry = rememberStripGeometry()
    val longPressMillis = LocalViewConfiguration.current.longPressTimeoutMillis
    BackHandler(enabled = menu.phase == MenuPhase.Tapped) { menu.dismiss() }
    Box(modifier) {
        if (menu.phase == MenuPhase.Tapped) DismissScrim(menu)
        MenuAnchor(
            menu = menu,
            geometry = geometry,
            longPressMillis = longPressMillis,
            onPicked = onSelect,
            modifier = Modifier.align(Alignment.BottomEnd).padding(MenuMargin),
        )
    }
}

@Composable
private fun DismissScrim(menu: WorkspaceMenuState) {
    Box(
        Modifier
            .fillMaxSize()
            .pointerInput(menu) { detectTapGestures(onTap = { menu.dismiss() }) },
    ) {}
}

@Composable
private fun MenuAnchor(
    menu: WorkspaceMenuState,
    geometry: StripGeometry,
    longPressMillis: Long,
    onPicked: (Workspace) -> Unit,
    modifier: Modifier,
) {
    Column(modifier, horizontalAlignment = Alignment.End) {
        menu.highlighted?.let { WorkspaceLabel(stringResource(it.labelRes)) }
        Row(verticalAlignment = Alignment.CenterVertically) {
            if (menu.phase != MenuPhase.Closed) {
                WorkspaceStrip(
                    highlighted = menu.highlighted,
                    onSelect = { workspace ->
                        menu.dismiss()
                        onPicked(workspace)
                    },
                )
                Spacer(Modifier.width(MenuGap))
            }
            MenuBall(menu, geometry, longPressMillis, onPicked)
        }
    }
}

@Composable
private fun MenuBall(
    menu: WorkspaceMenuState,
    geometry: StripGeometry,
    longPressMillis: Long,
    onPicked: (Workspace) -> Unit,
) {
    val picked by rememberUpdatedState(onPicked)
    val label = stringResource(R.string.editor_menu_name)
    val open = menu.phase != MenuPhase.Closed
    Surface(
        modifier = Modifier
            .size(MenuBallSize)
            .focusable()
            .onKeyEvent { event -> activate(menu, event) }
            .semantics(mergeDescendants = true) {
                role = Role.Button
                contentDescription = label
                onClick(label = label) {
                    menu.toggleTapped()
                    true
                }
            }
            .pointerInput(menu, geometry, longPressMillis) {
                awaitEachGesture {
                    awaitMenuGesture(menu, geometry, longPressMillis)?.let(picked)
                }
            },
        shape = CircleShape,
        color = if (open) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.primaryContainer,
        contentColor = if (open) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onPrimaryContainer,
        shadowElevation = 6.dp,
    ) {
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Icon(Icons.Filled.Apps, contentDescription = null)
        }
    }
}

private fun activate(menu: WorkspaceMenuState, event: KeyEvent): Boolean {
    if (event.type != KeyEventType.KeyDown || event.key !in ActivationKeys) return false
    menu.toggleTapped()
    return true
}

@Composable
private fun WorkspaceLabel(text: String) {
    Surface(
        modifier = Modifier.padding(bottom = 8.dp),
        shape = RoundedCornerShape(8.dp),
        color = MaterialTheme.colorScheme.inverseSurface,
        contentColor = MaterialTheme.colorScheme.inverseOnSurface,
    ) {
        Text(
            text = text,
            style = MaterialTheme.typography.labelLarge,
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
        )
    }
}
