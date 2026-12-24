package app.framewell.portable

data class ArchiveLimits(
    val maxEntries: Int = 1024,
    val maxEntryBytes: Long = 16L shl 30,
    val maxTotalBytes: Long = 128L shl 30,
    val maxManifestBytes: Long = 1L shl 20,
    val reserveBytes: Long = 256L shl 20,
)
