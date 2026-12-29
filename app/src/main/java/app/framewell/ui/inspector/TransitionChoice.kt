package app.framewell.ui.inspector

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Transition
import app.framewell.model.TransitionKind
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.put

internal enum class TransitionChoice(@StringRes val labelRes: Int, val kind: TransitionKind?) {
    None(R.string.transition_none, null),
    FadeFromBlack(R.string.transition_fade_from_black, TransitionKind.fadeFromBlack),
    CrossDissolve(R.string.transition_cross_dissolve, TransitionKind.crossDissolve),
    Wipe(R.string.transition_wipe, TransitionKind.wipe);

    fun build(current: Transition?, clipDurationUs: Long): Transition? {
        val reply = askCore("render", "transitionChoice") {
            put("kind", kind?.let { JsonPrimitive(it.name) } ?: JsonNull)
            put("currentDurationUs", current?.durationUs ?: 0L)
            put("clipDurationUs", clipDurationUs)
        }
        return if (reply is JsonNull) null else CoreJson.format.decodeFromJsonElement(Transition.serializer(), reply)
    }

    companion object {
        fun of(transition: Transition?): TransitionChoice =
            entries.firstOrNull { it.kind == transition?.kind } ?: None
    }
}
