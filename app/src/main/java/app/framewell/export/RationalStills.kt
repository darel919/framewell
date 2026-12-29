package app.framewell.export

import android.graphics.Bitmap
import android.os.Looper
import android.view.Surface
import androidx.media3.common.Format
import androidx.media3.common.OnInputFrameProcessedListener
import androidx.media3.common.util.TimestampIterator
import androidx.media3.decoder.DecoderInputBuffer
import androidx.media3.transformer.AssetLoader
import androidx.media3.transformer.EditedMediaItem
import androidx.media3.transformer.SampleConsumer
import app.framewell.model.Rate

internal fun rationalStills(delegate: AssetLoader.Factory, rate: Rate): AssetLoader.Factory =
    if (rate.isWhole) delegate else RationalStillsFactory(delegate, rate)

private class RationalStillsFactory(
    private val delegate: AssetLoader.Factory,
    private val rate: Rate,
) : AssetLoader.Factory {
    override fun createAssetLoader(
        editedMediaItem: EditedMediaItem,
        looper: Looper,
        listener: AssetLoader.Listener,
        compositionSettings: AssetLoader.CompositionSettings,
    ): AssetLoader = delegate.createAssetLoader(
        editedMediaItem,
        looper,
        RationalListener(listener, rate, editedMediaItem.durationUs),
        compositionSettings,
    )
}

private class RationalListener(
    private val delegate: AssetLoader.Listener,
    private val rate: Rate,
    private val durationUs: Long,
) : AssetLoader.Listener by delegate {
    override fun onOutputFormat(format: Format): SampleConsumer? =
        delegate.onOutputFormat(format)?.let { consumer -> RationalConsumer(consumer, rate, durationUs) }
}

private class RationalConsumer(
    private val delegate: SampleConsumer,
    private val rate: Rate,
    private val durationUs: Long,
) : SampleConsumer {
    override fun queueInputBitmap(inputBitmap: Bitmap, timestamps: TimestampIterator): Int =
        delegate.queueInputBitmap(inputBitmap, RationalTimestamps(rate, rate.indexAtOrAfter(durationUs)))

    override fun getInputBuffer(): DecoderInputBuffer? = delegate.getInputBuffer()

    override fun queueInputBuffer(): Boolean = delegate.queueInputBuffer()

    override fun setOnInputFrameProcessedListener(listener: OnInputFrameProcessedListener) =
        delegate.setOnInputFrameProcessedListener(listener)

    override fun setOnInputSurfaceReadyListener(runnable: Runnable) = delegate.setOnInputSurfaceReadyListener(runnable)

    override fun queueInputTexture(texId: Int, presentationTimeUs: Long): Int =
        delegate.queueInputTexture(texId, presentationTimeUs)

    override fun getInputSurface(): Surface = delegate.getInputSurface()

    override fun getPendingVideoFrameCount(): Int = delegate.getPendingVideoFrameCount()

    override fun registerVideoFrame(presentationTimeUs: Long): Boolean = delegate.registerVideoFrame(presentationTimeUs)

    override fun signalEndOfVideoInput() = delegate.signalEndOfVideoInput()
}

internal class RationalTimestamps(private val rate: Rate, private val count: Long) : TimestampIterator {
    private var index = 0L

    override fun hasNext(): Boolean = index < count

    override fun next(): Long = rate.timeUs(index++)

    override fun copyOf(): TimestampIterator = RationalTimestamps(rate, count)

    override fun getLastTimestampUs(): Long = rate.timeUs(count - 1)
}
