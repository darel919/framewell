package app.framewell.ui.diagnostics

import kotlinx.serialization.Serializable

@Serializable
internal data class ResourceReport(
    val peakResidentBytes: Long? = null,
    val concurrentSurfaces: ResourceGauge? = null,
    val stagingBytes: ResourceGauge? = null,
)

@Serializable
internal data class ResourceGauge(val current: Long, val peak: Long)
