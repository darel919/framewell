package app.framewell.device.storage

import app.framewell.device.CleanupReport

internal class CacheCleaner(
    private val layout: CacheLayout,
    private val projects: ProjectIndex,
    private val cacheLimitBytes: Long,
) {
    suspend fun clean(unusedDays: Int, nowMs: Long, checkpoint: suspend () -> Unit): CleanupReport {
        checkpoint()
        val usages = projects.scan(checkpoint)
        checkpoint()
        val regenerable = CacheEntry.listIn(layout.thumbnails) + CacheEntry.listIn(layout.waveforms)
        val proxies = CacheEntry.listIn(layout.proxies).filter { it.file.isDirectory }
        val plan = CleanupPlanner.plan(usages, regenerable, proxies, unusedDays, nowMs, cacheLimitBytes)
        var deletedBytes = 0L
        for (index in plan.deleteRegenerable) {
            checkpoint()
            deletedBytes += delete(regenerable[index])
        }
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
