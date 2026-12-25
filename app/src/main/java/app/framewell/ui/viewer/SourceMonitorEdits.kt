package app.framewell.ui.viewer

import app.framewell.editor.EditorViewModel
import app.framewell.editor.PlaceMode
import app.framewell.editor.STILL_DURATION_US
import app.framewell.editor.SourceEdit
import app.framewell.editor.UserMessage
import app.framewell.editor.insertIntoTimeline
import app.framewell.model.Media

internal class SourceMonitorEdits(
    private val editor: EditorViewModel,
    private val playback: SourcePlayback,
    private val timeline: PreviewViewModel,
    private val media: Media,
    private val marks: SourceMarks,
    private val frameUs: Long,
    private val durationUs: Long,
    private val marksStore: SourceMarksViewModel,
    private val invalidRange: String,
) {
    fun togglePlay() = playback.togglePlayback()

    fun stepFrame(direction: Int) = playback.stepFrame(direction, frameUs)

    fun setMarks(next: SourceMarks) = marksStore.set(media.id, next)

    fun markIn() = setMarks(marks.withIn(playheadUs()))

    fun markOut() = setMarks(marks.withOut(playheadUs()))

    fun clear() = setMarks(SourceMarks())

    fun playRange() {
        if (hasValidRange()) playback.playRange(marks.inOr(), marks.outOr(durationUs)) else rejectRange()
    }

    fun insert() {
        when {
            durationUs <= 0L -> editor.insertIntoTimeline(media.id)
            hasValidRange() -> editor.insertIntoTimeline(
                media.id,
                sourceInUs = marks.inOr(),
                durationUs = marks.lengthUs(durationUs),
            )
            else -> rejectRange()
        }
    }

    fun insertAtPlayhead() = placeAtPlayhead(PlaceMode.Insert)

    fun overwriteAtPlayhead() = placeAtPlayhead(PlaceMode.Overwrite)

    private fun placeAtPlayhead(mode: PlaceMode) {
        val atUs = timeline.positionUs.value
        when {
            durationUs <= 0L -> editor.placeSource(SourceEdit(media, 0L, STILL_DURATION_US, atUs, mode))
            hasValidRange() -> editor.placeSource(SourceEdit(media, marks.inOr(), marks.lengthUs(durationUs), atUs, mode))
            else -> rejectRange()
        }
    }

    private fun hasValidRange(): Boolean = marks.lengthUs(durationUs) > 0L

    private fun rejectRange() = editor.post(UserMessage.Toast(invalidRange))

    private fun playheadUs(): Long = snapToFrame(playback.positionUs, frameUs).coerceIn(0L, durationUs)
}
