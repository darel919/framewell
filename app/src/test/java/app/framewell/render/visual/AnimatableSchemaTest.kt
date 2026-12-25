package app.framewell.render.visual

import app.framewell.render.effects.builtin.BuiltInEffects
import org.junit.Assert.assertEquals
import org.junit.Test

class AnimatableSchemaTest {
    private val keyframeableIds = BuiltInEffects.registry().keyframeableParameters().map { it.id }

    @Test
    fun animatableKeysAreExactlyTheKeyframeableBuiltInParameters() {
        assertEquals(keyframeableIds.sorted(), Animatable.entries.map { it.key }.sorted())
    }

    @Test
    fun keyframeableIdsAreUniqueBecauseClipKeyframesAreKeyedByIdAlone() {
        assertEquals(keyframeableIds.size, keyframeableIds.toSet().size)
    }
}
