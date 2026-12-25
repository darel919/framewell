package app.framewell.ui.viewer

import app.framewell.device.DeviceProfile
import app.framewell.render.RenderOptions

internal fun previewRenderOptions(
    settings: PreviewSettings,
    isPlaying: Boolean,
    projectHeight: Int,
    pressureScale: Float,
    profile: DeviceProfile?,
): RenderOptions = RenderOptions(
    useProxies = isPlaying,
    heightLimit = previewHeightLimit(
        scale = settings.scale,
        projectHeight = projectHeight,
        pressureScale = pressureScale,
        deviceCap = if (isPlaying) profile?.maxPreviewHeight else projectHeight,
    ),
    disableEffects = settings.effectsDisabled,
    awaitDucking = false,
)
