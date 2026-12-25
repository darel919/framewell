package app.framewell.ui.timeline

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.ui.timeline.keyframes.KeyframeGroup
import app.framewell.ui.timeline.keyframes.keyframeGroups

internal sealed interface AttributeGroup {
    data class Keyframes(val group: KeyframeGroup) : AttributeGroup
    data object Color : AttributeGroup
    data object Lut : AttributeGroup
    data object Grain : AttributeGroup
    data object Speed : AttributeGroup
    data object Audio : AttributeGroup
}

internal fun attributeGroupsFor(source: Clip): List<AttributeGroup> {
    val plain = listOf(
        AttributeGroup.Color,
        AttributeGroup.Lut,
        AttributeGroup.Grain,
        AttributeGroup.Speed,
        AttributeGroup.Audio,
    )
    val speedApplies = source.kind == ClipKind.media
    return keyframeGroups.map { AttributeGroup.Keyframes(it) } +
        plain.filter { it != AttributeGroup.Speed || speedApplies }
}

@StringRes
internal fun AttributeGroup.labelRes(): Int = when (this) {
    is AttributeGroup.Keyframes -> group.title
    AttributeGroup.Color -> R.string.timeline_attributes_color
    AttributeGroup.Lut -> R.string.timeline_attributes_lut
    AttributeGroup.Grain -> R.string.timeline_attributes_grain
    AttributeGroup.Speed -> R.string.timeline_attributes_speed
    AttributeGroup.Audio -> R.string.timeline_attributes_audio
}

internal fun AttributeGroup.checkedByDefault(): Boolean = this != AttributeGroup.Speed
