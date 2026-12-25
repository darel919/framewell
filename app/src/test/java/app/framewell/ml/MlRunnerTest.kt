package app.framewell.ml

import app.framewell.device.Reading
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MlRunnerTest {
    private class FakeModel(val route: InferenceRoute) : AutoCloseable {
        override fun close() = Unit
    }

    private class FakeEngine(private val failing: Set<InferenceRoute>) : MlEngine<FakeModel> {
        override fun availability(route: InferenceRoute): Reading<Unit> =
            if (route == InferenceRoute.Npu) Reading.Unavailable("no NPU") else Reading.Available(Unit)

        override fun compile(route: InferenceRoute, modelPath: String): FakeModel {
            check(route !in failing) { "cannot compile" }
            return FakeModel(route)
        }
    }

    @Test
    fun everyResultCarriesTheRouteThatActuallyRan() {
        val opening = MlRunner(FakeEngine(failing = setOf(InferenceRoute.Gpu))).open("model.tflite")

        val session = (opening as MlOpening.Ready).session
        val result = session.run { model -> model.route }

        assertEquals(InferenceRoute.Cpu, result.routeUsed)
        assertEquals(InferenceRoute.Cpu, result.value)
        assertEquals(listOf(InferenceRoute.Npu, InferenceRoute.Gpu), session.skipped.map { it.route })
    }

    @Test
    fun noUsableRouteReportsEveryReason() {
        val opening = MlRunner(FakeEngine(failing = InferenceRoute.entries.toSet())).open("model.tflite")

        assertTrue(opening is MlOpening.Unavailable)
        assertEquals(3, (opening as MlOpening.Unavailable).skipped.size)
    }
}
