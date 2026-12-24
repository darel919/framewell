package app.framewell.ui.audiotools

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.audio.analysis.CutRefusal
import app.framewell.audio.analysis.SyncRefusal

@StringRes
internal fun CutRefusal.labelRes(): Int = when (this) {
    CutRefusal.Locked -> R.string.audiotools_locked_track
    CutRefusal.Misaligned -> R.string.audiotools_linked_misaligned
    CutRefusal.Keyframed -> R.string.audiotools_keyframed
    CutRefusal.NothingToKeep -> R.string.audiotools_keeps_nothing
}

@StringRes
internal fun SyncRefusal.labelRes(): Int = when (this) {
    SyncRefusal.Silent -> R.string.audiotools_sync_silent
    SyncRefusal.NoOverlap -> R.string.audiotools_sync_no_overlap
    SyncRefusal.NoMatch -> R.string.audiotools_sync_no_match
    SyncRefusal.Ambiguous -> R.string.audiotools_sync_ambiguous
}
