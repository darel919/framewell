package app.framewell.render.visual

import android.opengl.GLES20
import androidx.media3.common.VideoFrameProcessingException
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil
import androidx.media3.common.util.Size
import androidx.media3.effect.BaseGlShaderProgram
import app.framewell.render.health.EffectFaults

internal class ClipVisualShaderProgram(private val settings: VisualSettings) : BaseGlShaderProgram(false, 1) {
    private var program: GlProgram? = null
    private var curveTexture = 0
    private var lutTexture = 0
    private var grainTexture = 0
    private var inputWidth = 0
    private var inputHeight = 0
    private val passthrough = PassthroughProgram()
    private val passLog = EffectPassLog(settings.clip.id, settings.stageId)
    private val gpuTimer = GpuFrameTimer()
    private val faults by lazy { EffectFaults(settings.clip) }
    private val geometryOnly by lazy { settings.geometryOnly() }
    private val inputTransform by lazy {
        if (settings.adjustment || (settings.plan.input != InputStage.builtIn &&
                !(settings.plan.input == InputStage.conversionLut && settings.grade.lut == null))) {
            null
        } else {
            InputTransform.of(settings.clip.sourceProfile)
        }
    }

    override fun configure(inputWidth: Int, inputHeight: Int): Size {
        this.inputWidth = inputWidth
        this.inputHeight = inputHeight
        if (program == null) program = faults.guard(PROGRAM_STAGE) { createResources() }
        return Size(settings.output.width, settings.output.height)
    }

    override fun drawFrame(inputTexId: Int, presentationTimeUs: Long) {
        if (settings.plan.input == InputStage.conversionLut && settings.grade.lut == null) {
            faults.guard("conversionLut") { error("Conversion LUT could not be loaded") }
        }
        gpuTimer.collect()
        val built = program
        val drawn = built?.let {
            faults.guard(settings.stageId) { drawEffect(it, settings, inputTexId, presentationTimeUs) }
        } ?: built?.let {
            faults.guard(GEOMETRY_ONLY_STAGE) { drawEffect(it, geometryOnly, inputTexId, presentationTimeUs) }
        }
        if (drawn == null) faults.guard(PASSTHROUGH_STAGE) { passthrough.draw(inputTexId) } else passLog.frameDrawn()
    }

    override fun release() {
        super.release()
        try {
            program?.delete()
            GlUtil.deleteTexture(curveTexture)
            GlUtil.deleteTexture(lutTexture)
            GlUtil.deleteTexture(grainTexture)
            passthrough.release()
            gpuTimer.release()
        } catch (e: GlUtil.GlException) {
            throw VideoFrameProcessingException.from(e)
        }
    }

    private fun drawEffect(program: GlProgram, settings: VisualSettings, inputTexId: Int, presentationTimeUs: Long) {
        val clipTimeUs = settings.timing.clipTimeUs(presentationTimeUs)
        val motion = settings.motion.valuesAt(clipTimeUs)
        motion[Animatable.OPACITY.ordinal] *= settings.fade(clipTimeUs)
        program.use()
        program.setSamplerTexIdUniform("uTexSampler", inputTexId, 0)
        program.setSamplerTexIdUniform("uCurve", curveTexture, 1)
        program.setSamplerTexIdUniform("uLut", lutTexture, 2)
        program.setSamplerTexIdUniform("uGrain", grainTexture, 3)
        program.bindInputTransform(inputTransform)
        program.bindConversionLut(settings.plan.input, settings.grade.lut)
        program.bindGeometry(motion, inputWidth, inputHeight, settings.plan.aspect)
        program.bindChromaKey(settings.plan.chromaKey)
        program.bindGrade(settings.grade)
        program.bindGradeMask(settings.plan.mask)
        program.bindGrain(settings.plan.grain, settings.timing.timelineTimeUs(presentationTimeUs))
        program.bindTransitions(settings.plan.transition, settings.plan.transitionOut, clipTimeUs)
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
        gpuTimer.measure { GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4) }
        GlUtil.checkGlError()
    }

    private fun createResources(): GlProgram {
        gpuTimer.start()
        val created = GlProgram(ClipShaderSource.VERTEX, ClipShaderSource.FRAGMENT)
        val curve = settings.grade.curve
        curveTexture = GlTextures.upload(curve?.rgba, CurveTable.WIDTH, 1)
        val lut = settings.grade.lut
        lutTexture = GlTextures.upload(lut?.atlas, lut?.size ?: 1, lut?.let { it.size * it.size } ?: 1)
        grainTexture = if (settings.plan.grain == null) {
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
        return created
    }
}
