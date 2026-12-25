package app.framewell.render.visual

import app.framewell.model.Keyframe
import org.junit.Assert.assertEquals
import org.junit.Test

private const val TOLERANCE = 1e-5f

class SampleParameterTest {
    private val keys = listOf(Keyframe(timeUs = 0L, value = 0.25f), Keyframe(timeUs = 1_000_000L, value = 0.75f))

    @Test
    fun keyframeableParameterIsEvaluatedAgainstItsKeyframesAndBaseValue() {
        var evaluated: Triple<List<Keyframe>, Long, Float>? = null
        val sampled = KeyframeSampler.sampleParameter("x", keys, 500_000L, default = 0.1f) { evaluatedKeys, time, base ->
            evaluated = Triple(evaluatedKeys, time, base)
            0.5f
        }
        assertEquals(0.5f, sampled, TOLERANCE)
        assertEquals(Triple(keys, 500_000L, 0.1f), evaluated)
    }

    @Test
    fun unflaggedAndUnknownParametersReturnTheDefaultWithoutSampling() {
        val refuseToSample = { _: List<Keyframe>, _: Long, _: Float -> error("keyframes must not be sampled") }
        assertEquals(0.4f, KeyframeSampler.sampleParameter("similarity", keys, 500_000L, 0.4f, refuseToSample), TOLERANCE)
        assertEquals(0.4f, KeyframeSampler.sampleParameter("missingId", keys, 500_000L, 0.4f, refuseToSample), TOLERANCE)
    }
}
