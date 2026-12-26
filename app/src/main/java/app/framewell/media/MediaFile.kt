package app.framewell.media

import android.content.Context
import android.content.res.AssetFileDescriptor
import android.net.Uri
import java.io.Closeable
import java.io.IOException

internal class MediaFile private constructor(private val descriptor: AssetFileDescriptor) : Closeable {
    val fd: Int get() = descriptor.parcelFileDescriptor.fd
    val offset: Long get() = descriptor.startOffset
    val length: Long get() = descriptor.length

    override fun close() {
        descriptor.close()
    }

    companion object {
        fun open(context: Context, uri: Uri): MediaFile {
            val descriptor = context.contentResolver.openAssetFileDescriptor(uri, "r")
                ?: throw IOException("The content provider returned no file")
            return MediaFile(descriptor)
        }
    }
}
