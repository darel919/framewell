package app.framewell.render.scopes

internal enum class ScopeSignal { SDR, HLG, PQ }
internal enum class ScopeSampling { GlesReadback, CpuReplay, SourceDecode, SoftwareFallback, VulkanReadback }

internal class Scopes(
    val signal: ScopeSignal,
    val depth: Int,
    val width: Int,
    val height: Int,
    val samples: Int,
    val invalid: Int,
    val sampling: ScopeSampling,
    val excursions: IntArray,
    val histogram: IntArray,
    val waveform: IntArray,
    val luminance: IntArray,
    val parade: IntArray,
    val vectorscope: IntArray,
)

internal object ScopeLayout {
    const val BINS = 1024
    const val DISPLAY = 256
    const val PLANE = DISPLAY * DISPLAY

    private const val SCHEMA = 3
    private const val HEADER = 16
    private const val PLANES = 6
    private const val EXCURSIONS_START = 7
    private const val LENGTH = HEADER + BINS + PLANES * PLANE

    fun decode(values: IntArray): Scopes? {
        if (values.size != LENGTH || values[0] != SCHEMA) return null
        val signal = signalOf(values[1]) ?: return null
        val sampling = samplingOf(values[15]) ?: return null
        val waveformStart = HEADER + BINS
        val luminanceStart = waveformStart + PLANE
        val paradeStart = luminanceStart + PLANE
        val vectorscopeStart = paradeStart + 3 * PLANE
        return Scopes(
            signal = signal,
            depth = values[2],
            width = values[3],
            height = values[4],
            samples = values[5],
            invalid = values[6],
            sampling = sampling,
            excursions = values.copyOfRange(EXCURSIONS_START, HEADER - 1),
            histogram = values.copyOfRange(HEADER, waveformStart),
            waveform = values.copyOfRange(waveformStart, luminanceStart),
            luminance = values.copyOfRange(luminanceStart, paradeStart),
            parade = values.copyOfRange(paradeStart, vectorscopeStart),
            vectorscope = values.copyOfRange(vectorscopeStart, LENGTH),
        )
    }

    private fun signalOf(code: Int): ScopeSignal? = when (code) {
        0 -> ScopeSignal.SDR
        1 -> ScopeSignal.HLG
        2 -> ScopeSignal.PQ
        else -> null
    }

    private fun samplingOf(code: Int): ScopeSampling? = when (code) {
        0 -> ScopeSampling.GlesReadback
        1 -> ScopeSampling.CpuReplay
        2 -> ScopeSampling.SourceDecode
        3 -> ScopeSampling.SoftwareFallback
        4 -> ScopeSampling.VulkanReadback
        else -> null
    }
}
