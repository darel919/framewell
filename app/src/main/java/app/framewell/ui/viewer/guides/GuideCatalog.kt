package app.framewell.ui.viewer.guides

import androidx.annotation.StringRes
import app.framewell.R

const val GUIDE_CATALOG_VERSION = 1

const val COVER_CROP_ASPECT = 9f / 16f

val CaptionSafeInsets = GuideInsets(left = 0.1f, top = 0.1f, right = 0.1f, bottom = 0.1f)

data class GuideInsets(val left: Float, val top: Float, val right: Float, val bottom: Float)

enum class SafeZone(@StringRes val label: Int, val insets: GuideInsets?, val frameAspect: Float? = null) {
    None(R.string.guide_safe_zone_none, null),
    Generic(R.string.guide_safe_zone_generic, GuideInsets(left = 0.05f, top = 0.05f, right = 0.05f, bottom = 0.05f)),
    Reels(R.string.guide_safe_zone_reels, GuideInsets(left = 0.06f, top = 0.14f, right = 0.06f, bottom = 0.35f), COVER_CROP_ASPECT),
    TikTok(R.string.guide_safe_zone_tiktok, GuideInsets(left = 0.06f, top = 0.0625f, right = 0.06f, bottom = 0.22f), COVER_CROP_ASPECT),
}
