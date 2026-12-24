package app.framewell.export

import android.media.metrics.LogSessionId
import android.view.Surface
import androidx.media3.common.Format
import androidx.media3.transformer.Codec
import app.framewell.media.SurfaceDecoderQuirk

internal class PacedDecoderFactory(private val delegate: Codec.DecoderFactory) : Codec.DecoderFactory by delegate {
    override fun createForVideoDecoding(
        format: Format,
        outputSurface: Surface,
        requestSdrToneMapping: Boolean,
        logSessionId: LogSessionId?,
    ): Codec {
        val codec = delegate.createForVideoDecoding(format, outputSurface, requestSdrToneMapping, logSessionId)
        return if (SurfaceDecoderQuirk.affects(codec.name)) SingleFrameCodec(codec) else codec
    }
}

private class SingleFrameCodec(private val delegate: Codec) : Codec by delegate {
    override fun getMaxPendingFrameCount(): Int = 1
}
