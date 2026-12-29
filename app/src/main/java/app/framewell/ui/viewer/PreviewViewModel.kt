package app.framewell.ui.viewer

import android.app.Application
import android.util.Log
import android.view.Surface
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.media3.common.Player
import app.framewell.device.benchmark.RendererProbes
import app.framewell.FramewellApp
import app.framewell.R
import app.framewell.device.DeviceBenchmark
import app.framewell.device.DeviceProfile
import app.framewell.device.PressureSampler
import app.framewell.device.response.cache.CacheRelease
import app.framewell.device.response.cache.ReleaseEvent
import app.framewell.editor.EditorViewModel
import app.framewell.model.Project
import app.framewell.model.Renderer
import app.framewell.playback.PreviewController
import app.framewell.playback.ReferenceSpan
import app.framewell.playback.loadReferenceSpans
import app.framewell.playback.referenceRouteProject
import app.framewell.playback.RendererFailure
import app.framewell.playback.SoftwareFrame
import app.framewell.preview.FrameTiming
import app.framewell.render.RenderOptions
import app.framewell.render.health.EffectFaults
import app.framewell.render.health.UnavailableSpan
import app.framewell.render.health.loadUnavailableSpans
import app.framewell.ui.feedback.reportFailure
import app.framewell.ui.viewer.guides.GuidePreferences
import app.framewell.ui.viewer.guides.GuideSettings
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.mapLatest
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class PreviewViewModel(application: Application) : AndroidViewModel(application) {
    private val controller = PreviewController(application, ::reportPlaybackFailure)
    private val sampler = PressureSampler(application)
    private val benchmark = DeviceBenchmark(application)
    private val previewPreferences = PreviewPreferences(application)
    private val mutableSettings = MutableStateFlow(PreviewSettings(previewFrameRate = previewPreferences.previewFrameRate))
    private val mutableScopeOptions = MutableStateFlow<ScopeOptions?>(null)
    private val guidePreferences = GuidePreferences(application)
    private val mutableGuides = MutableStateFlow(guidePreferences.settings)
    private val deviceProfile = MutableStateFlow<DeviceProfile?>(null)
    private val playheads = SequencePlayheads()
    private var comparisonProject: String? = null
    private var boundEditor: EditorViewModel? = null
    private var binding: Job? = null

    internal val comparison = ViewerComparison()
    internal var programBlackout = false
    internal val openGl = controller.openGl
    internal val softwareHdrRequest = controller::requestSoftwareHdr
    val activePlayer: StateFlow<Player> = controller.activePlayer
    val playing: StateFlow<Boolean> = controller.playing
    val positionUs: StateFlow<Long> = controller.positionUs
    val frameTiming: StateFlow<FrameTiming> = controller.frameTiming
    val simplified: StateFlow<Boolean> = controller.simplified
    internal val layerUnavailableSpans = controller.layerUnavailableSpans
    internal val externalSoftwareActive = controller.externalSoftwareActive
    internal val externalProgramReason = controller.externalProgramReason
    internal val programSoftwareFrame = controller.programSoftwareFrame
    val softwareActive: StateFlow<Boolean> = controller.softwareActive
    val softwareFallback: StateFlow<String?> = controller.softwareFallback
    val softwareFrame: StateFlow<SoftwareFrame?> = controller.softwareFrame
    val rendererFailure: StateFlow<RendererFailure?> = controller.rendererFailure

    internal fun attachSoftwareSurface(surface: Surface, width: Int, height: Int) =
        controller.attachSoftwareSurface(surface, width, height)

    internal fun detachSoftwareSurface(surface: Surface) = controller.detachSoftwareSurface(surface)
    private val mutableUnavailable = MutableStateFlow<List<UnavailableSpan>>(emptyList())
    internal val unavailableSpans: StateFlow<List<UnavailableSpan>> = mutableUnavailable.asStateFlow()
    private val mutableReferenceSpans = MutableStateFlow<List<ReferenceSpan>>(emptyList())
    internal val referenceSpans: StateFlow<List<ReferenceSpan>> = mutableReferenceSpans.asStateFlow()
    private val mutableHeldSpans = MutableStateFlow<List<HeldSpan>>(emptyList())
    internal val heldSpans: StateFlow<List<HeldSpan>> = mutableHeldSpans.asStateFlow()
    private var bypassed: Pair<Project, Project>? = null
    val settings: StateFlow<PreviewSettings> = mutableSettings.asStateFlow()
    internal val scopeRenderSettings: StateFlow<ScopeRenderSettings?> = combine(
        combine(mutableScopeOptions, controller.programOutputHeight) { options, outputHeight ->
            options to outputHeight
        },
        controller.openGl.active,
        controller.openGl.zeroCopyActive,
        combine(
            controller.rendererRoute,
            controller.rendererFailure,
            controller.externalSoftwareActive,
        ) { renderer, failure, externalSoftware -> Triple(renderer, failure, externalSoftware) },
    ) { (options, outputHeight), nativePreview, zeroCopy, (renderer, failure, externalSoftware) ->
        options?.let {
            ScopeRenderSettings(
                heightLimit = outputHeight ?: it.heightLimit,
                useProxies = it.useProxies,
                effects = if (outputHeight == null && !externalSoftware) it.effects else true,
                project = it.project,
                nativePreview = nativePreview && failure == null && !externalSoftware,
                zeroCopy = zeroCopy,
                renderer = if (externalSoftware) Renderer.software else renderer,
            )
        }
    }.stateIn(viewModelScope, SharingStarted.Eagerly, null)
    val guides: StateFlow<GuideSettings> = mutableGuides.asStateFlow()
    private val mutableDisplay = MutableStateFlow(DisplayFacts())
    val display: StateFlow<DisplayFacts> = combine(mutableDisplay, openGl.surfaceHdr) { facts, presented ->
        facts.copy(surfaceHdr = presented)
    }.stateIn(viewModelScope, SharingStarted.Eagerly, DisplayFacts())

    init {
        sampler.start(viewModelScope)
        viewModelScope.launch { deviceProfile.value = measuredProfile() }
        viewModelScope.launch {
            combine(controller.activePlayer, mutableSettings.map(::effectiveVolume).distinctUntilChanged()) { active, volume ->
                active to volume
            }.collect { (active, volume) ->
                active.volume = volume
                controller.setVolume(volume)
            }
        }
        viewModelScope.launch { CacheRelease.released.collect { releaseFor(it) } }
        viewModelScope.launch { (application as FramewellApp).foreground.collect { if (it) controller.restore() } }
    }

    private fun releaseFor(event: ReleaseEvent) {
        when (event) {
            ReleaseEvent.PROJECT_CLOSED -> if (!editorOpen()) {
                comparison.clearReference()
                comparison.diagnostic = null
                controller.close()
            }
            ReleaseEvent.BACKGROUNDED -> controller.unload()
            ReleaseEvent.MEMORY_TRIM -> controller.releaseDecoders()
        }
    }

    private fun editorOpen(): Boolean = boundEditor?.state?.value?.isOpen == true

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
            RendererProbes.await()
            val projects = editor.state.map { it.view }.distinctUntilChanged()
            launch { bindPreviewRate(projects) }
            launch {
                combine(projects, playing) { project, active -> if (active) project.frameRate else null }
                    .distinctUntilChanged()
                    .collect(sampler::setTimelineFrameRate)
            }
            launch { bindUnavailableSpans(projects) }
            launch { bindHeldSpans(projects) }
            launch { bindReferenceSpans(projects) }
            combine(projects, playing, mutableSettings, pressureScale(), deviceProfile) { project, isPlaying, settings, scale, profile ->
                compose(project, isPlaying, settings, scale, profile)
            }
                .distinctUntilChanged()
                .collect { apply(it) }
        }
    }

    private fun pressureScale(): Flow<Float> =
        combine(sampler.pressure, sampler.activeResponses) { pressure, active -> previewPressureScale(pressure, active) }
            .distinctUntilChanged()

    private suspend fun bindPreviewRate(projects: Flow<Project>) {
        combine(projects.map { it.frameRate }.distinctUntilChanged(), mutableSettings) { timelineFps, settings ->
            effectivePreviewRate(settings, timelineFps)
        }
            .distinctUntilChanged()
            .collect { controller.setPreviewFrameRate(it) }
    }

    private suspend fun bindUnavailableSpans(projects: Flow<Project>) {
        combine(projects, controller.simplified, EffectFaults.reportCount) { project, fallback, _ ->
            project to fallback
        }
            .mapLatest { (project, fallback) ->
                withContext(Dispatchers.Default) { loadUnavailableSpans(project, fallback) }
            }
            .collect { mutableUnavailable.value = it }
    }

    private suspend fun bindHeldSpans(projects: Flow<Project>) {
        projects
            .mapLatest { project -> withContext(Dispatchers.Default) { loadHeldSpans(project) } }
            .collect { mutableHeldSpans.value = it }
    }

    private suspend fun bindReferenceSpans(projects: Flow<Project>) {
        projects
            .mapLatest { project -> withContext(Dispatchers.Default) { loadReferenceSpans(project) } }
            .collect { mutableReferenceSpans.value = it }
    }

    fun togglePlayback() = if (playing.value) pause() else play()

    fun play() = controller.play()

    internal fun setExternalProgram(active: Boolean, outputHeight: Int?) =
        controller.setExternalProgram(active, outputHeight)

    fun useProjectRenderer() = controller.useProjectRenderer()

    fun dismissRendererFailure() = controller.dismissRendererFailure()

    fun retryRenderer() = controller.retryRenderer()

    fun switchToSoftwareRenderer() = controller.switchToSoftwareRenderer()

    fun pause() = controller.pause()

    fun seekTo(timeUs: Long) = controller.seekTo(timeUs)

    fun setScale(scale: PreviewScale) = mutableSettings.update { it.copy(scale = scale) }

    fun setVolume(volume: Float) = mutableSettings.update { it.copy(volume = volume.coerceIn(0f, 1f)) }

    fun toggleDim() = mutableSettings.update { it.copy(dimmed = !it.dimmed) }

    fun setEffectsDisabled(disabled: Boolean) = mutableSettings.update { it.copy(effectsDisabled = disabled) }

    fun setReferenceRoute(on: Boolean) = mutableSettings.update { it.copy(referenceRoute = on) }

    fun setPreviewFrameRate(fps: Float?) {
        val usable = validPreviewRate(fps)
        previewPreferences.previewFrameRate = usable
        mutableSettings.update { it.copy(previewFrameRate = usable) }
    }

    fun setGuides(guides: GuideSettings) {
        guidePreferences.settings = guides
        mutableGuides.value = guides
    }

    fun reportDisplay(facts: DisplayFacts) {
        mutableDisplay.value = facts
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
        pressureScale: Float,
        profile: DeviceProfile?,
    ): Composition = Composition(
        project = if (settings.referenceRoute) monitorProject(project) else project,
        options = previewRenderOptions(settings, isPlaying, project.height, pressureScale, profile),
    )

    private fun monitorProject(project: Project): Project {
        val cached = bypassed
        if (cached != null && cached.first === project) return cached.second
        return referenceRouteProject(project).also { bypassed = project to it }
    }

    private fun apply(composition: Composition) {
        mutableScopeOptions.value = ScopeOptions(
            heightLimit = composition.options.heightLimit,
            useProxies = composition.options.useProxies,
            effects = !composition.options.disableEffects,
            project = composition.project,
        )
        if (!editorOpen()) return
        if (comparisonProject != composition.project.id) {
            comparisonProject = composition.project.id
            comparison.clearReference()
            comparison.diagnostic = null
        }
        val resumeAt = playheads.resumeAt(composition.project, positionUs.value)
        if (controller.update(composition.project, composition.options)) controller.seekTo(resumeAt)
        if (composition.options.useProxies) controller.play()
    }

    private data class Composition(val project: Project, val options: RenderOptions)

    private data class ScopeOptions(
        val heightLimit: Int?,
        val useProxies: Boolean,
        val effects: Boolean,
        val project: Project,
    )
}

internal data class ScopeRenderSettings(
    val project: Project,
    val heightLimit: Int?,
    val useProxies: Boolean,
    val effects: Boolean,
    val nativePreview: Boolean,
    val zeroCopy: Boolean,
    val renderer: app.framewell.model.Renderer,
)
