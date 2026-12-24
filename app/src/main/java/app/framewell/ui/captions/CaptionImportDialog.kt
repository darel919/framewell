package app.framewell.ui.captions

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.CaptionMode
import app.framewell.engine.SubtitleReason
import app.framewell.engine.SubtitleReport
import app.framewell.ui.viewer.formatClock

private const val LISTED_ISSUES = 20

@Composable
fun CaptionImportFlow(review: CaptionImportReview, transfer: CaptionTransferViewModel, editor: EditorViewModel) {
    if (review.confirmingReplace) {
        ReplaceCaptionsDialog(onConfirm = { transfer.commit(editor) }, onBack = transfer::backToReview)
    } else {
        CaptionImportDialog(
            review = review,
            onStart = transfer::selectStart,
            onMode = transfer::selectMode,
            onImport = { if (review.mode == CaptionMode.replace) transfer.askReplace() else transfer.commit(editor) },
            onDismiss = transfer::dismiss,
        )
    }
}

@Composable
private fun CaptionImportDialog(
    review: CaptionImportReview,
    onStart: (CaptionStart) -> Unit,
    onMode: (CaptionMode) -> Unit,
    onImport: () -> Unit,
    onDismiss: () -> Unit,
) {
    val count = review.parsed.cues.size
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.captions_import_title)) },
        text = {
            Column(
                verticalArrangement = Arrangement.spacedBy(12.dp),
                modifier = Modifier.verticalScroll(rememberScrollState()),
            ) {
                Text(stringResource(R.string.captions_import_file, review.fileName))
                Text(readySummary(count))
                ReportIssues(review.parsed.report)
                StartChoices(review, onStart)
                if (review.existingCaptions > 0) ModeChoices(review, onMode)
            }
        },
        confirmButton = {
            TextButton(onClick = onImport, enabled = count > 0 && !review.committing) {
                Text(stringResource(R.string.captions_import_action))
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) }
        },
    )
}

@Composable
private fun readySummary(count: Int): String =
    if (count == 0) stringResource(R.string.captions_import_none) else pluralStringResource(R.plurals.captions_ready, count, count)

@Composable
private fun ReportIssues(report: SubtitleReport) {
    val skipped = report.malformed.size
    if (skipped > 0) {
        Text(
            pluralStringResource(R.plurals.captions_skipped, skipped, skipped),
            color = MaterialTheme.colorScheme.error,
        )
        report.malformed.take(LISTED_ISSUES).forEach { cue ->
            Text(stringResource(R.string.captions_import_issue_item, cue.index, stringResource(cue.reason.label())))
        }
        val hidden = skipped - LISTED_ISSUES
        if (hidden > 0) Text(pluralStringResource(R.plurals.captions_more_issues, hidden, hidden))
    }
    if (report.unsupportedStyles.isNotEmpty()) {
        Text(stringResource(R.string.captions_import_unsupported_styles, report.unsupportedStyles.joinToString()))
    }
}

@Composable
private fun StartChoices(review: CaptionImportReview, onStart: (CaptionStart) -> Unit) {
    Text(stringResource(R.string.captions_import_start_title), style = MaterialTheme.typography.labelLarge)
    RadioChoice(
        label = stringResource(R.string.captions_import_start_sequence),
        selected = review.start == CaptionStart.sequenceStart,
        onSelect = { onStart(CaptionStart.sequenceStart) },
    )
    RadioChoice(
        label = stringResource(R.string.captions_import_start_playhead, formatClock(review.playheadUs)),
        selected = review.start == CaptionStart.playhead,
        onSelect = { onStart(CaptionStart.playhead) },
    )
}

@Composable
private fun ModeChoices(review: CaptionImportReview, onMode: (CaptionMode) -> Unit) {
    Text(pluralStringResource(R.plurals.captions_existing, review.existingCaptions, review.existingCaptions))
    Text(stringResource(R.string.captions_import_mode_title), style = MaterialTheme.typography.labelLarge)
    CaptionMode.entries.forEach { mode ->
        RadioChoice(
            label = stringResource(modeLabel(mode)),
            selected = review.mode == mode,
            onSelect = { onMode(mode) },
        )
    }
}

@Composable
private fun RadioChoice(label: String, selected: Boolean, onSelect: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .selectable(selected = selected, role = Role.RadioButton, onClick = onSelect),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = selected, onClick = null)
        Text(label, modifier = Modifier.padding(start = 4.dp))
    }
}

@Composable
private fun ReplaceCaptionsDialog(onConfirm: () -> Unit, onBack: () -> Unit) {
    AlertDialog(
        onDismissRequest = onBack,
        title = { Text(stringResource(R.string.captions_import_replace_title)) },
        text = { Text(stringResource(R.string.captions_import_replace_detail)) },
        confirmButton = {
            TextButton(onClick = onConfirm) { Text(stringResource(R.string.captions_import_replace_action)) }
        },
        dismissButton = {
            TextButton(onClick = onBack) { Text(stringResource(R.string.captions_import_back)) }
        },
    )
}

@StringRes
private fun modeLabel(mode: CaptionMode): Int = when (mode) {
    CaptionMode.merge -> R.string.captions_import_mode_merge
    CaptionMode.replace -> R.string.captions_import_mode_replace
    CaptionMode.newTrack -> R.string.captions_import_mode_new
}

@StringRes
private fun SubtitleReason.label(): Int = when (this) {
    SubtitleReason.missingTiming -> R.string.captions_reason_missing_timing
    SubtitleReason.badTimestamp -> R.string.captions_reason_bad_timestamp
    SubtitleReason.endNotAfterStart -> R.string.captions_reason_end_not_after_start
    SubtitleReason.emptyText -> R.string.captions_reason_empty_text
    SubtitleReason.badEvent -> R.string.captions_reason_bad_event
    SubtitleReason.unsupportedTiming -> R.string.captions_reason_unsupported_timing
}
