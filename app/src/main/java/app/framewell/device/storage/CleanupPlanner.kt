package app.framewell.device.storage

import app.framewell.device.ProxyCandidate
import app.framewell.device.deviceCall
import kotlinx.serialization.Serializable

internal object CleanupPlanner {
    fun plan(
        usages: List<ProjectUsage>,
        regenerable: List<CacheEntry>,
        proxies: List<CacheEntry>,
        unusedDays: Int,
        nowMs: Long,
        cacheLimitBytes: Long,
    ): CleanupPlan = deviceCall<CleanupRequest, CleanupPlan>(
        "cacheCleanup",
        CleanupRequest(
            unusedDays = unusedDays,
            nowMs = nowMs,
            cacheLimitBytes = cacheLimitBytes,
            usages = usages.map { UsageRequest(it.lastUsedMs, it.mediaIds?.toList()) },
            regenerable = regenerable.map { it.request() },
            proxies = proxies.map { it.request() },
        ),
    )

    private fun CacheEntry.request(): EntryRequest = EntryRequest(mediaId, bytes, lastModifiedMs)
}

@Serializable
internal class CleanupRequest(
    val unusedDays: Int,
    val nowMs: Long,
    val cacheLimitBytes: Long,
    val usages: List<UsageRequest>,
    val regenerable: List<EntryRequest>,
    val proxies: List<EntryRequest>,
)

@Serializable
internal class UsageRequest(val lastUsedMs: Long, val mediaIds: List<String>?)

@Serializable
internal class EntryRequest(val mediaId: String, val bytes: Long, val lastModifiedMs: Long)

@Serializable
internal class CleanupPlan(
    val deleteRegenerable: List<Int>,
    val proxyCandidates: List<ProxyCandidate>,
    val unreadableProjects: Int,
)
