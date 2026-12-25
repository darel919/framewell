package app.framewell.export

import app.framewell.model.Rate

internal const val AAC_ACCESS_UNIT_SAMPLES = 1024L
internal const val AAC_PRIMING_SAMPLES = 2112L

internal object AudioIntegrity {
    fun firstIssue(expectation: OutputExpectation, timeline: OutputTimeline, video: LongArray): IntegrityIssue? {
        if (!expectation.hasAudio) return null
        val audio = timeline.audioUs
        if (audio.isEmpty() || timeline.audioSampleRate <= 0) return IntegrityIssue.AudioMissing
        if (timeline.audioChannels != expectation.audioChannels) {
            return IntegrityIssue.AudioChannels(timeline.audioChannels, expectation.audioChannels)
        }
        val allowances = Allowances(expectation.rate, timeline.audioSampleRate)
        return sequenceIssue(audio, allowances.accessUnitUs) ?: alignmentIssue(audio, video, allowances)
    }

    private fun sequenceIssue(audio: LongArray, accessUnitUs: Long): IntegrityIssue? {
        for (index in 1 until audio.size) {
            val stepUs = audio[index] - audio[index - 1]
            if (stepUs <= 0L) return IntegrityIssue.AudioOrder(audio[index])
            val excessUs = stepUs - accessUnitUs
            if (excessUs > accessUnitUs / 2) {
                return IntegrityIssue.AudioGap(atUs = audio[index - 1] + accessUnitUs, gapUs = excessUs)
            }
        }
        return null
    }

    private fun alignmentIssue(audio: LongArray, video: LongArray, allowances: Allowances): IntegrityIssue? {
        if (video.isEmpty()) return null
        val videoStartUs = video.first()
        val videoEndUs = video.last() + allowances.frameUs
        val audioEndUs = audio.last() + allowances.accessUnitUs
        return startIssue(audio.first() - videoStartUs, allowances)
            ?: endIssue(audioEndUs - videoEndUs, allowances)
    }

    private fun startIssue(offsetUs: Long, allowances: Allowances): IntegrityIssue? {
        if (offsetUs > allowances.frameUs) return IntegrityIssue.AudioStart(offsetUs, allowances.frameUs)
        val earlyLimitUs = allowances.frameUs + allowances.primingUs
        return if (offsetUs < -earlyLimitUs) IntegrityIssue.AudioStart(offsetUs, earlyLimitUs) else null
    }

    private fun endIssue(offsetUs: Long, allowances: Allowances): IntegrityIssue? {
        if (offsetUs < -allowances.frameUs) return IntegrityIssue.AudioEnd(offsetUs, allowances.frameUs)
        val lateLimitUs = allowances.frameUs + allowances.primingUs + allowances.accessUnitUs
        return if (offsetUs > lateLimitUs) IntegrityIssue.AudioEnd(offsetUs, lateLimitUs) else null
    }

    private class Allowances(rate: Rate, sampleRate: Int) {
        val frameUs = rate.timeUs(1L)
        val accessUnitUs = AAC_ACCESS_UNIT_SAMPLES * MICROS_PER_SECOND / sampleRate
        val primingUs = AAC_PRIMING_SAMPLES * MICROS_PER_SECOND / sampleRate
    }
}
