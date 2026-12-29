package app.framewell.audio.analysis

import kotlinx.serialization.Serializable

@Serializable
data class TimeRange(val startUs: Long, val endUs: Long) {
    val durationUs: Long get() = endUs - startUs
}
