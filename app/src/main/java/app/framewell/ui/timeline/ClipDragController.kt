package app.framewell.ui.timeline

import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.engine.Edge
import app.framewell.engine.TrimMode
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.ui.viewer.PreviewViewModel

class ClipDragController(
    private val editor: EditorViewModel,
    private val preview: PreviewViewModel,
    private val ts: TimelineState,
    private val snapThresholdPx: Float,
) {
    private var session: Session? = null

    fun beginMove(clip: Clip, track: Track, rowIndex: Int, geometry: TrackGeometry, tool: EditTool) {
        val project = editor.state.value.view
        val group = if (tool == EditTool.Slide) slideSpan(project, clip.id).group else dragGroup(project, clip.id)
        val kind = when (tool) {
            EditTool.Slip -> Kind.Slip
            EditTool.Slide -> Kind.Slide
            else -> Kind.Move
        }
        begin(Session(kind, clip, group, track, rowIndex, geometry, snapPoints(project, group, preview.positionUs.value)))
    }

    fun beginTrim(clip: Clip, track: Track, edge: Edge, rowIndex: Int, geometry: TrackGeometry) {
        val project = editor.state.value.view
        val group = expandEditable(project, setOf(clip.id), ts.linkedSelection)
        val kind = if (edge == Edge.start) Kind.TrimStart else Kind.TrimEnd
        begin(Session(kind, clip, group, track, rowIndex, geometry, snapPoints(project, group, preview.positionUs.value)))
    }

    fun drag(dxPx: Float, dyPx: Float) {
        val current = session ?: return
        current.dxPx += dxPx
        current.dyPx += dyPx
        ts.drag = when (current.kind) {
            Kind.Move -> moveDrag(current)
            Kind.Slip -> ClipDrag.Slip(current.clip.id, current.group, ts.pxToUs(current.dxPx))
            Kind.Slide -> slideDrag(current)
            Kind.TrimStart -> trimDrag(current, Edge.start)
            Kind.TrimEnd -> trimDrag(current, Edge.end)
        }
    }

    fun finish() {
        val drag = ts.drag
        session = null
        ts.drag = null
        if (drag == null) return
        editor.applyAll(commandsFor(drag, editor.state.value.view, ts.tool.trimMode()))
    }

    fun cancel() {
        session = null
        ts.drag = null
    }

    private fun begin(next: Session) {
        session = next
        drag(0f, 0f)
    }

    private fun dragGroup(project: Project, clipId: String): Set<String> {
        val base = if (clipId in ts.selectedIds) ts.selectedIds else setOf(clipId)
        return expandEditable(project, base, ts.linkedSelection)
    }

    private fun moveDrag(current: Session): ClipDrag.Move {
        val clip = current.clip
        val raw = ts.pxToUs(current.dxPx)
        val delta = snapped(longArrayOf(clip.startUs + raw, clip.endUs + raw), raw, current)
        return ClipDrag.Move(
            clipId = clip.id,
            group = current.group,
            deltaUs = delta.coerceAtLeast(-clip.startUs),
            trackId = targetTrackId(current),
        )
    }

    private fun trimDrag(current: Session, edge: Edge): ClipDrag.Trim {
        val clip = current.clip
        val raw = ts.pxToUs(current.dxPx)
        val edgeUs = if (edge == Edge.start) clip.startUs else clip.endUs
        val delta = snapped(longArrayOf(edgeUs + raw), raw, current)
        return ClipDrag.Trim(clip.id, current.group, edge, clampTrim(clip, edge, delta))
    }

    private fun slideDrag(current: Session): ClipDrag.Slide {
        val project = editor.state.value.view
        val clip = current.clip
        val span = slideSpan(project, clip.id)
        val raw = ts.pxToUs(current.dxPx)
        val delta = snapped(longArrayOf(clip.startUs + raw, clip.endUs + raw), raw, current)
        return ClipDrag.Slide(clip.id, span.group, span.clamp(delta), span.leftIds, span.rightIds)
    }

    private fun clampTrim(clip: Clip, edge: Edge, delta: Long): Long = when (edge) {
        Edge.start -> delta.coerceAtLeast(-clip.startUs).coerceAtMost(clip.durationUs - MIN_CLIP_US)
        Edge.end -> delta.coerceAtLeast(MIN_CLIP_US - clip.durationUs)
    }

    private fun snapped(edgesUs: LongArray, raw: Long, current: Session): Long {
        if (!ts.snapping) return raw
        return snapDelta(edgesUs, current.snapPoints, raw, ts.pxToUs(snapThresholdPx))
    }

    private fun targetTrackId(current: Session): String {
        val project = editor.state.value.view
        val center = current.geometry.rowTop(current.rowIndex) + current.geometry.rowHeight(current.rowIndex) / 2f + current.dyPx
        val track = current.geometry.tracks.getOrNull(current.geometry.indexAt(center))
        return if (track != null && track.kind == current.track.kind && !track.locked) track.id else current.track.id
    }

    private fun commandsFor(drag: ClipDrag, project: Project, mode: TrimMode): List<Command> = when (drag) {
        is ClipDrag.Move -> {
            val unchanged = drag.deltaUs == 0L && project.trackOfClip(drag.clipId)?.id == drag.trackId
            if (unchanged) emptyList() else moveCommands(project, drag.group, drag.clipId, drag.deltaUs, drag.trackId)
        }
        is ClipDrag.Trim -> if (drag.deltaUs == 0L) emptyList() else trimCommands(project, drag.group, drag.edge, drag.deltaUs, mode)
        is ClipDrag.Slip -> if (drag.deltaUs == 0L) emptyList() else slipCommands(drag.group, drag.deltaUs)
        is ClipDrag.Slide -> if (drag.deltaUs == 0L) emptyList() else listOf(Command.Slide(drag.clipId, drag.deltaUs))
    }

    private enum class Kind { Move, Slip, Slide, TrimStart, TrimEnd }

    private class Session(
        val kind: Kind,
        val clip: Clip,
        val group: Set<String>,
        val track: Track,
        val rowIndex: Int,
        val geometry: TrackGeometry,
        val snapPoints: LongArray,
    ) {
        var dxPx = 0f
        var dyPx = 0f
    }
}
