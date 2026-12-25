package app.framewell.ui.viewer

import android.app.Application
import android.util.Log
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.media3.common.Player
import app.framewell.R
import app.framewell.device.DeviceBenchmark
import app.framewell.device.DeviceProfile
import app.framewell.device.Pressure
import app.framewell.device.PressureSampler
import app.framewell.editor.EditorViewModel
import app.framewell.model.Project
import app.framewell.playback.PreviewController
import app.framewell.render.RenderOptions
import app.framewell.ui.feedback.reportFailure
import app.framewell.ui.viewer.guides.GuidePreferences
import app.framewell.ui.viewer.guides.GuideSettings
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

class PreviewViewModel(application: Application) : AndroidViewModel(application) {
    private val controller = PreviewController(application, ::reportPlaybackFailure)
    private val sampler = PressureSampler(application)
    private val benchmark = DeviceBenchmark(application)
    private val mutableSettings = MutableStateFlow(PreviewSettings())
    private val guidePreferences = GuidePreferences(application)
    private val mutableGuides = MutableStateFlow(guidePreferences.settings)
    private val deviceProfile = MutableStateFlow<DeviceProfile?>(null)
    private val playheads = SequencePlayheads()
    private var boundEditor: EditorViewModel? = null
    private var binding: Job? = null

    val activePlayer: StateFlow<Player> = controller.activePlayer
    val playing: StateFlow<Boolean> = controller.playing
    val positionUs: StateFlow<Long> = controller.positionUs
    val realtimeFps: StateFlow<Float> = controller.realtimeFps
    val droppingFrames: StateFlow<Boolean> = controller.droppingFrames
    val simplified: StateFlow<Boolean> = controller.simplified
    val settings: StateFlow<PreviewSettings> = mutableSettings.asStateFlow()
    val guides: StateFlow<GuideSettings> = mutableGuides.asStateFlow()

    init {
        sampler.start(viewModelScope)
        viewModelScope.launch { deviceProfile.value = measuredProfile() }
        viewModelScope.launch {
            combine(controller.activePlayer, mutableSettings.map(::effectiveVolume).distinctUntilChanged()) { active, volume ->
                active to volume
            }.collect { (active, volume) -> active.volume = volume }
        }
    }

    private suspend fun measuredProfile(): DeviceProfile? = try {
        benchmark.run()
    } catch (cancelled: CancellationException) {
        throw cancelled
    } catch (failure: Exception) {
        Log.w("PreviewViewModel", "Device benchmark failed, keeping the default preview cap", failure)
        null
    }

    fun bind(editor: EditorViewModel) {
        if (boundEditor === editor) return
        boundEditor = editor
        binding?.cancel()
        binding = viewModelScope.launch {
            val projects = editor.state.map { it.view }.distinctUntilChanged()
            combine(projects, playing, mutableSettings, sampler.pressure, deviceProfile) { project, isPlaying, settings, pressure, profile ->
                compose(project, isPlaying, settings, pressure, profile)
            }
                .distinctUntilChanged()
                .collect { apply(it) }
        }
    }

    fun togglePlayback() = if (playing.value) pause() else play()

    fun play() = controller.play()

    fun pause() = controller.pause()

    fun seekTo(timeUs: Long) = controller.seekTo(timeUs)

    fun setScale(scale: PreviewScale) = mutableSettings.update { it.copy(scale = scale) }

    fun setVolume(volume: Float) = mutableSettings.update { it.copy(volume = volume.coerceIn(0f, 1f)) }

    fun toggleDim() = mutableSettings.update { it.copy(dimmed = !it.dimmed) }

    fun setEffectsDisabled(disabled: Boolean) = mutableSettings.update { it.copy(effectsDisabled = disabled) }

    fun setGuides(guides: GuideSettings) {
        guidePreferences.settings = guides
        mutableGuides.value = guides
    }

    private fun reportPlaybackFailure(error: Throwable) {
        boundEditor?.let { editor ->
            reportFailure(getApplication(), editor, R.string.playback_failed_title, error, R.string.playback_failed_next_step)
        }
    }

    override fun onCleared() {
        binding?.cancel()
        sampler.stop()
        controller.release()
    }

    private fun compose(
        project: Project,
        isPlaying: Boolean,
        settings: PreviewSettings,
        pressure: Pressure,
        profile: DeviceProfile?,
    ): Composition = Composition(
        project = project,
        options = RenderOptions(
            useProxies = isPlaying,
            heightLimit = previewHeightLimit(
                scale = settings.scale,
                projectHeight = project.height,
                pressureScale = pressure.previewScale,
                deviceCap = if (isPlaying) profile?.maxPreviewHeight else project.height,
            ),
            disableEffects = settings.effectsDisabled,
            awaitDucking = false,
        ),
    )

    private fun apply(composition: Composition) {
        val resumeAt = playheads.resumeAt(composition.project, positionUs.value)
        controller.update(composition.project, composition.options)
        controller.seekTo(resumeAt)
        if (composition.options.useProxies) controller.play()
    }

    private data class Composition(val project: Project, val options: RenderOptions)
}
