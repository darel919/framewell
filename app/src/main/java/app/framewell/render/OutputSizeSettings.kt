package app.framewell.render

import androidx.media3.common.OverlaySettings
import androidx.media3.common.VideoCompositorSettings
import androidx.media3.common.util.Size

internal class OutputSizeSettings(private val output: OutputFormat) : VideoCompositorSettings {
    override fun getOutputSize(inputSizes: List<Size>): Size = Size(output.width, output.height)

    override fun getOverlaySettings(inputId: Int, presentationTimeUs: Long): OverlaySettings = DefaultOverlay

    private object DefaultOverlay : OverlaySettings
}
