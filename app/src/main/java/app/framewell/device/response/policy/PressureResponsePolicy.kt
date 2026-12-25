package app.framewell.device.response.policy

import app.framewell.device.PressureLevel

internal class PressureResponsePolicy(private val releaseAfterCalmSamples: Int = RELEASE_AFTER_CALM_SAMPLES) {
    private val active = mutableSetOf<PressureResponse>()
    private val calmRuns = mutableMapOf<PressureResponse, Int>()

    fun onSample(level: PressureLevel): Set<PressureResponse> {
        PressureResponse.entries.forEach { response ->
            if (level >= response.engagesAt) engage(response) else calm(response)
        }
        return active.toSet()
    }

    private fun engage(response: PressureResponse) {
        active += response
        calmRuns -= response
    }

    private fun calm(response: PressureResponse) {
        if (response !in active) return
        val run = (calmRuns[response] ?: 0) + 1
        if (run < releaseAfterCalmSamples) {
            calmRuns[response] = run
        } else {
            active -= response
            calmRuns -= response
        }
    }

    private companion object {
        const val RELEASE_AFTER_CALM_SAMPLES = 3
    }
}
