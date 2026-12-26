package app.framewell.ui.sequences

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.ColourIntent
import app.framewell.model.Project
import app.framewell.model.Sequence
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.put

@Serializable
private data class MasterPresetImpact(val presetId: String, val fromTarget: String?, val toTarget: String?)

@Composable
internal fun MasterPresetImpactList(project: Project, sequence: Sequence, chosen: ColourIntent) {
    val impacts = remember(project.id, sequence.id, sequence.revision, sequence.colourPolicy, chosen) {
        loadImpacts(project, sequence.id, chosen)
    }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(stringResource(R.string.mixed_range_affected_presets_title), style = MaterialTheme.typography.bodyMedium)
        when {
            impacts == null -> Text(
                stringResource(R.string.mixed_range_affected_presets_unavailable),
                style = MaterialTheme.typography.bodySmall,
            )
            impacts.isEmpty() -> Text(
                stringResource(R.string.mixed_range_no_affected_presets),
                style = MaterialTheme.typography.bodySmall,
            )
            else -> Column(
                modifier = Modifier.heightIn(max = 144.dp).verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                impacts.forEach { impact ->
                    Text(
                        stringResource(
                            R.string.mixed_range_preset_targets,
                            impact.presetId,
                            targetLabel(impact.fromTarget),
                            targetLabel(impact.toTarget),
                        ),
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        }
    }
}

private fun loadImpacts(project: Project, sequenceId: String, intent: ColourIntent): List<MasterPresetImpact>? = runCatching {
    val data = askCore("interpretation", "sequenceMasterChangeImpact") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        put("sequenceId", sequenceId)
        put("intent", intent.name)
    }
    CoreJson.format.decodeFromJsonElement(ListSerializer(MasterPresetImpact.serializer()), data)
}.getOrNull()

@Composable
private fun targetLabel(target: String?): String = when (target) {
    "rec709" -> stringResource(R.string.colour_rec709)
    "pq" -> stringResource(R.string.colour_pq)
    "hlg" -> stringResource(R.string.colour_hlg)
    else -> stringResource(R.string.mixed_range_target_unresolved)
}
