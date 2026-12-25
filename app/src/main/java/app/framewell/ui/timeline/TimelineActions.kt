package app.framewell.ui.timeline

import android.content.Context
import android.net.Uri
import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.audio.analysis.TimeRange
import app.framewell.editor.EditorViewModel
import app.framewell.editor.UserMessage
import app.framewell.editor.newTimelineClip
import app.framewell.editor.nextTrackNumber
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Marker
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.covers
import app.framewell.ui.viewer.logFailure
import app.framewell.ui.viewer.sourceTimeAt
import java.util.UUID
import kotlinx.coroutines.CancellationException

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
        val reached = if (ts.selectForward) forwardOnTrack(project, clip.id) else setOf(clip.id)
        ts.selectedIds = expandLinked(project, reached, ts.linkedSelection)
        editor.selectClip(clip.id)
    }

    fun tapBackground() {
        ts.selectedIds = emptySet()
        editor.selectClip(null)
    }

    fun tapTrack(track: Track) = editor.selectTrack(track.id)

    fun split() = dispatch(splitAtPlayheadCommands(project, ts.selectedIds, ts.linkedSelection, playheadUs))

    fun deleteSelection(ripple: Boolean) {
        val commands = deleteSelectionCommands(project, ts.selectedIds, ts.linkedSelection, ripple)
        if (commands.isEmpty()) return
        dispatch(commands)
        ts.selectedIds = emptySet()
        editor.selectClip(null)
    }

    fun applyAll(commands: List<Command>) = dispatch(commands)

    fun trimToPlayhead(edge: Edge) = dispatch(trimAtPlayheadCommands(project, ts.selectedIds, ts.linkedSelection, playheadUs, edge))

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

    fun linkSelection() = dispatch(linkSelectionCommands(project, ts.selectedIds, UUID.randomUUID().toString()))

    fun unlinkSelection() = dispatch(unlinkSelectionCommands(project, ts.selectedIds))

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
        dispatch(attributePasteCommands(selectedUnlockedClips(), source, groups))
    }

    fun insertTitle() {
        val name = context.getString(R.string.timeline_title_default)
        editor.insertOverlay(newTimelineClip(ClipKind.title, name, playheadUs))
    }

    fun insertAdjustment() {
        editor.insertOverlay(newTimelineClip(ClipKind.adjustment, context.getString(R.string.timeline_adjustment_default), playheadUs))
    }

    internal fun insertGenerator(choice: GeneratorChoice) {
        editor.insertOverlay(newTimelineClip(ClipKind.generator, context.getString(choice.label), playheadUs, choice.generator))
    }

    fun addTrack(kind: TrackKind) {
        val number = nextTrackNumber(project, kind)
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

    private fun selectedUnlockedClips(): List<Clip> = selectedTargets(project, ts.selectedIds, ts.linkedSelection)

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
