package app.framewell.ml

import org.junit.Assert.assertEquals
import org.junit.Test

class OperatorCoverageTest {
    @Test
    fun formatsOperatorCountsAndNamesForEachRoute() {
        val coverage = OperatorCoverage(
            modelId = "mobilenet-v3",
            npuOps = listOf("CONV_2D", "ADD"),
            gpuOps = listOf("SOFTMAX"),
            cpuOps = listOf("RESHAPE"),
        )

        assertEquals(
            "Model: mobilenet-v3\nNPU (2): CONV_2D, ADD\nGPU (1): SOFTMAX\nCPU (1): RESHAPE",
            coverage.format(),
        )
    }

    @Test
    fun showsNoneForRoutesWithoutOperators() {
        val coverage = OperatorCoverage(
            modelId = "mobilenet-v3",
            npuOps = listOf("CONV_2D"),
            gpuOps = emptyList(),
            cpuOps = emptyList(),
        )

        assertEquals(
            "Model: mobilenet-v3\nNPU (1): CONV_2D\nGPU (0): none\nCPU (0): none",
            coverage.format(),
        )
    }
}
