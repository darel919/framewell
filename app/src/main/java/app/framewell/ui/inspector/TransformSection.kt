package app.framewell.ui.inspector

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.EffectDeclarations
import app.framewell.model.Transform
import app.framewell.ui.controls.ValueSlider

@Composable
fun TransformSection(clip: Clip, edit: ClipEdit) {
    val transform = clip.transform
    InspectorSection(R.string.inspector_transform) {
        ValueSlider(stringResource(R.string.transform_position_x), transform.x, EffectDeclarations.Geometry.x.range) { v ->
            edit { it.copy(transform = it.transform.copy(x = v)) }
        }
        ValueSlider(stringResource(R.string.transform_position_y), transform.y, EffectDeclarations.Geometry.y.range) { v ->
            edit { it.copy(transform = it.transform.copy(y = v)) }
        }
        ValueSlider(stringResource(R.string.transform_scale), transform.scale, EffectDeclarations.Geometry.scale.range) { v ->
            edit { it.copy(transform = it.transform.copy(scale = v)) }
        }
        ValueSlider(stringResource(R.string.transform_rotation), transform.rotation, EffectDeclarations.Geometry.rotation.range) { v ->
            edit { it.copy(transform = it.transform.copy(rotation = v)) }
        }
        ValueSlider(stringResource(R.string.transform_opacity), transform.opacity, EffectDeclarations.Opacity.opacity.range) { v ->
            edit { it.copy(transform = it.transform.copy(opacity = v)) }
        }
        CropSliders(transform, edit)
    }
}

@Composable
private fun CropSliders(transform: Transform, edit: ClipEdit) {
    ValueSlider(stringResource(R.string.crop_left), transform.cropLeft, EffectDeclarations.Geometry.cropLeft.range) { v ->
        edit { it.copy(transform = it.transform.copy(cropLeft = v)) }
    }
    ValueSlider(stringResource(R.string.crop_top), transform.cropTop, EffectDeclarations.Geometry.cropTop.range) { v ->
        edit { it.copy(transform = it.transform.copy(cropTop = v)) }
    }
    ValueSlider(stringResource(R.string.crop_right), transform.cropRight, EffectDeclarations.Geometry.cropRight.range) { v ->
        edit { it.copy(transform = it.transform.copy(cropRight = v)) }
    }
    ValueSlider(stringResource(R.string.crop_bottom), transform.cropBottom, EffectDeclarations.Geometry.cropBottom.range) { v ->
        edit { it.copy(transform = it.transform.copy(cropBottom = v)) }
    }
}
