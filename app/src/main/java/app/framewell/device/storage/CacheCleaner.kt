package app.framewell.device.storage

import app.framewell.device.CleanupReport
import app.framewell.device.ProxyCandidate

internal class CacheCleaner(
    private val layout: CacheLayout,
    private val projects: ProjectIndex,
    private val cacheLimitBytes: Long,
) {
    fun clean(unusedDays: Int, nowMs: Long): CleanupReport {
        val usages = projects.scan()
        val unreadable = usages.count { it.mediaIds == null }
        val expired = if (unreadable == 0) expiredMediaIds(usages, nowMs - unusedDays * DAY_MS) else emptySet()
        val regenerable = CacheEntry.listIn(layout.thumbnails) + CacheEntry.listIn(layout.waveforms)
        val proxies = CacheEntry.listIn(layout.proxies).filter { it.file.isDirectory }

        val (expiredRegenerable, liveRegenerable) = regenerable.partition { it.mediaId in expired }
        val (expiredProxies, liveProxies) = proxies.partition { it.mediaId in expired }
        var deletedBytes = expiredRegenerable.sumOf { delete(it) }
        var projectedBytes = liveRegenerable.sumOf { it.bytes } + liveProxies.sumOf { it.bytes }

        for (entry in liveRegenerable.sortedBy { it.lastModifiedMs }) {
            if (projectedBytes <= cacheLimitBytes) break
            deletedBytes += delete(entry)
            projectedBytes -= entry.bytes
        }

        val candidates = expiredProxies.map { ProxyCandidate(it.mediaId, it.bytes) }.toMutableList()
        for (proxy in liveProxies.sortedBy { it.lastModifiedMs }) {
            if (projectedBytes <= cacheLimitBytes) break
            candidates += ProxyCandidate(proxy.mediaId, proxy.bytes)
            projectedBytes -= proxy.bytes
        }

        return CleanupReport(
            deletedBytes = deletedBytes,
            proxyCandidates = candidates,
            unreadableProjects = unreadable,
        )
    }

    private fun expiredMediaIds(usages: List<ProjectUsage>, cutoffMs: Long): Set<String> {
        val liveIds = usages.filter { it.lastUsedMs >= cutoffMs }.flatMapTo(HashSet()) { it.mediaIds.orEmpty() }
        return usages.filter { it.lastUsedMs < cutoffMs }
            .flatMapTo(HashSet()) { it.mediaIds.orEmpty() }
            .filterNotTo(HashSet()) { it in liveIds }
    }

    private fun delete(entry: CacheEntry): Long {
        layout.delete(entry.file)
        return entry.bytes
    }

    private companion object {
        const val DAY_MS = 24L * 60 * 60 * 1000
    }
}
