package app.framewell.ui.viewer

import androidx.annotation.StringRes
import app.framewell.R

@StringRes
internal fun proxyReasonLabel(cause: String): Int = when (cause) {
    "contradictory" -> R.string.mixed_range_proxy_unusable_contradictory
    "unverified" -> R.string.mixed_range_proxy_unusable_unverified
    "hdrCoded" -> R.string.mixed_range_proxy_unusable_hdr
    "untagged", "unknownSignal" -> R.string.mixed_range_proxy_unusable_unknown
    else -> R.string.mixed_range_proxy_unusable_generic
}
