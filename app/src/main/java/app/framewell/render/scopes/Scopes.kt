package app.framewell.render.scopes

enum class ScopeSignal { SDR, HLG, PQ }

class Scopes(
    val signal: ScopeSignal,
    val histogram: IntArray,
    val waveform: Array<IntArray>,
    val vectorscope: Array<IntArray>,
    val parade: Array<Array<IntArray>>,
)
