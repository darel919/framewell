package app.framewell.editor

import app.framewell.R
import android.app.Application
import android.net.Uri
import androidx.annotation.StringRes
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import app.framewell.FramewellApp
import app.framewell.diagnostics.LogLevel
import app.framewell.diagnostics.reopensAutomatically
import app.framewell.engine.Command
import app.framewell.engine.ProjectCommand
import app.framewell.engine.Interchange
import app.framewell.engine.ProjectReadOnlyException
import app.framewell.engine.ProjectSession
import app.framewell.engine.SessionState
import app.framewell.export.FolderPublish
import app.framewell.export.FolderPublisher
import app.framewell.export.FolderTempDocuments
import app.framewell.library.ProjectLibrary
import app.framewell.media.MediaImporter
import app.framewell.media.ProjectMediaCopier
import app.framewell.media.ProxyService
import app.framewell.media.proxy.ProxyVerdict
import app.framewell.media.removePartials
import app.framewell.media.source.reprobeColourEvidence
import app.framewell.media.source.reprobeVideoTrack
import kotlinx.coroutines.withContext
import kotlinx.coroutines.Dispatchers
import app.framewell.ui.feedback.userMessage
import app.framewell.ui.mix.VOICEOVER_DIR
import app.framewell.media.Relinker
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.MediaKind
import java.io.File
import java.util.UUID
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

class EditorViewModel(application: Application) : AndroidViewModel(application) {
    private val library = ProjectLibrary(application)
    private val importer = MediaImporter(application)
    private val relinker = Relinker(application)
    private val overlay = SourceOverlay(application)
    internal var session: ProjectSession? = null
    private var sessionJobs: List<Job> = emptyList()
    private val openLock = Mutex()
    private val sourceTrackLock = Mutex()
    private val mutableState = MutableStateFlow(EditorState())
    private val mutableMessages = Channel<UserMessage>(Channel.BUFFERED)

    val state: StateFlow<EditorState> = mutableState.asStateFlow()
    val messages = mutableMessages.receiveAsFlow()

    init {
        viewModelScope.launch {
            refreshProjects()
            restoreLastProject()
        }
        viewModelScope.launch { ProxyService.completed.collect { refreshProxies() } }
    }

    private val diagnostics get() = (getApplication<Application>() as FramewellApp).diagnostics

    private suspend fun restoreLastProject() {
        val last = library.lastOpen ?: return
        if (diagnostics.awaitPreviousExit()?.reopensAutomatically == false) {
            mutableState.update { it.copy(recoverableDirectory = last) }
        } else {
            reopen(last)
        }
    }

    fun reopenRecoverable() {
        val directory = state.value.recoverableDirectory ?: return
        viewModelScope.launch { reopen(directory) }
    }

    private suspend fun reopen(directory: File) = runReporting(R.string.editor_reopen_failed) {
        library.lastOpen = null
        openDirectory(directory)
    }

    fun createProject(name: String) = guarded(R.string.editor_create_failed) {
        openDirectory(library.newDirectory(), name)
    }

    fun openProject(directory: File) = guarded(R.string.editor_open_failed) { openDirectory(directory) }

    fun reopenAfter(directory: File, @StringRes title: Int, change: suspend () -> Unit) = guarded(title) {
        openLock.withLock {
            closeSession()
            try {
                change()
            } finally {
                openSession(directory)
            }
        }
    }

    fun closeProject() {
        closeSession()
        library.lastOpen = null
        mutableState.value = EditorState()
        viewModelScope.launch { refreshProjects() }
    }

    fun apply(command: Command): Job = applyTo(state.value.view.sequenceId, command)

    fun applyTo(sequenceId: String, command: Command): Job {
        val target = session
        return guarded(R.string.editor_edit_failed) { target?.apply(sequenceId, command) }
    }

    fun applyProject(command: ProjectCommand) = guarded(R.string.editor_edit_failed) { session?.applyProject(command) }

    fun applyAll(commands: List<Command>) = applyAllTo(state.value.view.sequenceId, commands)

    fun applyAllTo(sequenceId: String, commands: List<Command>) {
        if (commands.isNotEmpty()) applyTo(sequenceId, commands.singleOrNull() ?: Command.Batch(commands))
    }

