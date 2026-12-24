package app.framewell.device.recording

internal object RecordingFormat {
    const val SAMPLE_RATE = 48_000
    const val CHANNELS = 1
    const val BYTES_PER_SAMPLE = 2
    const val BYTES_PER_FRAME = CHANNELS * BYTES_PER_SAMPLE
    const val CHUNK_BYTES = SAMPLE_RATE / 10 * BYTES_PER_FRAME
}
