package app.framewell.ui.timeline.keyframes

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import app.framewell.model.Clip
import app.framewell.model.Keyframe
import app.framewell.render.visual.Animatable
import app.framewell.render.visual.KeyframeSampler

internal fun Clip.valueAt(property: Animatable, clipTimeUs: Long): Float {
    val base = property.read(transform)
    val keys = keysOf(property)
    return if (keys.isEmpty()) base else KeyframeSampler(keys).sample(clipTimeUs, base)
}

@Composable
internal fun rememberValueAt(keys: List<Keyframe>, base: Float, clipTimeUs: Long): Float {
    val sampler = remember(keys) { if (keys.isEmpty()) null else KeyframeSampler(keys) }
    return sampler?.sample(clipTimeUs, base) ?: base
}
