package app.framewell.ui.mix

import android.app.Application
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import app.framewell.R
import app.framewell.device.DeviceBenchmark
import app.framewell.device.VoiceoverRecorder
import app.framewell.device.recording.CaptureOffsetMeter
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.engine.Command
import app.framewell.engine.ProjectSession
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.ui.feedback.launchReporting
import app.framewell.ui.viewer.PreviewViewModel
import java.io.File
import java.util.UUID
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

internal const val VOICEOVER_DIR = "voiceover"

private data class VoiceoverRecording(
    val session: ProjectSession,
    val sequenceId: String,
    val clipId: String?,
    val anchorUs: Long,
    val route: Long,
    val cueNanos: Long,
)

class VoiceoverViewModel(application: Application) : AndroidViewModel(application) {
    private val recorder = VoiceoverRecorder(application)
    private val meter = CaptureOffsetMeter(application)
    private val mutableRecording = MutableStateFlow(false)
    private val mutableBusy = MutableStateFlow(false)
    private val mutableCalibrating = MutableStateFlow(false)
    private var take: VoiceoverRecording? = null

    val recording = mutableRecording.asStateFlow()
    val busy = mutableBusy.asStateFlow()
    val calibrating = mutableCalibrating.asStateFlow()
    val measuredOffsetUs = meter.offsetUs
    val levelDb: StateFlow<Float> = recorder.levelDb
    val clipping: StateFlow<Boolean> = recorder.clipping

    init {
        viewModelScope.launch {
            measuredOffsetUs.collectLatest { offset ->
                if (offset != null) {
                    while (true) {
                        delay(500)
                        meter.refresh()
                    }
                }
            }
        }
    }

    fun inputName(): String = recorder.inputName()

    fun setHeadphoneMonitoring(enabled: Boolean) = recorder.setHeadphoneMonitoring(enabled)

    fun start(editor: EditorViewModel, preview: PreviewViewModel, group: Clip?) {
        val state = editor.state.value
        val session = editor.session
        val directory = state.directory
        if (session == null || directory == null) {
            showBlocker(editor, R.string.mix_voiceover_failed, R.string.mix_voiceover_no_project)
            return
        }
        val anchor = group?.voiceover?.anchorUs ?: preview.positionUs.value
        runOperation(editor, R.string.mix_voiceover_failed) {
            if (take != null) return@runOperation
            session.requireWritable()
            val route = meter.startRoute()
            preview.pause()
            preview.seekTo(anchor)
            withContext(Dispatchers.IO) { recorder.start(takeFile(directory)) }
            take = VoiceoverRecording(session, state.view.sequenceId, group?.id, anchor, route, System.nanoTime())
            mutableRecording.value = true
            if (anchor < state.view.durationUs) preview.play()
        }
    }

    fun stop(editor: EditorViewModel, preview: PreviewViewModel) {
        val finished = take ?: return
        runOperation(editor, R.string.mix_voiceover_failed) {
            preview.pause()
            take = null
            val recorded = withContext(Dispatchers.IO) { finishTake(finished) }
            mutableRecording.value = false
            val (command, usedEstimate) = recorded ?: return@runOperation
            if (editor.session !== finished.session) {
                showBlocker(editor, R.string.mix_voiceover_failed, R.string.mix_voiceover_project_changed)
                return@runOperation
            }
            finished.session.apply(finished.sequenceId, command)
            if (usedEstimate) {
                val context = getApplication<Application>()
                editor.post(UserMessage.Toast(context.getString(R.string.mix_voiceover_timestamp_unavailable)))
            }
        }
    }

    fun measure(editor: EditorViewModel, preview: PreviewViewModel) {
        runOperation(editor, R.string.mix_voiceover_calibration_failed) {
            if (take != null) return@runOperation
            preview.pause()
            mutableCalibrating.value = true
            try {
                if (!withContext(Dispatchers.IO) { meter.measure() }) {
                    showBlocker(editor, R.string.mix_voiceover_calibration_failed, R.string.mix_voiceover_calibration_retry)
                }
            } finally {
                mutableCalibrating.value = false
            }
        }
    }

    private fun finishTake(take: VoiceoverRecording): Pair<Command.RecordVoiceover, Boolean>? {
        val timing = recorder.timing()
        val file = recorder.stop() ?: return null
        val measured = meter.checkedOffset(take.route, timing?.inputId)
        val offset = measured?.let { timing?.offsetAtCue(it, take.cueNanos) }
        val estimate = if (offset == null) DeviceBenchmark(getApplication()).profile()?.recordingLatencyUs ?: 0L else 0L
        val context = getApplication<Application>()
        val command = Command.RecordVoiceover(
            clipId = take.clipId,
            anchorUs = take.anchorUs,
            measuredUs = offset,
            estimatedUs = estimate,
            trackName = context.getString(R.string.mix_voiceover),
            media = Media(
                uri = Uri.fromFile(file).toString(),
                name = context.getString(R.string.mix_voiceover),
                sizeBytes = file.length(),
                modifiedMs = file.lastModified(),
            ),
        )
        return command to (measured != null && offset == null)
    }

    private fun runOperation(editor: EditorViewModel, title: Int, operation: suspend () -> Unit) {
        if (mutableBusy.value) return
        mutableBusy.value = true
        viewModelScope.launchReporting(getApplication(), editor, title) {
            try {
                operation()
            } finally {
                mutableRecording.value = take != null
                mutableBusy.value = false
            }
        }
    }

    private fun takeFile(directory: File): File {
        val folder = File(directory, VOICEOVER_DIR).apply { mkdirs() }
        return File(folder, "${UUID.randomUUID()}.wav")
    }

    private fun showBlocker(editor: EditorViewModel, title: Int, detail: Int) {
        val context = getApplication<Application>()
        editor.post(UserMessage.Blocker(context.getString(title), context.getString(detail)))
    }

    override fun onCleared() {
        meter.close()
        CoroutineScope(Dispatchers.IO).launch { runCatching { recorder.close() } }
        super.onCleared()
    }
}
