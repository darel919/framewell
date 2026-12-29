package app.framewell.device

import android.content.Context
import app.framewell.device.storage.CacheCleaner
import app.framewell.device.storage.CacheLayout
import app.framewell.device.storage.ProjectIndex
import app.framewell.device.storage.totalBytes
import java.io.File

class StorageHousekeeper(
    context: Context,
    private val cacheLimitBytes: Long = DEFAULT_CACHE_LIMIT_BYTES,
) {
    private val appContext = context.applicationContext
    private val filesDir = appContext.filesDir
    private val layout = CacheLayout(context.applicationContext.cacheDir)
    private val projectsDir = File(filesDir, PROJECTS_DIR)
    private val projects = ProjectIndex(projectsDir)

    fun usage(): StorageUsage = StorageUsage(
        proxyBytes = layout.proxies.totalBytes(),
        thumbnailBytes = layout.thumbnails.totalBytes(),
        waveformBytes = layout.waveforms.totalBytes(),
        projectBytes = projectsDir.totalBytes(),
        exportTempBytes = File(filesDir, EXPORT_WORKSPACES).totalBytes(),
        availableBytes = filesDir.usableSpace,
    )

    suspend fun clean(unusedDays: Int = DEFAULT_UNUSED_DAYS): CleanupReport {
        require(unusedDays >= 0) { "unusedDays must not be negative" }
        return CacheCleaner(layout, projects, cacheLimitBytes).clean(unusedDays, System.currentTimeMillis()) {
            BackgroundWork.checkpoint(appContext)
        }
    }

    fun deleteProxies(candidates: List<ProxyCandidate>): Long = candidates.sumOf { candidate ->
        val proxy = layout.proxyEntry(candidate.mediaId)
        val bytes = proxy.totalBytes()
        layout.delete(proxy)
        bytes
    }

    private companion object {
        const val PROJECTS_DIR = "projects"
        const val EXPORT_WORKSPACES = "export/workspaces"
        const val DEFAULT_UNUSED_DAYS = 7
        const val DEFAULT_CACHE_LIMIT_BYTES = 2L * 1024 * 1024 * 1024
    }
}
