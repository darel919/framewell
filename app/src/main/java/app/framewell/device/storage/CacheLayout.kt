package app.framewell.device.storage

import java.io.File
import java.io.IOException

internal class CacheLayout(private val cacheDir: File) {
    val proxies = File(cacheDir, PROXIES)
    val thumbnails = File(cacheDir, THUMBNAILS)
    val waveforms = File(cacheDir, WAVEFORMS)
    val exportTemp = File(cacheDir, EXPORT_TEMP)

    fun proxyEntry(mediaId: String): File = File(proxies, mediaId)

    fun delete(entry: File) {
        check(entry.canonicalPath.startsWith(cacheDir.canonicalPath + File.separator)) {
            "Refusing to delete outside the cache directory"
        }
        if (!entry.deleteRecursively()) throw IOException("Cache entry could not be deleted")
    }

    private companion object {
        const val PROXIES = "proxies"
        const val THUMBNAILS = "thumbnails"
        const val WAVEFORMS = "waveforms"
        const val EXPORT_TEMP = "export"
    }
}
