package app.framewell.portable

import java.io.IOException

enum class ArchiveFailure {
    notAnArchive,
    invalidManifest,
    newerVersion,
    unsafeEntry,
    unlistedEntry,
    missingEntry,
    hashMismatch,
    tooManyEntries,
    entryTooLarge,
    archiveTooLarge,
    noSpace,
    unreadable,
    sourceUnreadable,
    destinationUnwritable,
    missingProject,
    projectReadOnly,
}

class ArchiveException(
    val failure: ArchiveFailure,
    val detail: String? = null,
    cause: Throwable? = null,
) : IOException(failure.name, cause)

internal inline fun <T : Any> openOrFail(failure: ArchiveFailure, detail: String?, open: () -> T?): T {
    val opened = try {
        open()
    } catch (error: IOException) {
        throw ArchiveException(failure, detail, error)
    } catch (error: SecurityException) {
        throw ArchiveException(failure, detail, error)
    }
    return opened ?: throw ArchiveException(failure, detail)
}
