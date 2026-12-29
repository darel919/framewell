package app.framewell.color.autocorrect

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

@Serializable
internal data class ColorCorrection(val lift: List<Float>, val gamma: List<Float>, val gain: List<Float>) {
    fun scaled(strength: Float): ColorCorrection {
        val reply = askCore("color", "scaleCorrection") {
            put("correction", CoreJson.format.encodeToJsonElement(ColorCorrection.serializer(), this@ColorCorrection))
            put("strength", strength)
        }
        return CoreJson.format.decodeFromJsonElement(ColorCorrection.serializer(), reply)
    }
}
