package app.framewell.ui.inspector

import androidx.compose.runtime.Composable
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.EffectDeclarations
import app.framewell.model.Transform
import app.framewell.ui.controls.ValueSlider

@Composable
fun TransformSection(clip: Clip, edit: ClipEdit) {
    val transform = clip.transform
    InspectorSection(R.string.inspector_transform) {
        ValueSlider(EffectDeclarations.Geometry.x, transform.x) { v ->
            edit { it.copy(transform = it.transform.copy(x = v)) }
        }
        ValueSlider(EffectDeclarations.Geometry.y, transform.y) { v ->
            edit { it.copy(transform = it.transform.copy(y = v)) }
        }
        ValueSlider(EffectDeclarations.Geometry.scale, transform.scale) { v ->
            edit { it.copy(transform = it.transform.copy(scale = v)) }
        }
        ValueSlider(EffectDeclarations.Geometry.rotation, transform.rotation) { v ->
            edit { it.copy(transform = it.transform.copy(rotation = v)) }
        }
        ValueSlider(EffectDeclarations.Opacity.opacity, transform.opacity) { v ->
            edit { it.copy(transform = it.transform.copy(opacity = v)) }
        }
        CropSliders(transform, edit)
    }
}

@Composable
private fun CropSliders(transform: Transform, edit: ClipEdit) {
    ValueSlider(EffectDeclarations.Geometry.cropLeft, transform.cropLeft) { v ->
        edit { it.copy(transform = it.transform.copy(cropLeft = v)) }
    }
    ValueSlider(EffectDeclarations.Geometry.cropTop, transform.cropTop) { v ->
        edit { it.copy(transform = it.transform.copy(cropTop = v)) }
    }
    ValueSlider(EffectDeclarations.Geometry.cropRight, transform.cropRight) { v ->
        edit { it.copy(transform = it.transform.copy(cropRight = v)) }
    }
    ValueSlider(EffectDeclarations.Geometry.cropBottom, transform.cropBottom) { v ->
        edit { it.copy(transform = it.transform.copy(cropBottom = v)) }
    }
}
