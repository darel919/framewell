package app.framewell.render.audio.ducking

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.Serializable

@Serializable
internal data class DuckingWindow(val rateHz: Int, val windowMs: Int, val windowUs: Long, val frames: Int) {
    companion object {
        val current: DuckingWindow by lazy {
            CoreJson.format.decodeFromJsonElement(DuckingWindow.serializer(), askCore("render", "duckingWindow") {})
        }
    }
}
