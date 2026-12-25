package app.framewell.ui.timeline

import android.content.Context
import android.net.Uri
import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.audio.analysis.TimeRange
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Marker
import app.framewell.model.Project
import app.framewell.model.TextStyle
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.covers
import app.framewell.ui.viewer.logFailure
import app.framewell.ui.viewer.sourceTimeAt
import java.util.UUID
import kotlinx.coroutines.CancellationException

private const val OVERLAY_DURATION_US = 3_000_000L
private const val GENERATOR_DURATION_US = 5_000_000L
private const val MIN_BEAT_SPEED = 0.01

class TimelineActions(
    private val context: Context,
    private val editor: EditorViewModel,
    private val preview: PreviewViewModel,
    private val ts: TimelineState,
) {
    private val project: Project get() = editor.state.value.view
    private val playheadUs: Long get() = preview.positionUs.value

    fun perform(action: TimelineAction) {
        when (action) {
            TimelineAction.PlayPause -> preview.togglePlayback()
            TimelineAction.Split -> split()
            TimelineAction.Delete -> deleteSelection(ripple = false)
            TimelineAction.RippleDelete -> deleteSelection(ripple = true)
            TimelineAction.Undo -> editor.undo()
            TimelineAction.Redo -> editor.redo()
            TimelineAction.TrimStart -> trimToPlayhead(Edge.start)
            TimelineAction.TrimEnd -> trimToPlayhead(Edge.end)
            TimelineAction.AddMarker -> addMarker()
            TimelineAction.MatchFrame -> editor.state.value.selectedClip?.let { matchFrame(it) }
            TimelineAction.RangeIn -> setRangeIn()
            TimelineAction.RangeOut -> setRangeOut()
            TimelineAction.ClearRange -> clearRange()
            TimelineAction.SelectInRange -> selectInRange()
            TimelineAction.RippleDeleteRange -> rippleDeleteRange()
            TimelineAction.CopyAttributes -> copyAttributes()
            TimelineAction.PasteAttributes -> openPasteAttributes()
        }
    }

    fun seek(timeUs: Long) = preview.seekTo(timeUs)

    fun tapClip(clip: Clip) {
        val track = project.trackOfClip(clip.id)
        val reached = if (track != null && ts.selectForward) forwardOnTrack(track, clip) else setOf(clip.id)
        ts.selectedIds = expandLinked(project, reached, ts.linkedSelection)
        editor.selectClip(clip.id)
    }

    fun tapBackground() {
        ts.selectedIds = emptySet()
        editor.selectClip(null)
    }

    fun tapTrack(track: Track) = editor.selectTrack(track.id)

    fun split() {
        val at = playheadUs
        val clips = targetClips(at)
        dispatch(splitCommands(clips, at))
    }

    fun deleteSelection(ripple: Boolean) {
        val ids = selectedUnlockedClips().map { it.id }
        if (ids.isEmpty()) return
        dispatch(if (ripple) rippleDeleteCommands(editor.state.value.view, ids) else removeCommands(ids, ripple = false))
        ts.selectedIds = emptySet()
        editor.selectClip(null)
    }

    fun applyAll(commands: List<Command>) = dispatch(commands)

    fun trimToPlayhead(edge: Edge) {
        val at = playheadUs
        val commands = targetClips(at).mapNotNull { clip ->
            val delta = if (edge == Edge.start) at - clip.startUs else at - clip.endUs
            if (at > clip.startUs && at < clip.endUs && delta != 0L) Command.Trim(clip.id, edge, delta, TrimMode.normal) else null
        }
        dispatch(commands)
    }

    fun addMarker() {
        val marker = Marker(
            timeUs = playheadUs,
            name = context.getString(R.string.timeline_marker_name, project.markers.size + 1),
            colorArgb = MARKER_PALETTE[ts.markerColorIndex],
        )
        editor.apply(Command.AddMarker(marker))
    }

    fun matchFrame(clip: Clip) {
        val mediaId = clip.mediaId
        val at = playheadUs
        when {
            mediaId == null -> editor.post(UserMessage.Toast(context.getString(R.string.editing_match_no_source)))
            !clip.covers(at) -> editor.post(UserMessage.Toast(context.getString(R.string.editing_match_outside_clip)))
            else -> editor.matchSource(mediaId, clip.sourceTimeAt(at))
        }
    }

    fun linkSelection() {
        val clips = unlockedClips(project, ts.selectedIds)
        if (clips.size > 1) dispatch(setLinkCommands(clips, UUID.randomUUID().toString()))
    }

    fun unlinkSelection() {
        val linkIds = unlockedClips(project, ts.selectedIds).mapNotNullTo(HashSet()) { it.linkId }
        dispatch(setLinkCommands(unlockedLinkedClips(project, linkIds), null))
    }

    fun recolorMarker(marker: Marker) {
        val next = MARKER_PALETTE[(MARKER_PALETTE.indexOf(marker.colorArgb) + 1) % MARKER_PALETTE.size]
        editor.apply(Command.UpdateMarker(marker.copy(colorArgb = next)))
    }

    fun removeMarker(markerId: String) = editor.apply(Command.RemoveMarker(markerId))

    fun setRangeIn() {
        ts.rangeMarks = ts.rangeMarks.withIn(playheadUs)
    }

    fun setRangeOut() {
        ts.rangeMarks = ts.rangeMarks.withOut(playheadUs)
    }

    fun clearRange() {
        ts.rangeMarks = RangeMarks()
    }

    fun selectInRange() {
        val span = completeRange() ?: return
        val clips = clipsInRange(project, span)
        ts.selectedIds = expandLinked(project, clips.mapTo(HashSet()) { it.id }, ts.linkedSelection)
        editor.selectClip(clips.firstOrNull()?.id)
    }

    fun rippleDeleteRange() {
        val span = completeRange() ?: return
        when (val plan = rangeDeletePlan(project, span)) {
            is RangeDeletePlan.Ready -> applyRangeDelete(plan.commands)
            is RangeDeletePlan.Refused -> editor.post(
                UserMessage.Blocker(context.getString(R.string.timeline_range_refused_title), context.getString(plan.reason.messageRes())),
            )
        }
    }

    fun copyAttributes() {
        val clip = editor.state.value.selectedClip
        if (clip == null) {
            editor.post(UserMessage.Toast(context.getString(R.string.timeline_attributes_no_clip)))
            return
        }
        ts.attributeClipboard = clip
        editor.post(UserMessage.Toast(context.getString(R.string.timeline_attributes_copied, clip.name)))
    }

    fun openPasteAttributes() {
        when {
            ts.attributeClipboard == null -> editor.post(UserMessage.Toast(context.getString(R.string.timeline_attributes_no_source)))
            selectedUnlockedClips().isEmpty() -> editor.post(UserMessage.Toast(context.getString(R.string.timeline_attributes_no_target)))
            else -> ts.attributeChooserOpen = true
        }
    }

    internal fun pasteAttributes(groups: Set<AttributeGroup>) {
        val source = ts.attributeClipboard ?: return
        ts.attributeChooserOpen = false
        val targets = selectedUnlockedClips().mapTo(HashSet()) { it.id }
        dispatch(attributePasteCommands(project, targets, source, groups))
    }

    fun insertTitle() {
        val name = context.getString(R.string.timeline_title_default)
        insertOverlay(ClipKind.title, name, TextStyle(content = name))
    }

    fun insertAdjustment() = insertOverlay(ClipKind.adjustment, context.getString(R.string.timeline_adjustment_default), null)

    internal fun insertGenerator(choice: GeneratorChoice) {
        editor.insertOverlay(
            Clip(
                kind = ClipKind.generator,
                name = context.getString(choice.label),
                startUs = playheadUs,
                durationUs = GENERATOR_DURATION_US,
                generator = choice.generator,
            ),
        )
    }

    fun addTrack(kind: TrackKind) {
        val number = project.tracks.count { it.kind == kind } + 1
        val label = if (kind == TrackKind.video) R.string.timeline_track_video else R.string.timeline_track_audio
        editor.apply(Command.AddTrack(kind, context.getString(label, number)))
    }

    fun removeTrack(track: Track) = editor.apply(Command.RemoveTrack(track.id))

    fun updateTrack(track: Track) = editor.apply(Command.UpdateTrack(track))

    fun relink(mediaId: String, uri: Uri) = editor.relink(mediaId, uri)

    suspend fun generateBeats(clip: Clip) {
        val sequenceId = project.sequenceId
        val media = project.mediaById(clip.mediaId) ?: return
        ts.busy = true
        try {
            val beats = detectBeatTimesUs(context, media, clip.sourceInUs, clip.durationUs.scaledBy(clip.speed))
            if (beats.isEmpty()) editor.post(UserMessage.Toast(context.getString(R.string.timeline_no_beats))) else addBeatMarkers(sequenceId, clip, beats)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            context.logFailure("Beat detection failed", error)
            editor.post(UserMessage.Blocker(context.getString(R.string.timeline_beats_failed_title), error.message ?: ""))
        } finally {
            ts.busy = false
        }
    }

    private fun addBeatMarkers(sequenceId: String, clip: Clip, beatsUs: LongArray) {
        val speed = clip.speed.toDouble().coerceAtLeast(MIN_BEAT_SPEED)
        val markers = beatsUs.withIndex().mapNotNull { (index, beat) ->
            val timeUs = clip.startUs + (beat / speed).toLong()
            val name = context.getString(R.string.timeline_beat_name, index + 1)
            if (timeUs in clip.startUs until clip.endUs) Marker(timeUs = timeUs, name = name, colorArgb = BEAT_MARKER_COLOR) else null
        }
        if (markers.isNotEmpty()) editor.applyTo(sequenceId, Command.AddMarkers(markers))
    }

    private fun insertOverlay(kind: ClipKind, name: String, text: TextStyle?) {
        editor.insertOverlay(Clip(kind = kind, name = name, startUs = playheadUs, durationUs = OVERLAY_DURATION_US, text = text))
    }

    private fun targetClips(atUs: Long): List<Clip> = selectedUnlockedClips().ifEmpty {
        linkedPartners(project.tracks.filter { !it.locked }.mapNotNull { track -> track.clips.firstOrNull { it.covers(atUs) } })
    }

    private fun selectedUnlockedClips(): List<Clip> =
        linkedPartners(unlockedClips(project, ts.selectedIds))

    private fun linkedPartners(clips: List<Clip>): List<Clip> =
        unlockedClips(project, expandLinked(project, clips.mapTo(HashSet()) { it.id }, ts.linkedSelection))

    private fun dispatch(commands: List<Command>) {
        editor.applyAll(commands)
    }

    private fun completeRange(): TimeRange? = ts.rangeMarks.span() ?: run {
        editor.post(UserMessage.Toast(context.getString(R.string.timeline_range_incomplete)))
        null
    }

    private fun applyRangeDelete(commands: List<Command>) {
        dispatch(commands)
        ts.selectedIds = emptySet()
        ts.rangeMarks = RangeMarks()
        editor.selectClip(null)
    }

    private fun Long.scaledBy(factor: Float): Long = (this * factor).toLong()
}

@StringRes
private fun RangeRefusal.messageRes(): Int = when (this) {
    RangeRefusal.LockedLink -> R.string.timeline_range_refused_locked
    RangeRefusal.MisalignedLink -> R.string.timeline_range_refused_misaligned
    RangeRefusal.KeyframedStart -> R.string.timeline_range_refused_keyframed
}
