package app.framewell.ui.mix

import android.app.Application
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import app.framewell.R
import app.framewell.device.DeviceBenchmark
import app.framewell.device.VoiceoverRecorder
import app.framewell.device.recording.RecordingFormat
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.model.TrackRole
import app.framewell.ui.feedback.launchReporting
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import java.io.File

internal const val VOICEOVER_DIR = "voiceover"
private const val WAV_HEADER_BYTES = 44L
private const val MICROS_PER_SECOND = 1_000_000L
private const val COMMIT_TIMEOUT_MS = 5_000L

class VoiceoverViewModel(application: Application) : AndroidViewModel(application) {
    private val recorder = VoiceoverRecorder(application)
    private val gate = Mutex()
    private val mutableRecording = MutableStateFlow(false)
    private var takeStartUs: Long? = null

    val recording: StateFlow<Boolean> = mutableRecording.asStateFlow()
    val levelDb: StateFlow<Float> = recorder.levelDb
    val clipping: StateFlow<Boolean> = recorder.clipping

    fun inputName(): String = recorder.inputName()

    fun setHeadphoneMonitoring(enabled: Boolean) = recorder.setHeadphoneMonitoring(enabled)

    fun start(editor: EditorViewModel, playheadUs: Long) {
        val directory = editor.state.value.directory
        if (directory == null) {
            editor.post(UserMessage.Toast(getApplication<Application>().getString(R.string.mix_voiceover_no_project)))
            return
        }
        viewModelScope.launchReporting(getApplication(), editor, R.string.mix_voiceover_failed) {
            gate.withLock {
                if (takeStartUs != null) return@withLock
                withContext(Dispatchers.IO) { recorder.start(takeFile(directory)) }
                takeStartUs = playheadUs
                mutableRecording.value = true
            }
        }
    }

    fun stop(editor: EditorViewModel) {
        viewModelScope.launchReporting(getApplication(), editor, R.string.mix_voiceover_failed) {
            val (file, startUs) = gate.withLock { finishTake() } ?: return@launchReporting
            commitTake(editor, file, startUs)
        }
    }

    private suspend fun finishTake(): Pair<File, Long>? {
        val startUs = takeStartUs ?: return null
        takeStartUs = null
        mutableRecording.value = false
        val file = withContext(Dispatchers.IO) { recorder.stop() } ?: return null
        return file to startUs
    }

    override fun onCleared() {
        if (mutableRecording.value) recorder.stop()
        super.onCleared()
    }

    private fun takeFile(directory: File): File {
        val folder = File(directory, VOICEOVER_DIR).apply { mkdirs() }
        return File(folder, "${System.currentTimeMillis()}.wav")
    }

    private suspend fun commitTake(editor: EditorViewModel, file: File, playheadUs: Long) {
        val durationUs = voiceoverDurationUs(file.length())
        val latencyUs = withContext(Dispatchers.IO) { DeviceBenchmark(getApplication()).profile()?.recordingLatencyUs ?: 0L }
        val shiftedUs = playheadUs - latencyUs
        val sourceInUs = (-shiftedUs).coerceAtLeast(0L)
        val clipDurationUs = durationUs - sourceInUs
        if (clipDurationUs <= 0L) {
            editor.post(UserMessage.Toast(getApplication<Application>().getString(R.string.mix_voiceover_empty)))
            return
        }
        val mediaId = registerMedia(editor, file, durationUs)
        val track = addNarrationTrack(editor)
        val clip = Clip(
            mediaId = mediaId,
            name = file.nameWithoutExtension,
            startUs = shiftedUs.coerceAtLeast(0L),
            durationUs = clipDurationUs,
            sourceInUs = sourceInUs,
        )
        editor.apply(Command.AddClip(track.id, clip)).join()
    }

    private suspend fun registerMedia(editor: EditorViewModel, file: File, durationUs: Long): String {
        val uri = Uri.fromFile(file).toString()
        editor.addMedia(
            Media(
                uri = uri,
                name = file.nameWithoutExtension,
                kind = MediaKind.audio,
                durationUs = durationUs,
                sizeBytes = file.length(),
                modifiedMs = file.lastModified(),
                hasAudio = true,
            ),
        )
        return editor.awaitProject { view -> view.media.firstOrNull { it.uri == uri }?.id }
    }

    private suspend fun addNarrationTrack(editor: EditorViewModel): Track {
        val number = editor.state.value.view.tracks.count { it.role == TrackRole.narration } + 1
        val name = getApplication<Application>().getString(R.string.mix_narration_track, number)
        editor.apply(Command.AddTrack(TrackKind.audio, name)).join()
        val created = editor.awaitProject { view -> view.tracks.lastOrNull { it.name == name && it.kind == TrackKind.audio } }
        editor.apply(Command.UpdateTrack(created.copy(role = TrackRole.narration))).join()
        return created
    }

    private suspend fun <T : Any> EditorViewModel.awaitProject(pick: (Project) -> T?): T =
        withTimeoutOrNull(COMMIT_TIMEOUT_MS) { state.map { pick(it.view) }.filterNotNull().first() }
            ?: error(getApplication<Application>().getString(R.string.mix_voiceover_timeout))

    private fun voiceoverDurationUs(sizeBytes: Long): Long {
        val pcmBytes = (sizeBytes - WAV_HEADER_BYTES).coerceAtLeast(0L)
        return pcmBytes * MICROS_PER_SECOND / (RecordingFormat.SAMPLE_RATE.toLong() * RecordingFormat.BYTES_PER_FRAME)
    }
}
