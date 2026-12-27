package app.framewell.export

import android.content.Context
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.media.writeAtomically
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

private const val US_PER_SECOND = 1_000_000.0
private const val US_PER_MILLI = 1_000.0

internal class OutputRejected(message: String) : Exception(message)

internal object OutputCheck {
    suspend fun requireValid(
        context: Context,
        file: File,
        expectation: OutputExpectation,
        reportFile: File,
        encoder: JsonElement? = null,
        faults: JsonArray = JsonArray(emptyList()),
    ) {
        val report = try {
            val timeline = OutputProbe.ofFile(file, !expectation.audioOnly, encoder, faults)
            OutputIntegrity.report(expectation, timeline)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            recordFailure(reportFile, expectation, failure)
            throw OutputRejected("Output inspection failed. ${failure.message.orEmpty()} ${context.getString(R.string.check_retry)}")
        }
        reportFile.writeAtomically { it.writeText(report.toString()) }
        val issue = report.getValue("issue")
        if (issue != JsonNull) {
            val finding = CoreJson.format.decodeFromJsonElement(IntegrityIssue.serializer(), issue)
            val delivery = finding as? IntegrityIssue.Delivery
            val range = delivery?.range ?: expectation.range
            val route = delivery?.route ?: expectation.route
            throw OutputRejected(
                "${describe(context, finding)} ${affected(context, range, route)} ${context.getString(R.string.check_retry)}",
            )
        }
    }

    fun recordFailure(reportFile: File, expectation: OutputExpectation, failure: Exception) {
        val report = buildJsonObject {
            put("expectation", CoreJson.format.encodeToJsonElement(OutputExpectation.serializer(), expectation))
            put("decision", "hold")
            put("failure", failure.message ?: failure.javaClass.simpleName)
        }
        reportFile.writeAtomically { it.writeText(report.toString()) }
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
            is IntegrityIssue.Raster -> context.getString(
                R.string.check_raster,
                issue.found.width,
                issue.found.height,
                issue.expected.width,
                issue.expected.height,
            )
            is IntegrityIssue.Delivery -> context.getString(
                R.string.check_delivery,
                issue.finding.field,
                issue.finding.expected,
                issue.finding.observed,
                issue.finding.source,
            )
            IntegrityIssue.AudioMissing -> context.getString(R.string.check_audio_missing)
            is IntegrityIssue.AudioChannels ->
                context.getString(R.string.check_audio_channels, issue.found, issue.expected)
            is IntegrityIssue.AudioStart ->
                context.getString(R.string.check_audio_start, millis(issue.offsetUs), millis(issue.limitUs))
            is IntegrityIssue.AudioEnd ->
                context.getString(R.string.check_audio_end, millis(issue.offsetUs), millis(issue.limitUs))
            is IntegrityIssue.AudioGap ->
                context.getString(R.string.check_audio_gap, millis(issue.gapUs), seconds(issue.atUs))
            is IntegrityIssue.AudioOrder ->
                context.getString(R.string.check_audio_order, seconds(issue.atUs))
        }
        return finding
    }

    private fun affected(context: Context, range: ExportRange, route: String): String =
        context.getString(
            R.string.check_affected,
            seconds(range.startUs),
            seconds(range.endUs),
            route,
        )

    private fun seconds(us: Long): Double = us / US_PER_SECOND

    private fun millis(us: Long): Double = us / US_PER_MILLI
}
