package app.framewell.ui.captions

import android.app.Application
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import app.framewell.editor.EditorState
import app.framewell.editor.EditorViewModel
import app.framewell.device.PressureSampler
import app.framewell.device.response.policy.PressureResponse
import app.framewell.engine.CaptionMode
import app.framewell.engine.CaptionPlanRequest
import app.framewell.engine.SubtitleCue
import app.framewell.engine.planCaptions
import app.framewell.ml.InferenceRoute
import app.framewell.ml.SkippedRoute
import app.framewell.ml.speech.SpeechClip
import app.framewell.ml.speech.SpeechListener
import app.framewell.ml.speech.SpeechPhase
import app.framewell.ml.speech.SpeechTranscriber
import app.framewell.ml.speech.SpeechUnavailable
import app.framewell.model.ClipKind
import app.framewell.model.MediaKind
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext

internal data class SpeechSource(val sequenceId: String, val uri: Uri, val clip: SpeechClip)

internal sealed interface SpeechCaptionState {
    data object Idle : SpeechCaptionState

    data class Running(val phase: SpeechPhase, val fraction: Float, val paused: Boolean = false) : SpeechCaptionState

    data class Done(
        val added: Int,
        val route: InferenceRoute,
        val skipped: List<SkippedRoute>,
        val languages: List<String>,
    ) : SpeechCaptionState

    data class Failed(val message: String, val skipped: List<SkippedRoute>) : SpeechCaptionState
}

internal class SpeechCaptionViewModel(application: Application) : AndroidViewModel(application) {
    private val mutableState = MutableStateFlow<SpeechCaptionState>(SpeechCaptionState.Idle)
    private val sampler = PressureSampler(application)
    val state: StateFlow<SpeechCaptionState> = mutableState.asStateFlow()
    private var source: SpeechSource? = null

    init {
        sampler.start(viewModelScope)
    }

    override fun onCleared() {
        sampler.stop()
        super.onCleared()
    }

    fun start(editor: EditorViewModel, next: SpeechSource) {
        source = next
        launchTranscription(editor, next)
    }

    fun retry(editor: EditorViewModel) {
        source?.let { launchTranscription(editor, it) }
    }

    fun dismiss() {
        mutableState.value = SpeechCaptionState.Idle
    }

    private fun launchTranscription(editor: EditorViewModel, request: SpeechSource) {
        mutableState.value = SpeechCaptionState.Running(SpeechPhase.Downloading, 0f)
        viewModelScope.launch {
            try {
                val transcript = withContext(Dispatchers.IO) {
                    val context = coroutineContext
                    SpeechTranscriber(getApplication<Application>(), progressListener()) {
                        if (PressureResponse.PauseMlJobs in sampler.activeResponses.value) {
                            val running = mutableState.value as? SpeechCaptionState.Running
                            if (running != null) mutableState.value = running.copy(paused = true)
                            runBlocking(context) {
                                sampler.activeResponses.first { PressureResponse.PauseMlJobs !in it }
                            }
                            if (running != null) mutableState.value = running.copy(paused = false)
                        }
                    }.transcribe(request.uri, request.clip)
                }
                val added = applyCaptions(editor, request.sequenceId, transcript.cues)
                mutableState.value = SpeechCaptionState.Done(added, transcript.route, transcript.skipped, transcript.languages)
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (unavailable: SpeechUnavailable) {
                mutableState.value = SpeechCaptionState.Failed(unavailable.message.orEmpty(), unavailable.skipped)
            } catch (failure: Exception) {
                mutableState.value = SpeechCaptionState.Failed(failure.message ?: failure.javaClass.simpleName, emptyList())
            }
        }
    }

    private fun progressListener() = SpeechListener { phase, fraction ->
        mutableState.value = SpeechCaptionState.Running(phase, fraction)
    }

    private suspend fun applyCaptions(editor: EditorViewModel, sequenceId: String, cues: List<SubtitleCue>): Int {
        if (cues.isEmpty()) return 0
        val target = editor.state.value.view.showing(sequenceId)
            ?: throw IllegalStateException("The sequence with the clip is no longer open")
        val plan = withContext(Dispatchers.IO) {
            planCaptions(CaptionPlanRequest(cues, 0L, CaptionMode.merge, captionTracks(target)))
        }
        editor.applyAllTo(sequenceId, captionCommands(plan))
        return plan.placements.size
    }
}

internal fun speechSourceOf(state: EditorState): SpeechSource? {
    val clip = state.selectedClip ?: return null
    if (clip.kind != ClipKind.media) return null
    val media = state.view.mediaById(clip.mediaId) ?: return null
    if (!media.hasAudio && media.kind != MediaKind.audio) return null
    val speechClip = SpeechClip(clip.startUs, clip.sourceInUs, clip.durationUs, clip.speed.toDouble(), clip.speedKeys)
    return SpeechSource(state.view.sequenceId, Uri.parse(media.uri), speechClip)
}
