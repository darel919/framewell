package app.framewell.ui.captions

import android.app.Application
import android.content.Context
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.engine.CaptionMode
import app.framewell.engine.CaptionPlanRequest
import app.framewell.engine.SidecarFormat
import app.framewell.engine.SubtitleParse
import app.framewell.engine.parseSubtitles
import app.framewell.engine.planCaptions
import app.framewell.engine.renderSidecar
import app.framewell.model.Project
import app.framewell.ui.feedback.launchReporting
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.withContext

enum class CaptionStart { sequenceStart, playhead, custom }

data class CaptionImportReview(
    val fileName: String,
    val sequenceId: String,
    val parsed: SubtitleParse,
    val existingCaptions: Int,
    val playheadUs: Long,
    val start: CaptionStart = CaptionStart.sequenceStart,
    val customOffsetText: String = "0",
    val mode: CaptionMode = CaptionMode.merge,
    val confirmingReplace: Boolean = false,
    val committing: Boolean = false,
) {
    val offsetUs: Long? get() = importOffsetUs(start, playheadUs, customOffsetText)
}

class CaptionTransferViewModel(application: Application) : AndroidViewModel(application) {
    private val mutableReview = MutableStateFlow<CaptionImportReview?>(null)
    val review: StateFlow<CaptionImportReview?> = mutableReview.asStateFlow()

    fun importFrom(editor: EditorViewModel, uri: Uri, playheadUs: Long) {
        val view = editor.state.value.view
        viewModelScope.launchReporting(getApplication(), editor, R.string.captions_import_failed) {
            val prepared = withContext(Dispatchers.IO) { prepareReview(getApplication(), view, uri, playheadUs) }
            mutableReview.value = prepared
        }
    }

    fun selectStart(start: CaptionStart) = mutableReview.update { it?.copy(start = start) }

    fun setCustomOffset(seconds: String) =
        mutableReview.update { it?.copy(start = CaptionStart.custom, customOffsetText = seconds) }

    fun selectMode(mode: CaptionMode) = mutableReview.update { it?.copy(mode = mode) }

    fun askReplace() = mutableReview.update { it?.copy(confirmingReplace = true) }

    fun backToReview() = mutableReview.update { it?.copy(confirmingReplace = false) }

    fun dismiss() {
        mutableReview.value = null
    }

    fun commit(editor: EditorViewModel) {
        val review = mutableReview.value ?: return
        val offsetUs = review.offsetUs ?: return
        if (review.committing) return
        mutableReview.value = review.copy(committing = true)
        viewModelScope.launchReporting(getApplication(), editor, R.string.captions_import_failed) {
            try {
                val target = editor.state.value.view.showing(review.sequenceId)
                if (target == null) {
                    editor.post(UserMessage.Toast(getApplication<Application>().getString(R.string.editor_target_missing)))
                    return@launchReporting
                }
                val plan = withContext(Dispatchers.IO) {
                    planCaptions(CaptionPlanRequest(review.parsed.cues, offsetUs, review.mode, captionTracks(target)))
                }
                editor.applyAllTo(review.sequenceId, captionCommands(plan))
                mutableReview.value = null
            } finally {
                mutableReview.update { it?.copy(committing = false, confirmingReplace = false) }
            }
        }
    }

    fun export(editor: EditorViewModel, uri: Uri, format: SidecarFormat) {
        viewModelScope.launchReporting(getApplication(), editor, R.string.captions_export_failed) {
            val cues = captionCues(editor.state.value.view)
            val text = withContext(Dispatchers.IO) { renderSidecar(format, cues) }
            withContext(Dispatchers.IO) { writeText(getApplication(), uri, text) }
            editor.post(UserMessage.Toast(getApplication<Application>().getString(R.string.captions_saved)))
        }
    }

    private fun prepareReview(context: Context, view: Project, uri: Uri, playheadUs: Long): CaptionImportReview {
        val source = readSubtitleSource(context, uri)
        val parsed = parseSubtitles(source.format, source.bytes)
        val probe = planCaptions(CaptionPlanRequest(parsed.cues, 0L, CaptionMode.newTrack, captionTracks(view)))
        return CaptionImportReview(source.name, view.sequenceId, parsed, probe.existingCaptions, playheadUs)
    }
}

private fun writeText(context: Context, uri: Uri, text: String) {
    val output = context.contentResolver.openOutputStream(uri, "wt")
        ?: throw IOException(context.getString(R.string.captions_destination_unwritable))
    output.use { it.write(text.toByteArray()) }
}
