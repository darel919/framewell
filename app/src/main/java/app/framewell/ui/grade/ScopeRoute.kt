package app.framewell.ui.grade

import kotlinx.serialization.Serializable

private const val VERDICT_CURRENT = "current"

@Serializable
internal data class ScopeRoute(
    val status: String,
    val tap: String,
    val identity: String,
    val reason: String? = null,
    val signal: String? = null,
    val gamut: String? = null,
    val depth: Int? = null,
    val sourceUs: Long? = null,
    val location: String? = null,
    val range: String? = null,
    val verdict: String? = null,
    val markers: List<ScopeMarker> = emptyList(),
    val targets: List<ScopeTarget> = emptyList(),
    val evidence: ScopeEvidence? = null,
    val approximate: Boolean = false,
    val warnings: List<String> = emptyList(),
) {
    val analyzable: Boolean get() = status == "analyze"
    val isCurrent: Boolean get() = verdict == VERDICT_CURRENT
}

@Serializable
internal data class ScopeMarker(
    val kind: String,
    val value: Int,
    val code: Double,
    val nits: Int? = null,
    val nitsCode: Double? = null,
)

@Serializable
internal data class ScopeTarget(val name: String, val cb: Double, val cr: Double)

@Serializable
internal data class ScopeEvidence(
    val sequenceId: String,
    val sequenceRevision: Long,
    val timeUs: Long,
    val frameIndex: Long,
    val timebase: ScopeTimebase,
    val sourceIds: List<String> = emptyList(),
    val planHash: String,
    val stages: List<String> = emptyList(),
    val resolution: String,
    val cadence: String,
)

@Serializable
internal data class ScopeTimebase(val num: Int, val den: Int)
