package app.framewell.ui.mix

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.model.AudioEffect
import app.framewell.ui.viewer.ParamSlider
import app.framewell.ui.viewer.TipIconButton
import app.framewell.ui.viewer.formatDecimal

@Composable
fun AudioEffectEditor(effects: List<AudioEffect>, onEdit: ((List<AudioEffect>) -> List<AudioEffect>) -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        effects.forEachIndexed { index, effect ->
            EffectCard(
                effect = effect,
                onUpdate = { updated -> onEdit { list -> list.mapIndexed { i, e -> if (i == index) updated else e } } },
                onRemove = { onEdit { list -> list.filterIndexed { i, _ -> i != index } } },
            )
        }
        AddEffectMenu(onAdd = { effect -> onEdit { it + effect } })
    }
}

@Composable
private fun EffectCard(effect: AudioEffect, onUpdate: (AudioEffect) -> Unit, onRemove: () -> Unit) {
    Column {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                text = stringResource(effect.labelRes()),
                style = MaterialTheme.typography.labelLarge,
                modifier = Modifier.weight(1f),
            )
            TipIconButton(
                icon = Icons.Filled.Delete,
                label = stringResource(R.string.mix_effect_remove),
                onClick = onRemove,
            )
        }
        effect.params().forEach { param ->
            ParamSlider(
                label = stringResource(param.label),
                value = param.value,
                range = param.range,
                format = ::formatDecimal,
                onCommit = { value -> onUpdate(param.write(value)) },
            )
        }
    }
}

@Composable
private fun AddEffectMenu(onAdd: (AudioEffect) -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    Box(Modifier.fillMaxWidth()) {
        TextButton(onClick = { expanded = true }) {
            Text(stringResource(R.string.mix_effect_add))
        }
        DropdownMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            DEFAULT_EFFECTS.forEach { effect ->
                DropdownMenuItem(
                    text = { Text(stringResource(effect.labelRes())) },
                    onClick = {
                        expanded = false
                        onAdd(effect)
                    },
                )
            }
        }
    }
}
