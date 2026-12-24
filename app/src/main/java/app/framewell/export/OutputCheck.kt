package app.framewell.export

import android.content.Context
import app.framewell.R
import kotlin.math.abs

private const val US_PER_SECOND = 1_000_000.0
private const val US_PER_MILLI = 1_000.0

internal class OutputRejected(message: String) : Exception(message)

internal object OutputCheck {
    fun requireValid(context: Context, timeline: OutputTimeline, expectation: OutputExpectation) {
        val issue = OutputIntegrity.firstIssue(expectation, timeline) ?: return
        throw OutputRejected(describe(context, issue))
    }

    private fun describe(context: Context, issue: IntegrityIssue): String {
        val finding = when (issue) {
            is IntegrityIssue.FrameCount ->
                context.getString(R.string.check_frame_count, issue.found, issue.expected)
            is IntegrityIssue.RepeatedFrame ->
                context.getString(R.string.check_repeated_frame, seconds(issue.atUs))
            is IntegrityIssue.OffGridFrame ->
                context.getString(R.string.check_off_grid, seconds(issue.atUs), millis(issue.offsetUs), millis(issue.frameUs))
            is IntegrityIssue.Duration ->
                context.getString(R.string.check_duration, seconds(issue.actualUs), seconds(issue.plannedUs))
            IntegrityIssue.AudioMissing -> context.getString(R.string.check_audio_missing)
            is IntegrityIssue.AvMismatch -> context.getString(
                R.string.check_av_mismatch,
                millis(abs(issue.videoUs - issue.audioUs)),
                millis(issue.toleranceUs),
            )
        }
        return "$finding ${context.getString(R.string.check_retry)}"
    }

    private fun seconds(us: Long): Double = us / US_PER_SECOND

    private fun millis(us: Long): Double = us / US_PER_MILLI
}