    fun editClipIn(sequenceId: String, clipId: String, change: (Clip) -> Clip) {
        val clip = state.value.view.showing(sequenceId)?.clipById(clipId)
        if (clip == null) {
            post(UserMessage.Toast(localized(R.string.editor_target_missing)))
            return
        }
        applyTo(sequenceId, Command.UpdateClip(change(clip)))
    }

    fun undo() {
        val sequenceId = state.value.view.sequenceId
        guarded(R.string.editor_undo_failed) { session?.undo(sequenceId) }
    }

    fun redo() {
        val sequenceId = state.value.view.sequenceId
        guarded(R.string.editor_redo_failed) { session?.redo(sequenceId) }
    }

    fun placeSource(edit: SourceEdit): Job {
        val view = state.value.view
        val selectedTrackId = state.value.selectedTrackId
        return guarded(R.string.editor_add_clip_failed) {
            applyAllTo(view.sequenceId, sourceEditCommands(getApplication(), view, selectedTrackId, edit))
        }
    }

    fun matchSource(mediaId: String, positionUs: Long) = mutableState.update {
        it.copy(sourceMatch = SourceMatch(mediaId, positionUs, System.nanoTime()))
    }

    fun consumeSourceMatch() = mutableState.update { it.copy(sourceMatch = null) }

    fun selectClip(clipId: String?) = mutableState.update {
        it.copy(selectedClipId = clipId, selectedTrackId = clipId?.let { id -> it.view.trackOfClip(id)?.id } ?: it.selectedTrackId)
    }

    fun selectTrack(trackId: String?) = mutableState.update { it.copy(selectedTrackId = trackId) }

    fun import(uris: List<Uri>) = guarded(R.string.editor_import_failed) {
        session?.requireWritable()
        mutableState.update { it.copy(busy = true) }
        try {
            uris.forEach { importOne(it) }
        } finally {
            mutableState.update { it.copy(busy = false) }
        }
    }

    fun addMedia(media: Media) = guarded(R.string.editor_add_media_failed) { register(media) }

    fun selectSourceVideoTrack(mediaId: String, trackIndex: Int) = guarded(R.string.editor_source_track_failed) {
        sourceTrackLock.withLock {
            val target = session ?: return@guarded
            target.requireWritable()
            val media = state.value.view.mediaById(mediaId) ?: return@guarded
            if (media.selectedVideoTrackIndex == trackIndex) return@guarded
            val probed = withContext(Dispatchers.IO) {
                reprobeVideoTrack(getApplication(), Uri.parse(media.uri), trackIndex)
                    ?: error("The selected source video track could not be inspected.")
            }
            probed.videoTracks.firstOrNull { it.index == trackIndex }
                ?: error("The selected source video track is no longer available.")
            if (session !== target) return@guarded
            val current = state.value.view.mediaById(mediaId) ?: return@guarded
            if (current.uri != media.uri || current.selectedVideoTrackIndex != media.selectedVideoTrackIndex) {
                return@guarded
            }
            val updated = current.copy(
                videoTracks = probed.videoTracks,
                selectedVideoTrackIndex = trackIndex,
                width = probed.width,
                height = probed.height,
                durationUs = probed.durationUs,
                frameRate = probed.frameRate,
                hasAudio = probed.hasAudio,
                colour = probed.videoFacts?.colour(),
                colourEvidence = probed.colourEvidence,
                sourceRevision = (current.sourceRevision ?: 0L).let {
                    if (it == Long.MAX_VALUE) it else it + 1L
                },
                proxyPath = null,
            )
            target.applyProject(ProjectCommand.UpdateMedia(updated))
            if (!updated.offline) {
                state.value.directory?.let { directory ->
                    ProxyService.enqueue(getApplication(), directory, updated)
                }
            }
        }
    }

