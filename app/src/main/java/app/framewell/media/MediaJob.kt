package app.framewell.media

import app.framewell.device.BackgroundWork
import android.content.Context
import android.net.Uri
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import java.io.Closeable

internal class MediaJob private constructor(
    private val file: MediaFile,
    private val handle: Long,
) : Closeable {
    val origin: Long get() = NativeMedia.origin(handle)

    fun consume(checkpoint: () -> Unit = {}, onChunk: (FloatArray) -> Unit = {}) {
        do {
            checkpoint()
        } while (!step(onChunk))
    }

    suspend fun consumePaced(context: Context) {
        do {
            BackgroundWork.checkpoint(context)
        } while (!step {})
    }

    private fun step(onChunk: (FloatArray) -> Unit): Boolean {
        val done = NativeMedia.step(handle)
        NativeMedia.take(handle).takeIf { it.isNotEmpty() }?.let(onChunk)
        return done
    }

    fun finish(): FloatArray = NativeMedia.finish(handle)

    override fun close() {
        NativeMedia.close(handle)
        file.close()
    }

    companion object {
        fun peaks(
            context: Context,
            uri: Uri,
            rateHz: Int,
            framesPerPeak: Int,
            firstPeak: Long? = null,
            lastPeak: Long? = null,
        ): MediaJob = open(context, uri, request("peaks") {
            put("rateHz", rateHz)
            put("framesPerPeak", framesPerPeak)
            put("firstPeak", firstPeak)
            put("lastPeak", lastPeak)
        })

        fun window(context: Context, uri: Uri, rateHz: Int, startUs: Long, endUs: Long, mono: Boolean): MediaJob =
            open(context, uri, request("window") {
                put("rateHz", rateHz)
                put("startUs", startUs)
                put("endUs", endUs)
                put("mono", mono)
            })

        fun decibels(context: Context, uri: Uri, rateHz: Int, windowMs: Int): MediaJob =
            open(context, uri, request("decibels") {
                put("rateHz", rateHz)
                put("windowMs", windowMs)
            })

        fun stream(context: Context, uri: Uri, rateHz: Int, startUs: Long): MediaJob =
            open(context, uri, request("stream") {
                put("rateHz", rateHz)
                put("startUs", startUs)
            })

        private fun open(context: Context, uri: Uri, request: JsonObject): MediaJob {
            val file = MediaFile.open(context, uri)
            try {
                return MediaJob(file, NativeMedia.open(file.fd, file.offset, file.length, request.toString()))
            } catch (error: Throwable) {
                file.close()
                throw error
            }
        }

        private fun request(product: String, fields: JsonObjectBuilder.() -> Unit): JsonObject =
            buildJsonObject {
                put("product", product)
                fields()
            }
    }
}
