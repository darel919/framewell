package app.framewell.render.audio.ducking

internal object DuckingWindow {
    const val RATE_HZ = 16_000
    const val MS = 10
    const val FRAMES = RATE_HZ * MS / 1_000
    const val US = MS * 1_000L
    const val SILENCE_DB = -120f
}
