package app.framewell.device.recording

import app.framewell.media.publishFrom
import app.framewell.media.tempSibling
import java.io.File
import java.io.RandomAccessFile
import java.nio.ByteBuffer
import java.nio.ByteOrder

internal class WavWriter private constructor(
    private val file: RandomAccessFile,
    private val target: File,
) : AutoCloseable {
    private var dataBytes = 0L
    private var closed = false

    fun append(pcm: ByteArray, length: Int) {
        check(dataBytes + length <= MAX_DATA_BYTES) { "Voiceover reached the WAV size limit" }
        file.write(pcm, 0, length)
        dataBytes += length
    }

    override fun close() {
        if (closed) return
        closed = true
        val staging = target.tempSibling()
        try {
            writeHeader()
        } catch (error: Throwable) {
            staging.delete()
            throw error
        } finally {
            file.close()
        }
        target.publishFrom(staging)
    }

    private fun writeHeader() {
        file.seek(0)
        file.write(header(dataBytes))
        file.fd.sync()
    }

    companion object {
        private const val HEADER_BYTES = 44
        private const val MAX_DATA_BYTES = 0xFFFF_FFFFL - 36L

        fun create(target: File): WavWriter {
            val staging = target.tempSibling()
            val file = RandomAccessFile(staging, "rw")
            return try {
                file.setLength(0)
                file.write(header(0L))
                WavWriter(file, target)
            } catch (error: Throwable) {
                file.close()
                staging.delete()
                throw error
            }
        }

        fun header(dataBytes: Long): ByteArray {
            val blockAlign = RecordingFormat.CHANNELS * RecordingFormat.BYTES_PER_SAMPLE
            val rate = RecordingFormat.SAMPLE_RATE
            return ByteBuffer.allocate(HEADER_BYTES).order(ByteOrder.LITTLE_ENDIAN)
                .put(ASCII_RIFF)
                .putInt((36 + dataBytes).toInt())
                .put(ASCII_WAVE)
                .put(ASCII_FMT)
                .putInt(16)
                .putShort(1)
                .putShort(RecordingFormat.CHANNELS.toShort())
                .putInt(rate)
                .putInt(rate * blockAlign)
                .putShort(blockAlign.toShort())
                .putShort((RecordingFormat.BYTES_PER_SAMPLE * 8).toShort())
                .put(ASCII_DATA)
                .putInt(dataBytes.toInt())
                .array()
        }

        private val ASCII_RIFF = "RIFF".toByteArray(Charsets.US_ASCII)
        private val ASCII_WAVE = "WAVE".toByteArray(Charsets.US_ASCII)
        private val ASCII_FMT = "fmt ".toByteArray(Charsets.US_ASCII)
        private val ASCII_DATA = "data".toByteArray(Charsets.US_ASCII)
    }
}
