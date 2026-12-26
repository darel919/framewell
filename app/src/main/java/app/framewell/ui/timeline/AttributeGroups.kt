package app.framewell.ui.timeline

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.editor.idList
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import kotlinx.serialization.json.put

internal enum class AttributeGroup(@StringRes val labelRes: Int, val checkedByDefault: Boolean = true) {
    Motion(R.string.keyframes_group_motion),
    Appearance(R.string.keyframes_group_appearance),
    Crop(R.string.keyframes_group_crop),
    Color(R.string.timeline_attributes_color),
    Lut(R.string.timeline_attributes_lut),
    Grain(R.string.timeline_attributes_grain),
    Speed(R.string.timeline_attributes_speed, checkedByDefault = false),
    Audio(R.string.timeline_attributes_audio),
}

internal fun attributeGroupsFor(source: Clip): List<AttributeGroup> =
    askCore("interaction", "attributeGroups") {
        put("source", CoreJson.format.encodeToJsonElement(Clip.serializer(), source))
    }.idList().map { AttributeGroup.valueOf(it) }