    fun relink(mediaId: String, uri: Uri) = guarded(R.string.editor_relink_failed) {
        val media = state.value.view.mediaById(mediaId) ?: return@guarded
        val directory = state.value.directory ?: return@guarded
        session?.requireWritable()
        val replacement = importer.import(uri, directory)
        val exact = relinker.matches(media, uri)
        if (!exact && replacement.kind != media.kind) {
            post(UserMessage.Blocker(localized(R.string.editor_relink_wrong_type_title), localized(media.kind.replacementHint(), media.name)))
            return@guarded
        }
        session?.applyProject(
            ProjectCommand.UpdateMedia(
                replacement.copy(
                    id = media.id,
                    binId = media.binId,
                    keywords = media.keywords,
                ),
            ),
        )
        if (!exact) post(UserMessage.Toast(localized(R.string.editor_relink_different_file, media.name)))
    }

    fun exportInterchange(format: Interchange, folder: Uri, name: String, mimeType: String) = guarded(R.string.editor_export_failed) {
        val sequenceId = state.value.view.sequenceId
        val text = session?.export(format, sequenceId) ?: return@guarded
        withContext(Dispatchers.IO) {
            val application = getApplication<Application>()
            val staged = File.createTempFile("interchange", null, application.cacheDir)
            try {
                staged.writeText(text)
                FolderPublisher(application, folder, FolderTempDocuments(application)).publish(
                    FolderPublish(
                        staged = staged,
                        jobId = "interchange-$sequenceId-${format.name}",
                        displayName = name,
                        mimeType = mimeType,
                        prior = null,
                        plannedName = null,
                        recordName = {},
                        record = {},
                    ),
                )
            } finally {
                staged.delete()
            }
        }
        post(UserMessage.Toast(localized(R.string.editor_saved)))
    }

    fun post(message: UserMessage) {
        mutableMessages.trySend(message)
    }

    private suspend fun importOne(uri: Uri) {
        runReporting(R.string.editor_import_failed) {
            val directory = state.value.directory ?: return@runReporting
            val media = importer.import(uri, directory)
            register(media)
        }
    }

    private suspend fun register(media: Media) {
        val identified = media.copy(id = UUID.randomUUID().toString())
        session?.applyProject(ProjectCommand.AddMedia(identified))
        val directory = state.value.directory ?: return
        if (identified.kind == MediaKind.video) ProxyService.enqueue(getApplication(), directory, identified)
    }

    private suspend fun openDirectory(directory: File, name: String = localized(R.string.default_project_name)) = openLock.withLock {
        closeSession()
        openSession(directory, name)
    }

    private suspend fun openSession(directory: File, name: String = localized(R.string.default_project_name)) {
        removePartialFiles(directory)
        val opened = ProjectSession.open(directory, name)
        session = opened
        library.lastOpen = directory
        mutableState.value = EditorState(directory = directory, projects = state.value.projects)
        diagnostics.projectOpened(directory.name, opened.state.value.project.sequenceId)
        sessionJobs = listOf(
            viewModelScope.launch {
                combine(opened.state, overlay.offline, ::Pair).collect { (snapshot, offline) ->
                    verifiedProxies = overlay.verifiedProxies(snapshot.project.media)
                    proxyRevision = overlay.proxyRevision(verifiedProxies)
                    proxyVerdicts = overlay.proxyVerdicts(snapshot.project.media)
                    requeueRegenerations(snapshot.project.media)
                    publish(snapshot, offline)
                    publishWarnings()
                }
            },
            viewModelScope.launch { overlay.watch { opened.state.value.project.media } },
            viewModelScope.launch { reprobeOnOpen(opened) },
            viewModelScope.launch {
                opened.state.drop(1).collect { diagnostics.projectAcknowledged(it.project.sequenceId) }
            },
        )
        if (opened.state.value.restoredFromBackup) {
            post(UserMessage.Blocker(localized(R.string.editor_restored_title), localized(R.string.editor_restored_detail)))
        }
    }

    private var verifiedProxies = emptyMap<String, String>()
    private var proxyRevision = ""
    private var proxyVerdicts = emptyMap<String, ProxyVerdict>()

    private suspend fun removePartialFiles(directory: File) = withContext(Dispatchers.IO) {
        listOf(ProjectMediaCopier.MEDIA_DIR, VOICEOVER_DIR).forEach { File(directory, it).removePartials() }
    }

