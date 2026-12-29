package app.framewell.ui.viewer

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.source.DecoderSupportProbe
import app.framewell.model.Project
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

@Serializable
internal enum class DecoderVerdict {
    @SerialName("notNeeded") NotNeeded,
    @SerialName("hardwareTenBit") HardwareTenBit,
    @SerialName("unprobed") Unprobed,
    @SerialName("noHardwareTenBit") NoHardwareTenBit,
}

internal fun decoderVerdict(project: Project): DecoderVerdict {
    val reply = askCore("media", "decoderSupport") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        put("mimes", DecoderSupportProbe.reports())
    }
    return CoreJson.format.decodeFromJsonElement(DecoderVerdict.serializer(), reply)
}

@StringRes
internal fun decoderVerdictLabel(verdict: DecoderVerdict): Int? = when (verdict) {
    DecoderVerdict.NotNeeded -> null
    DecoderVerdict.HardwareTenBit -> R.string.viewer_status_decoder_hardware_ten_bit
    DecoderVerdict.Unprobed -> R.string.viewer_status_decoder_unavailable
    DecoderVerdict.NoHardwareTenBit -> R.string.viewer_status_decoder_no_hardware_ten_bit
}
