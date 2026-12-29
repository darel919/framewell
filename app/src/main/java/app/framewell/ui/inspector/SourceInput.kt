package app.framewell.ui.inspector

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.ColourIntent
import app.framewell.model.ColourSignal
import app.framewell.model.InputOverride
import app.framewell.model.Media
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.nullable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.put

@Serializable
data class InputReport(
    val master: ColourIntent? = null,
    val encoding: String? = null,
    val clipChoice: ColourIntent? = null,
    val assetChoice: ColourIntent? = null,
    val assumedChoice: ColourIntent? = null,
    val dynamicMetadataUnsupported: Boolean = false,
    val metadataLimitations: List<String> = emptyList(),
    val effective: EffectiveReport? = null,
)

@Serializable
data class EffectiveReport(
    val confidence: String = "unresolved",
    val signal: ColourSignal? = null,
    val facts: FactsReport = FactsReport(),
    val decoder: DecoderReport? = null,
)

@Serializable
data class DecoderReport(
    val output: DecoderOutputReport = DecoderOutputReport(),
    val pixelFormat: Int = 0,
    val transformations: List<String>? = null,
)

@Serializable
data class DecoderOutputReport(
    val signal: ColourSignal? = null,
    val bitDepth: Int? = null,
    val subsampling: String? = null,
    val chromaSiting: String? = null,
)

@Serializable
data class FactsReport(
    val primaries: FactReport = FactReport(),
    val transfer: FactReport = FactReport(),
    val matrix: FactReport = FactReport(),
    val fullRange: FactReport = FactReport(),
)

@Serializable
data class FactReport(
    val status: String = "missing",
    val value: JsonElement? = null,
    val observations: List<List<JsonElement>> = emptyList(),
)

enum class InputChoice(val intent: ColourIntent?, @StringRes val labelRes: Int) {
    Detected(null, R.string.source_input_choice_detected),
    Rec709(ColourIntent.rec709, R.string.source_profile_rec709),
    Pq(ColourIntent.pq, R.string.source_profile_pq),
    Hlg(ColourIntent.hlg, R.string.source_profile_hlg),
}

internal fun loadInputReport(media: Media, clip: Clip): InputReport? = runCatching {
    val data = askCore("interpretation", "inspectInput") {
        put("media", CoreJson.format.encodeToJsonElement(Media.serializer(), media))
        put("clip", CoreJson.format.encodeToJsonElement(Clip.serializer(), clip))
    }
    CoreJson.format.decodeFromJsonElement(InputReport.serializer(), data)
}.getOrNull()

internal fun loadInputPreset(intent: ColourIntent, fullRange: Boolean, rgb: Boolean): InputOverride? = runCatching {
    val data = askCore("interpretation", "inputPreset") {
        put("intent", intent.name)
        put("fullRange", fullRange)
        put("rgb", rgb)
    }
    CoreJson.format.decodeFromJsonElement(InputOverride.serializer().nullable, data)
}.getOrNull()

internal fun choiceOf(input: InputOverride?, recognized: ColourIntent?): InputChoice? = when {
    input == null -> InputChoice.Detected
    recognized == null -> null
    else -> InputChoice.entries.firstOrNull { it.intent == recognized }
}
