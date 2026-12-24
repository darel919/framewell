package app.framewell.render.visual

import android.opengl.GLES20
import androidx.media3.common.VideoFrameProcessingException
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil
import androidx.media3.common.util.Size
import androidx.media3.effect.BaseGlShaderProgram

internal class ClipVisualShaderProgram(private val settings: VisualSettings) : BaseGlShaderProgram(false, 1) {
    private var program: GlProgram? = null
    private var curveTexture = 0
    private var lutTexture = 0
    private var grainTexture = 0
    private var inputWidth = 0
    private var inputHeight = 0

    override fun configure(inputWidth: Int, inputHeight: Int): Size {
        this.inputWidth = inputWidth
        this.inputHeight = inputHeight
        if (program == null) createResources()
        return Size(settings.output.width, settings.output.height)
    }

    override fun drawFrame(inputTexId: Int, presentationTimeUs: Long) {
        val program = checkNotNull(program) { "configure() must run before drawFrame()" }
        val clipTimeUs = settings.timing.clipTimeUs(presentationTimeUs)
        val motion = settings.motion.valuesAt(clipTimeUs)
        motion[Animatable.OPACITY.ordinal] *= settings.fade(clipTimeUs)
        program.use()
        program.setSamplerTexIdUniform("uTexSampler", inputTexId, 0)
        program.setSamplerTexIdUniform("uCurve", curveTexture, 1)
        program.setSamplerTexIdUniform("uLut", lutTexture, 2)
        program.setSamplerTexIdUniform("uGrain", grainTexture, 3)
        program.bindGeometry(motion, inputWidth, inputHeight, settings.output)
        program.bindChromaKey(settings.chromaKey)
        program.bindGrade(settings.grade)
        program.bindGradeMask(settings.mask)
        program.bindGrain(settings.grain, settings.timing.timelineTimeUs(presentationTimeUs), settings.output)
        program.bindTransition(settings.transition, clipTimeUs)
        program.setFloatUniform("uActive", settings.timing.activeFactor(presentationTimeUs))
        program.setFloatUniform("uOverlay", if (settings.adjustment) 1f else 0f)
        program.setFloatUniform("uOpaque", if (settings.opaque) 1f else 0f)
        program.setFloatUniform("uStraightInput", if (settings.straightInput) 1f else 0f)
        program.setBufferAttribute(
            "aFramePosition",
            GlUtil.getNormalizedCoordinateBounds(),
            GlUtil.HOMOGENEOUS_COORDINATE_VECTOR_SIZE,
        )
        program.bindAttributesAndUniforms()
        GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4)
        GlUtil.checkGlError()
    }

    override fun release() {
        super.release()
        try {
            program?.delete()
            GlUtil.deleteTexture(curveTexture)
            GlUtil.deleteTexture(lutTexture)
            GlUtil.deleteTexture(grainTexture)
        } catch (e: GlUtil.GlException) {
            throw VideoFrameProcessingException.from(e)
        }
    }

    private fun createResources() {
        program = GlProgram(ClipShaderSource.VERTEX, ClipShaderSource.FRAGMENT)
        val curve = settings.grade.curve
        curveTexture = GlTextures.upload(curve?.rgba, CurveTable.WIDTH, 1)
        val lut = settings.grade.lut
        lutTexture = GlTextures.upload(lut?.atlas, lut?.size ?: 1, lut?.let { it.size * it.size } ?: 1)
        grainTexture = if (settings.grain == null) {
            GlTextures.upload(null, 1, 1)
        } else {
            GlTextures.upload(
                GrainAtlas.pixels,
                GrainAtlas.TILE,
                GrainAtlas.ATLAS_ROWS,
                filter = GLES20.GL_LINEAR,
                wrapS = GLES20.GL_REPEAT,
            )
        }
    }
}
