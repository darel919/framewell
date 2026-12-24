package app.framewell.device.storage

import java.io.File

internal data class CacheEntry(val mediaId: String, val file: File, val bytes: Long, val lastModifiedMs: Long) {
    companion object {
        fun listIn(directory: File): List<CacheEntry> =
            directory.listFiles().orEmpty().map { file ->
                CacheEntry(
                    mediaId = file.name,
                    file = file,
                    bytes = file.totalBytes(),
                    lastModifiedMs = file.lastModified(),
                )
            }
    }
}

internal fun File.totalBytes(): Long =
    if (!exists()) 0L else walkTopDown().filter { it.isFile }.sumOf { it.length() }
