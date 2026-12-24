package app.framewell.portable

internal fun ArchiveManifest.verify(extracted: Map<String, CopiedEntry>) {
    checkVersion()
    checkListing()
    checkExtracted(extracted)
    entries.forEach { entry -> entry.checkCopy(extracted.getValue(entry.path)) }
}

private fun ArchiveManifest.checkVersion() {
    if (archiveVersion > ARCHIVE_VERSION) throw ArchiveException(ArchiveFailure.newerVersion)
    if (archiveVersion != ARCHIVE_VERSION) throw ArchiveException(ArchiveFailure.invalidManifest)
}

private fun ArchiveManifest.checkListing() {
    val paths = entries.map { it.path }
    if (paths.toSet().size != paths.size) throw ArchiveException(ArchiveFailure.invalidManifest)
    if (entries.count { it.kind == EntryKind.project } != 1) throw ArchiveException(ArchiveFailure.missingProject)
    entries.forEach { entry ->
        if (!ArchivePath.accepts(entry.kind, entry.path)) throw ArchiveException(ArchiveFailure.unsafeEntry)
        if (entry.kind != EntryKind.project && entry.source == null) {
            throw ArchiveException(ArchiveFailure.invalidManifest)
        }
    }
}

private fun ArchiveManifest.checkExtracted(extracted: Map<String, CopiedEntry>) {
    val listed = entries.map { it.path }.toSet()
    if (extracted.keys.any { it !in listed }) throw ArchiveException(ArchiveFailure.unlistedEntry)
    if (listed.any { it !in extracted }) throw ArchiveException(ArchiveFailure.missingEntry)
}

private fun ArchiveEntry.checkCopy(copied: CopiedEntry) {
    val intact = copied.sizeBytes == sizeBytes && copied.sha256.equals(sha256, ignoreCase = true)
    if (!intact) throw ArchiveException(ArchiveFailure.hashMismatch)
}
