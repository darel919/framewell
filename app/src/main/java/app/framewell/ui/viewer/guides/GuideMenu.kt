package app.framewell.ui.viewer.guides

import androidx.compose.foundation.layout.Box
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CenterFocusStrong
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Crop
import androidx.compose.material.icons.filled.PhoneAndroid
import androidx.compose.material.icons.filled.Subtitles
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import app.framewell.R
import app.framewell.ui.controls.ToolbarItem

@Composable
fun guideItems(guides: GuideSettings, onChange: (GuideSettings) -> Unit): List<ToolbarItem> {
    val zones = SafeZone.entries.map { zone ->
        ToolbarItem(
            icon = Icons.Filled.PhoneAndroid,
            label = zoneLabel(zone),
            onClick = { onChange(guides.copy(safeZone = zone)) },
            selected = guides.safeZone == zone,
        )
    }
    val toggles = listOf(
        ToolbarItem(
            icon = Icons.Filled.CenterFocusStrong,
            label = stringResource(R.string.guide_center),
            onClick = { onChange(guides.copy(centerGuides = !guides.centerGuides)) },
            selected = guides.centerGuides,
        ),
        ToolbarItem(
            icon = Icons.Filled.Subtitles,
            label = stringResource(R.string.guide_caption_safe),
            onClick = { onChange(guides.copy(captionSafe = !guides.captionSafe)) },
            selected = guides.captionSafe,
        ),
        ToolbarItem(
            icon = Icons.Filled.Crop,
            label = stringResource(R.string.guide_cover_crop),
            onClick = { onChange(guides.copy(coverCrop = !guides.coverCrop)) },
            selected = guides.coverCrop,
        ),
    )
    return zones + toggles
}

@Composable
private fun zoneLabel(zone: SafeZone): String =
    if (zone.insets == null) {
        stringResource(zone.label)
    } else {
        stringResource(R.string.guide_provisional_zone, stringResource(zone.label), GUIDE_CATALOG_VERSION)
    }

@Composable
fun GuideMenu(items: List<ToolbarItem>) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        TextButton(onClick = { expanded = true }) {
            Text(stringResource(R.string.guide_menu))
        }
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            items.forEach { item ->
                DropdownMenuItem(
                    text = { Text(item.label) },
                    leadingIcon = { Icon(item.icon, contentDescription = null) },
                    trailingIcon = { if (item.selected) Icon(Icons.Filled.Check, contentDescription = null) },
                    onClick = {
                        expanded = false
                        item.onClick()
                    },
                    modifier = Modifier.semantics { selected = item.selected },
                )
            }
        }
    }
}
