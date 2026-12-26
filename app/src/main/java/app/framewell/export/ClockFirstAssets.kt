package app.framewell.export

import android.os.Looper
import androidx.media3.common.Format
import androidx.media3.common.MimeTypes
import androidx.media3.transformer.AssetLoader
import androidx.media3.transformer.EditedMediaItem
import androidx.media3.transformer.SampleConsumer
import app.framewell.render.timeline.CLOCK_MEDIA_ID

internal class ClockFirstAssets(private val delegate: AssetLoader.Factory) : AssetLoader.Factory {
    private val gate = ClockGate()

    override fun createAssetLoader(
        editedMediaItem: EditedMediaItem,
        looper: Looper,
        listener: AssetLoader.Listener,
        compositionSettings: AssetLoader.CompositionSettings,
    ): AssetLoader {
        val isClock = editedMediaItem.mediaItem.mediaId == CLOCK_MEDIA_ID
        if (isClock) gate.close()
        return delegate.createAssetLoader(
            editedMediaItem,
            looper,
            GatedListener(listener, gate, isClock),
            compositionSettings,
        )
    }
}

internal class ClockGate {
    @Volatile
    private var waiting = false

    fun close() {
        waiting = true
    }

    fun <T : Any> pass(isClock: Boolean, register: () -> T?): T? {
        if (waiting && !isClock) return null
        val registered = register()
        if (isClock && registered != null) waiting = false
        return registered
    }
}

private class GatedListener(
    private val delegate: AssetLoader.Listener,
    private val gate: ClockGate,
    private val isClock: Boolean,
) : AssetLoader.Listener by delegate {
    override fun onOutputFormat(format: Format): SampleConsumer? =
        if (MimeTypes.isAudio(format.sampleMimeType)) {
            delegate.onOutputFormat(format)
        } else {
            gate.pass(isClock) { delegate.onOutputFormat(format) }
        }
}
