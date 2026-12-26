package app.framewell.ui.portable

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.portable.ArchiveFailure

@StringRes
internal fun ArchiveFailure.messageRes(): Int = when (this) {
    ArchiveFailure.notAnArchive -> R.string.archive_fail_not_archive
    ArchiveFailure.invalidManifest -> R.string.archive_fail_invalid_manifest
    ArchiveFailure.newerVersion -> R.string.archive_fail_newer_version
    ArchiveFailure.unsafeEntry -> R.string.archive_fail_unsafe_entry
    ArchiveFailure.unlistedEntry -> R.string.archive_fail_unlisted_entry
    ArchiveFailure.missingEntry -> R.string.archive_fail_missing_entry
    ArchiveFailure.hashMismatch -> R.string.archive_fail_hash_mismatch
    ArchiveFailure.tooManyEntries -> R.string.archive_fail_too_many_entries
    ArchiveFailure.entryTooLarge -> R.string.archive_fail_entry_too_large
    ArchiveFailure.archiveTooLarge -> R.string.archive_fail_archive_too_large
    ArchiveFailure.noSpace -> R.string.archive_fail_no_space
    ArchiveFailure.unreadable -> R.string.archive_fail_unreadable
    ArchiveFailure.sourceUnreadable -> R.string.archive_fail_source_unreadable
    ArchiveFailure.destinationUnwritable -> R.string.archive_fail_destination
    ArchiveFailure.missingProject -> R.string.archive_fail_missing_project
    ArchiveFailure.projectReadOnly -> R.string.archive_fail_project_read_only
}
