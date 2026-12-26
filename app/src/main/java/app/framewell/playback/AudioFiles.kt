package app.framewell.playback

import android.content.Context
import android.util.Log
import androidx.annotation.Keep
import app.framewell.media.MediaFile
import java.io.Closeable

@Keep
class AudioFiles(private val context: Context) : Closeable {
    private val files = HashMap<String, MediaFile>()

    @Synchronized
    fun open(location: String): LongArray = runCatching {
        val file = files.getOrPut(location) { MediaFile.open(context, locationUri(location)) }
        longArrayOf(file.fd.toLong(), file.offset, file.length)
    }.getOrElse { failure ->
        Log.w(TAG, "Cannot open an audio source", failure)
        longArrayOf(-1L, 0L, 0L)
    }

    @Synchronized
    override fun close() {
        files.values.forEach(MediaFile::close)
        files.clear()
    }

    private companion object {
        const val TAG = "AudioFiles"
    }
}
