package app.framewell.ui.inspector

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.ChromaKey
import app.framewell.model.Clip
import app.framewell.model.EffectDeclarations
import app.framewell.ui.controls.ChoiceChips
import app.framewell.ui.controls.SwitchRow
import app.framewell.ui.controls.ValueSlider

@Composable
fun ChromaKeySection(clip: Clip, edit: ClipEdit) {
    val key = clip.chromaKey
    InspectorSection(R.string.inspector_chroma_key) {
        SwitchRow(stringResource(R.string.chroma_key_enable), key != null) { enabled ->
            edit { it.copy(chromaKey = if (enabled) ChromaKey() else null) }
        }
        if (key != null) ChromaKeyControls(key, edit)
    }
}

@Composable
private fun ChromaKeyControls(key: ChromaKey, edit: ClipEdit) {
    ChoiceChips(
        options = KeyColor.entries,
        selected = KeyColor.of(key),
        labelOf = { stringResource(it.labelRes) },
        onSelect = { color -> edit { c -> c.copy(chromaKey = c.chromaKey?.copy(color = color.rgb)) } },
    )
    ValueSlider(stringResource(R.string.chroma_similarity), key.similarity, EffectDeclarations.ChromaKey.similarity.range) { v ->
        edit { c -> c.copy(chromaKey = c.chromaKey?.copy(similarity = v)) }
    }
    ValueSlider(stringResource(R.string.chroma_smoothness), key.smoothness, EffectDeclarations.ChromaKey.smoothness.range) { v ->
        edit { c -> c.copy(chromaKey = c.chromaKey?.copy(smoothness = v)) }
    }
    ValueSlider(stringResource(R.string.chroma_spill), key.spill, EffectDeclarations.ChromaKey.spill.range) { v ->
        edit { c -> c.copy(chromaKey = c.chromaKey?.copy(spill = v)) }
    }
}

private enum class KeyColor(val rgb: List<Float>, @StringRes val labelRes: Int) {
    Green(listOf(0f, 1f, 0f), R.string.chroma_green),
    Blue(listOf(0f, 0f, 1f), R.string.chroma_blue);

    companion object {
        fun of(key: ChromaKey): KeyColor? = entries.firstOrNull { it.rgb == key.color }
    }
}