    private fun publish(snapshot: SessionState, offline: Set<String>) = mutableState.update {
        val view = overlay.apply(snapshot.project, offline, verifiedProxies)
        val switched = view.sequenceId != it.view.sequenceId
        it.copy(
            session = snapshot,
            view = view,
            offlineIds = offline,
            proxyRevision = proxyRevision,
            selectedClipId = it.selectedClipId?.takeIf { id -> !switched && view.clipById(id) != null },
            selectedTrackId = it.selectedTrackId.takeUnless { switched },
        )
    }

    private fun refreshView() = publish(state.value.session, state.value.offlineIds)

    private suspend fun publishWarnings() {
        val warnings = overlay.proxyWarnings(state.value.view, proxyVerdicts)
        mutableState.update { it.copy(proxyWarnings = warnings) }
    }

    private suspend fun refreshProxies() {
        val previous = verifiedProxies
        val media = state.value.session.project.media
        verifiedProxies = overlay.verifiedProxies(media)
        proxyRevision = overlay.proxyRevision(verifiedProxies)
        proxyVerdicts = overlay.proxyVerdicts(media)
        requeueRegenerations(media)
        session?.let { reprobeChangedSources(it, media, previous, verifiedProxies) }
        refreshView()
        publishWarnings()
    }

    private suspend fun requeueRegenerations(media: List<Media>) {
        val directory = state.value.directory ?: return
        overlay.regenerations(media, proxyVerdicts).forEach { ProxyService.enqueue(getApplication(), directory, it) }
    }

    private suspend fun reprobeOnOpen(target: ProjectSession) {
        val media = target.state.value.project.media
        reprobeChangedSources(target, media, emptyMap(), overlay.verifiedProxies(media))
    }

    private suspend fun reprobeChangedSources(
        target: ProjectSession,
        media: List<Media>,
        previous: Map<String, String>,
        current: Map<String, String>,
    ) {
        val measured = overlay.measuredSources(media)
        val stale = overlay.proxiesToReprobe(media.filter { it.id in measured }, previous, current, measured)
        media.filter { it.id in stale }.forEach { item ->
            val source = measured.getValue(item.id)
            val changed = item.probedFingerprint != null && item.probedFingerprint != source.fingerprint
            val evidence = withContext(Dispatchers.IO) {
                item.selectedVideoTrackIndex?.let { trackIndex ->
                    reprobeColourEvidence(getApplication(), Uri.parse(item.uri), trackIndex)
                }
            } ?: return@forEach
            val probed = item.copy(
                sizeBytes = source.sizeBytes,
                modifiedMs = source.modifiedMs,
                edgeHash = source.edgeHash,
                colourEvidence = evidence,
                probedFingerprint = source.fingerprint,
            )
            if (probed == item) return@forEach
            target.applyProject(ProjectCommand.UpdateMedia(probed))
            if (changed) post(UserMessage.Toast(localized(R.string.editor_source_changed, item.name)))
        }
    }

    suspend fun refreshProjects() {
        val projects = library.list()
        mutableState.update { it.copy(projects = projects) }
    }

    private fun closeSession() {
        sessionJobs.forEach(Job::cancel)
        sessionJobs = emptyList()
        session?.close()
        session = null
        diagnostics.projectClosed()
    }

    internal fun guarded(@StringRes title: Int, block: suspend () -> Unit): Job = viewModelScope.launch { runReporting(title, block) }

    private suspend fun runReporting(@StringRes title: Int, block: suspend () -> Unit) {
        try {
            block()
        } catch (error: CancellationException) {
            throw error
        } catch (error: ProjectReadOnlyException) {
            post(UserMessage.Blocker(localized(title), localized(R.string.editor_read_only_refused)))
        } catch (error: Exception) {
            val key = getApplication<Application>().resources.getResourceEntryName(title)
            diagnostics.record(LogLevel.ERROR, "editor", "$key: $error")
            post(UserMessage.Blocker(localized(title), error.userMessage(getApplication())))
        }
    }

    private fun localized(@StringRes id: Int, vararg args: Any): String = getApplication<Application>().getString(id, *args)

    override fun onCleared() = closeSession()
}
