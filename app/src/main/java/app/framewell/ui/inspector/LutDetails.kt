package app.framewell.ui.inspector

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.LutKind

@Composable
internal fun LutDetails(record: LutRecord?, clip: Clip) {
    val style = MaterialTheme.typography.bodySmall
    if (record == null) {
        Text(stringResource(R.string.lut_record_missing), style = style)
    } else {
        Text(stringResource(R.string.lut_points, record.size), style = style)
        Text(stringResource(R.string.lut_digest, record.digest.take(DIGEST_CHARS)), style = style)
        Text(stringResource(atlasPrecisionText(record.atlasPrecision)), style = style)
        if (record.approximated) {
            Text(stringResource(R.string.lut_atlas_reduced, record.atlasSize, record.size), style = style)
        }
        if (!record.declaredDomain) {
            val space = stringResource(lutColourSpaceLabel(clip.lutColourSpace))
            Text(stringResource(R.string.lut_assumed_domain, space), style = style)
        }
    }
    if (clip.lutKind == LutKind.conversion) {
        Text(stringResource(R.string.lut_conversion_note), style = style)
    }
}

private const val DIGEST_CHARS = 12
private const val FLOAT32_PRECISION = "float32"

private fun atlasPrecisionText(precision: String?): Int = when (precision) {
    FLOAT32_PRECISION -> R.string.lut_atlas_precision_float32
    else -> R.string.lut_atlas_precision_unavailable
}
