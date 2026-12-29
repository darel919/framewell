package app.framewell.ui.viewer.guides

data class GuideSettings(
    val safeZone: SafeZone = SafeZone.None,
    val centerGuides: Boolean = false,
    val captionSafe: Boolean = false,
    val coverCrop: Boolean = false,
) {
    val anyShown: Boolean
        get() = safeZone != SafeZone.None || centerGuides || captionSafe || coverCrop
}
