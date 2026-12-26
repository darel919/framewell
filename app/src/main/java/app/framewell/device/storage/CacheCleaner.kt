package app.framewell.device.storage

import app.framewell.device.CleanupReport

internal class CacheCleaner(
    private val layout: CacheLayout,
    private val projects: ProjectIndex,
    private val cacheLimitBytes: Long,
) {
    fun clean(unusedDays: Int, nowMs: Long): CleanupReport {
        val usages = projects.scan()
        val regenerable = CacheEntry.listIn(layout.thumbnails) + CacheEntry.listIn(layout.waveforms)
        val proxies = CacheEntry.listIn(layout.proxies).filter { it.file.isDirectory }
        val plan = CleanupPlanner.plan(usages, regenerable, proxies, unusedDays, nowMs, cacheLimitBytes)
        val deletedBytes = plan.deleteRegenerable.sumOf { delete(regenerable[it]) }
        return CleanupReport(
            deletedBytes = deletedBytes,
            proxyCandidates = plan.proxyCandidates,
            unreadableProjects = plan.unreadableProjects,
        )
    }

    private fun delete(entry: CacheEntry): Long {
        layout.delete(entry.file)
        return entry.bytes
    }
}
