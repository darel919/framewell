package app.framewell.ui.captions

import app.framewell.ui.time.secondsTextToUs

internal fun importOffsetUs(start: CaptionStart, playheadUs: Long, customSeconds: String): Long? = when (start) {
    CaptionStart.sequenceStart -> 0L
    CaptionStart.playhead -> playheadUs
    CaptionStart.custom -> secondsTextToUs(customSeconds)
}
