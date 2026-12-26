package app.framewell.ui.inspector

import android.content.Context
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.color.autocorrect.ColorCorrection
import java.util.Locale

@Composable
internal fun AutoColorProposalDialog(
    values: String,
    warnings: String,
    onApply: () -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.auto_colour_proposal_title)) },
        text = {
            Column {
                Text(stringResource(R.string.auto_colour_proposal_note))
                Text(values)
                if (warnings.isNotBlank()) Text(warnings)
            }
        },
        confirmButton = {
            TextButton(onClick = onApply) { Text(stringResource(R.string.auto_colour_apply_proposal)) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.auto_colour_discard_proposal)) }
        },
    )
}

internal fun ColorCorrection.describe(context: Context): String = context.getString(
    R.string.auto_colour_proposal_values,
    triple(lift),
    triple(gamma),
    triple(gain),
)

private fun triple(values: List<Float>): String = values.joinToString(" / ") { value ->
    String.format(Locale.ROOT, "%.3f", value)
}
