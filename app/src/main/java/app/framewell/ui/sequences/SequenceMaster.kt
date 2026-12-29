package app.framewell.ui.sequences

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.ColourIntent

@StringRes
internal fun ColourIntent.labelRes(): Int = when (this) {
    ColourIntent.automatic -> R.string.colour_automatic
    ColourIntent.rec709 -> R.string.colour_rec709
    ColourIntent.pq -> R.string.colour_pq
    ColourIntent.hlg -> R.string.colour_hlg
}
