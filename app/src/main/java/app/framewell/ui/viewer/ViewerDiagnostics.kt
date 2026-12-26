package app.framewell.ui.viewer

import androidx.annotation.StringRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.framewell.R

internal enum class ViewerDiagnostic(val wire: String, @StringRes val title: Int, @StringRes val legend: Int) {
    Clipping("clipping", R.string.viewer_diagnostic_clipping, R.string.viewer_diagnostic_clipping_legend),
    Gamut("gamutWarnings", R.string.viewer_diagnostic_gamut, R.string.viewer_diagnostic_gamut_legend),
    FalseColor("falseColor", R.string.viewer_diagnostic_false_color, R.string.viewer_diagnostic_false_color_legend),
    Zebras("zebras", R.string.viewer_diagnostic_zebras, R.string.viewer_diagnostic_zebras_legend),
}

@Composable
internal fun DiagnosticControls(
    selected: ViewerDiagnostic?,
    playing: Boolean,
    picture: InspectionPicture?,
    select: (ViewerDiagnostic?) -> Unit,
) {
    var open by remember { mutableStateOf(false) }
    Box {
        TextButton(onClick = { open = true }, modifier = Modifier.heightIn(min = 48.dp)) {
            Text(stringResource(selected?.title ?: R.string.viewer_diagnostics_title))
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(
                text = { Text(stringResource(R.string.viewer_diagnostic_off)) },
                onClick = {
                    select(null)
                    open = false
                },
            )
            for (mode in ViewerDiagnostic.entries) {
                DropdownMenuItem(
                    text = { Text(stringResource(mode.title)) },
                    onClick = {
                        select(mode)
                        open = false
                    },
                )
            }
        }
    }
    if (selected == null) return
    val detail = when {
        playing -> R.string.viewer_diagnostic_pause
        picture == InspectionPicture.Loading -> R.string.viewer_diagnostic_updating
        picture !is InspectionPicture.Ready -> R.string.viewer_diagnostic_unavailable
        else -> selected.legend
    }
    Surface(
        modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.9f),
    ) {
        Column(Modifier.padding(6.dp)) {
            if (picture is InspectionPicture.Ready) {
                Text(stringResource(R.string.viewer_diagnostic_sample), style = MaterialTheme.typography.labelSmall)
            }
            Text(stringResource(detail), style = MaterialTheme.typography.labelSmall)
        }
    }
}

@Composable
internal fun DiagnosticPicture(picture: InspectionPicture.Ready, mode: ViewerDiagnostic, modifier: Modifier) {
    Image(
        bitmap = picture.bitmap.asImageBitmap(),
        contentDescription = stringResource(mode.title),
        modifier = modifier,
    )
}
