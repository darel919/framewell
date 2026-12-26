package app.framewell.export

import android.content.Context
import app.framewell.R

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
            is IntegrityIssue.Raster -> context.getString(
                R.string.check_raster,
                issue.found.width,
                issue.found.height,
                issue.expected.width,
                issue.expected.height,
            )
            is IntegrityIssue.Colour -> context.getString(
                if (issue.issue.expectedHdr) R.string.check_colour_hdr else R.string.check_colour_sdr,
            )
            IntegrityIssue.Codec -> context.getString(R.string.check_codec)
            is IntegrityIssue.Encoding -> context.getString(R.string.check_depth, issue.expected)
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
        return "$finding ${context.getString(R.string.check_retry)}"
    }

    private fun seconds(us: Long): Double = us / US_PER_SECOND

    private fun millis(us: Long): Double = us / US_PER_MILLI
}
