package app.framewell.ui.audiotools

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R

internal const val MICROS_PER_SECOND = 1_000_000f

internal fun formatSeconds(us: Long): String = "%.1f".format(us / MICROS_PER_SECOND)

internal fun formatSignedSeconds(us: Long): String = "%+.2f".format(us / MICROS_PER_SECOND)

@Composable
internal fun AnalyzingRow() {
    Row(verticalAlignment = Alignment.CenterVertically) {
        CircularProgressIndicator(Modifier.size(24.dp))
        Spacer(Modifier.width(12.dp))
        Text(stringResource(R.string.audiotools_analyzing))
    }
}
