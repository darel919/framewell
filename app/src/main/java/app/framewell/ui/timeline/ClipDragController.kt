package app.framewell.ui.timeline

import app.framewell.editor.EditorViewModel
import app.framewell.engine.Edge
import app.framewell.model.Clip
import app.framewell.ui.viewer.PreviewViewModel

class ClipDragController(
    private val editor: EditorViewModel,
    private val preview: PreviewViewModel,
    private val ts: TimelineState,
    private val snapThresholdPx: Float,
    private val snapFeedback: SnapFeedback,
) {
    private var session: Session? = null

    fun beginMove(clip: Clip, rowIndex: Int, geometry: TrackGeometry, tool: EditTool) {
        begin(clip, rowIndex, geometry, DragGrab.Body, tool)
    }

    fun beginTrim(clip: Clip, edge: Edge, rowIndex: Int, geometry: TrackGeometry) {
        val grab = if (edge == Edge.start) DragGrab.TrimStart else DragGrab.TrimEnd
        begin(clip, rowIndex, geometry, grab, ts.tool)
    }

    fun drag(dxPx: Float, dyPx: Float) {
        val current = session ?: return
        current.dxPx += dxPx
        current.dyPx += dyPx
        val update = updateDrag(ts.spanPxToUs(current.dxPx), hoveredTrackId(current))
        ts.drag = update
        if (update?.snapLocked == true) snapFeedback.onSnapLock()
    }

    fun finish() {
        if (session == null) return
        session = null
        ts.drag = null
        editor.applyAll(finishDrag(editor.state.value.view))
    }

    fun cancel() {
        session = null
        ts.drag = null
        cancelDrag()
    }

    private fun begin(clip: Clip, rowIndex: Int, geometry: TrackGeometry, grab: DragGrab, tool: EditTool) {
        session = Session(rowIndex, geometry)
        ts.drag = beginDrag(
            project = editor.state.value.view,
            clipId = clip.id,
            grab = grab,
            tool = tool,
            selectedIds = ts.selectedIds,
            linked = ts.linkedSelection,
            playheadUs = preview.positionUs.value,
            snapping = ts.snapping,
            thresholdUs = ts.spanPxToUs(snapThresholdPx),
        )
    }

    private fun hoveredTrackId(current: Session): String? {
        val geometry = current.geometry
        val center = geometry.rowTop(current.rowIndex) + geometry.rowHeight(current.rowIndex) / 2f + current.dyPx
        return geometry.tracks.getOrNull(geometry.indexAt(center))?.id
    }

    private class Session(val rowIndex: Int, val geometry: TrackGeometry) {
        var dxPx = 0f
        var dyPx = 0f
    }
}
