package app.framewell.editor

import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.flow.first
import app.framewell.model.Track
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
import app.framewell.library.ProjectLibrary
import app.framewell.media.MediaImporter
import app.framewell.media.ProjectMediaCopier
import app.framewell.media.ProxyService
import app.framewell.media.removePartials
import kotlinx.coroutines.withContext
import kotlinx.coroutines.Dispatchers
import app.framewell.ui.mix.VOICEOVER_DIR
import app.framewell.media.Relinker
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.TrackKind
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
    private var session: ProjectSession? = null
    private var sessionJobs: List<Job> = emptyList()
    private val openLock = Mutex()
    private val mutableState = MutableStateFlow(EditorState())
    private val mutableMessages = Channel<UserMessage>(Channel.BUFFERED)

    val state: StateFlow<EditorState> = mutableState.asStateFlow()
    val messages = mutableMessages.receiveAsFlow()

    init {
        viewModelScope.launch {
            refreshProjects()
            restoreLastProject()
        }
        viewModelScope.launch { ProxyService.completed.collect { refreshView() } }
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

    fun insertOverlay(clip: Clip) = guarded(R.string.editor_add_clip_failed) {
        val sequenceId = state.value.view.sequenceId
        val track = overlayTrack(state.value.view, clip, state.value.selectedTrackId)
            ?: addTrack(sequenceId, TrackKind.video, R.string.timeline_track_video)
        val identified = clip.copy(id = UUID.randomUUID().toString())
        session?.apply(sequenceId, Command.AddClip(track.id, identified))
        selectClip(identified.id)
        selectTrack(track.id)
    }

    private suspend fun addTrack(sequenceId: String, kind: TrackKind, nameRes: Int): Track {
        val command = newTrackCommand(kind, nameRes)
        session?.apply(sequenceId, command)
        return state.mapNotNull { next -> next.view.sequences.firstOrNull { it.id == sequenceId }?.tracks?.firstOrNull { it.id == command.id } }.first()
    }

    private fun newTrackCommand(kind: TrackKind, nameRes: Int): Command.AddTrack {
        val number = state.value.view.tracks.count { it.kind == kind } + 1
        val name = getApplication<Application>().getString(nameRes, number)
        return Command.AddTrack(kind, name, UUID.randomUUID().toString())
    }

    fun insertIntoTimeline(mediaId: String, sourceInUs: Long = 0, durationUs: Long? = null) = guarded(R.string.editor_add_clip_failed) {
        val project = state.value.view
        val sequenceId = project.sequenceId
        val media = project.mediaById(mediaId) ?: return@guarded
        val kind = if (media.kind == MediaKind.audio) TrackKind.audio else TrackKind.video
        val selected = project.tracks.firstOrNull { it.id == state.value.selectedTrackId && it.kind == kind && !it.locked }
        val track = selected ?: project.tracks.firstOrNull { it.kind == kind && !it.locked }
        if (track == null) {
            post(UserMessage.Blocker(localized(R.string.editor_no_free_track_title), localized(kind.freeTrackHint())))
            return@guarded
        }
        val length = durationUs ?: media.durationUs.takeIf { it > 0 }?.minus(sourceInUs) ?: STILL_DURATION_US
        val start = track.clips.maxOfOrNull { it.endUs } ?: 0L
        val clip = Clip(mediaId = media.id, name = media.name, startUs = start, durationUs = length, sourceInUs = sourceInUs)
        if (kind == TrackKind.video && media.hasAudio) addLinked(sequenceId, track, clip) else session?.apply(sequenceId, Command.AddClip(track.id, clip))
    }

    private suspend fun addLinked(sequenceId: String, videoTrack: Track, clip: Clip) {
        val free = freeAudioTrack(clip)
        val newTrack = if (free == null) newTrackCommand(TrackKind.audio, R.string.timeline_track_audio) else null
        val audioTrackId = free?.id ?: requireNotNull(newTrack).id
        val linkId = UUID.randomUUID().toString()
        val picture = clip.copy(linkId = linkId, detachedAudio = true)
        val sound = clip.copy(linkId = linkId)
        val clips = listOf(Command.AddClip(videoTrack.id, picture), Command.AddClip(audioTrackId, sound))
        session?.apply(sequenceId, Command.Batch(listOfNotNull(newTrack) + clips))
    }

    private fun freeAudioTrack(clip: Clip): Track? = state.value.view.tracks.firstOrNull { track ->
        track.kind == TrackKind.audio && !track.locked && track.clips.none { it.startUs < clip.endUs && it.endUs > clip.startUs }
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
        session?.applyProject(ProjectCommand.UpdateMedia(replacement.copy(id = media.id, binId = media.binId, keywords = media.keywords)))
        if (!exact) post(UserMessage.Toast(localized(R.string.editor_relink_different_file, media.name)))
    }

    fun exportInterchange(format: Interchange, destination: Uri) = guarded(R.string.editor_export_failed) {
        val sequenceId = state.value.view.sequenceId
        val text = session?.export(format, sequenceId) ?: return@guarded
        kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) {
            val stream = getApplication<Application>().contentResolver.openOutputStream(destination, "wt")
                ?: throw java.io.IOException(localized(R.string.editor_destination_unwritable))
            stream.use { it.write(text.toByteArray()) }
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
                combine(opened.state, overlay.offline, ::Pair).collect { (snapshot, offline) -> publish(snapshot, offline) }
            },
            viewModelScope.launch { overlay.watch { opened.state.value.project.media } },
            viewModelScope.launch {
                opened.state.drop(1).collect { diagnostics.projectAcknowledged(it.project.sequenceId) }
            },
        )
        if (opened.state.value.restoredFromBackup) {
            post(UserMessage.Blocker(localized(R.string.editor_restored_title), localized(R.string.editor_restored_detail)))
        }
    }

    private suspend fun removePartialFiles(directory: File) = withContext(Dispatchers.IO) {
        listOf(ProjectMediaCopier.MEDIA_DIR, VOICEOVER_DIR).forEach { File(directory, it).removePartials() }
    }

    private fun publish(snapshot: SessionState, offline: Set<String>) = mutableState.update {
        val view = overlay.apply(snapshot.project, offline)
        val switched = view.sequenceId != it.view.sequenceId
        it.copy(
            session = snapshot,
            view = view,
            offlineIds = offline,
            selectedClipId = it.selectedClipId?.takeIf { id -> !switched && view.clipById(id) != null },
            selectedTrackId = it.selectedTrackId.takeUnless { switched },
        )
    }

    private fun refreshView() = publish(state.value.session, state.value.offlineIds)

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

    private fun guarded(@StringRes title: Int, block: suspend () -> Unit): Job = viewModelScope.launch { runReporting(title, block) }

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
            post(UserMessage.Blocker(localized(title), error.message ?: localized(R.string.error_unexpected)))
        }
    }

    private fun localized(@StringRes id: Int, vararg args: Any): String = getApplication<Application>().getString(id, *args)

    override fun onCleared() = closeSession()
}

@StringRes
private fun TrackKind.freeTrackHint(): Int = when (this) {
    TrackKind.video -> R.string.editor_no_free_track_video
    TrackKind.audio -> R.string.editor_no_free_track_audio
}

@StringRes
private fun MediaKind.replacementHint(): Int = when (this) {
    MediaKind.video -> R.string.editor_relink_wrong_type_video
    MediaKind.audio -> R.string.editor_relink_wrong_type_audio
    MediaKind.image -> R.string.editor_relink_wrong_type_image
}
