package app.framewell.playback

import android.content.Context
import android.graphics.Bitmap
import android.media.MediaMetadataRetriever
import android.net.Uri
import kotlinx.serialization.Serializable

@Serializable
internal data class SoftwareSource(
    val mediaId: String,
    val location: String,
    val sourceUs: Long,
    val width: Int,
    val height: Int,
)

internal class SoftwareDecoder(private val context: Context) {
    private val retrievers = mutableMapOf<String, MediaMetadataRetriever>()

    fun sourcePixels(sources: List<SoftwareSource>): IntArray {
        val pixels = IntArray(sources.sumOf { it.width * it.height })
        var offset = 0
        for (source in sources) {
            val decoded = decode(source)
            decoded.copyInto(pixels, offset)
            offset += decoded.size
        }
        return pixels
    }

    @Synchronized
    fun decode(source: SoftwareSource): IntArray {
        val frame = retriever(source.location).getScaledFrameAtTime(
            source.sourceUs,
            MediaMetadataRetriever.OPTION_CLOSEST,
            source.width,
            source.height,
        ) ?: throw IllegalStateException("no frame at ${source.sourceUs} us in ${source.mediaId}")
        val sized = fitTo(frame, source.width, source.height)
        val pixels = IntArray(source.width * source.height)
        sized.getPixels(pixels, 0, source.width, 0, 0, source.width, source.height)
        return pixels
    }

    @Synchronized
    fun release() {
        retrievers.values.forEach { it.release() }
        retrievers.clear()
    }

    private fun fitTo(frame: Bitmap, width: Int, height: Int): Bitmap =
        if (frame.width == width && frame.height == height) frame else Bitmap.createScaledBitmap(frame, width, height, true)

    private fun retriever(location: String): MediaMetadataRetriever = retrievers.getOrPut(location) {
        MediaMetadataRetriever().also { attach(it, location) }
    }

    private fun attach(retriever: MediaMetadataRetriever, location: String) {
        if (location.contains("://")) {
            retriever.setDataSource(context, Uri.parse(location))
        } else {
            retriever.setDataSource(location)
        }
    }
}
