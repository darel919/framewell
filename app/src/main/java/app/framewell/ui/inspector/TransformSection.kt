package app.framewell.ui.inspector

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.Transform
import app.framewell.ui.controls.ValueSlider

private const val CROP_MAX = 0.5f

@Composable
fun TransformSection(clip: Clip, edit: ClipEdit) {
    val transform = clip.transform
    InspectorSection(R.string.inspector_transform) {
        ValueSlider(stringResource(R.string.transform_position_x), transform.x, -1f..1f) { v ->
            edit { it.copy(transform = it.transform.copy(x = v)) }
        }
        ValueSlider(stringResource(R.string.transform_position_y), transform.y, -1f..1f) { v ->
            edit { it.copy(transform = it.transform.copy(y = v)) }
        }
        ValueSlider(stringResource(R.string.transform_scale), transform.scale, 0.1f..4f) { v ->
            edit { it.copy(transform = it.transform.copy(scale = v)) }
        }
        ValueSlider(stringResource(R.string.transform_rotation), transform.rotation, -180f..180f) { v ->
            edit { it.copy(transform = it.transform.copy(rotation = v)) }
        }
        ValueSlider(stringResource(R.string.transform_opacity), transform.opacity, 0f..1f) { v ->
            edit { it.copy(transform = it.transform.copy(opacity = v)) }
        }
        CropSliders(transform, edit)
    }
}

@Composable
private fun CropSliders(transform: Transform, edit: ClipEdit) {
    ValueSlider(stringResource(R.string.crop_left), transform.cropLeft, 0f..CROP_MAX) { v ->
        edit { it.copy(transform = it.transform.copy(cropLeft = v)) }
    }
    ValueSlider(stringResource(R.string.crop_top), transform.cropTop, 0f..CROP_MAX) { v ->
        edit { it.copy(transform = it.transform.copy(cropTop = v)) }
    }
    ValueSlider(stringResource(R.string.crop_right), transform.cropRight, 0f..CROP_MAX) { v ->
        edit { it.copy(transform = it.transform.copy(cropRight = v)) }
    }
    ValueSlider(stringResource(R.string.crop_bottom), transform.cropBottom, 0f..CROP_MAX) { v ->
        edit { it.copy(transform = it.transform.copy(cropBottom = v)) }
    }
}
