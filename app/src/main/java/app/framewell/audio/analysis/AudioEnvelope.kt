package app.framewell.audio.analysis

class AudioEnvelope(
    val startUs: Long,
    val durationUs: Long,
    val hopUs: Long,
    val values: FloatArray,
) {
    val endUs: Long get() = startUs + durationUs
}
