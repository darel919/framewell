package app.framewell.ui.inspector

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.engine.Command
import app.framewell.model.Clip
import app.framewell.model.SourceProfile
import app.framewell.ui.controls.ChoiceChips

private val PROFILES = listOf(
    SourceProfile.auto,
    SourceProfile.rec709,
    SourceProfile.appleLog2,
    SourceProfile.hlg,
    SourceProfile.pq,
    SourceProfile.unknown,
)

@Composable
fun SourceProfileSection(clip: Clip, editor: EditorViewModel) {
    InspectorSection(R.string.source_profile_title) {
        ChoiceChips(
            options = PROFILES,
            selected = clip.sourceProfile,
            labelOf = { profile -> stringResource(profileLabel(profile)) },
            onSelect = { profile -> editor.apply(Command.SetSourceProfile(clip.id, profile)) },
        )
        Text(stringResource(R.string.source_profile_note), style = MaterialTheme.typography.bodySmall)
    }
}

private fun profileLabel(profile: SourceProfile): Int = when (profile) {
    SourceProfile.auto -> R.string.source_profile_auto
    SourceProfile.rec709 -> R.string.source_profile_rec709
    SourceProfile.appleLog2 -> R.string.source_profile_apple_log2
    SourceProfile.hlg -> R.string.source_profile_hlg
    SourceProfile.pq -> R.string.source_profile_pq
    SourceProfile.unknown -> R.string.source_profile_unknown
}
