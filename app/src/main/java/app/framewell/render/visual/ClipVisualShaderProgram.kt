package app.framewell.render.visual

import android.opengl.GLES20
import android.util.Log
import androidx.media3.common.VideoFrameProcessingException
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil
import androidx.media3.common.util.Size
import androidx.media3.effect.BaseGlShaderProgram
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.LutColourSpace
import app.framewell.render.health.EffectFaults
import app.framewell.render.timeline.modelJson
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.add
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

internal class ClipVisualShaderProgram(private val settings: VisualSettings, private val useHdr: Boolean) :
    BaseGlShaderProgram(useHdr, 1) {
    private var program: GlProgram? = null
    private var curveTexture = 0
    private var lutTexture = 0
    private var grainTexture = 0
    private var inputWidth = 0
    private var inputHeight = 0
    private val passthrough = PassthroughProgram()
    private val passLog = EffectPassLog(settings.clip.id, settings.stageId)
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
    private var lastReport: FrameReport? = null

    override fun configure(inputWidth: Int, inputHeight: Int): Size {
        this.inputWidth = inputWidth
        this.inputHeight = inputHeight
        if (program == null) program = faults.guard(PROGRAM_STAGE) { createResources() }
        return Size(settings.output.width, settings.output.height)
    }

    override fun drawFrame(inputTexId: Int, presentationTimeUs: Long) {
        val failures = mutableListOf<String>()
        val draw = drawWith(program, inputTexId, presentationTimeUs, failures)
        report(
            FrameReport(draw, failures, settings.plan.mask != null),
            settings.timing.timelineTimeUs(presentationTimeUs),
        )
    }

    private fun drawWith(
        built: GlProgram?,
        inputTexId: Int,
        presentationTimeUs: Long,
        failures: MutableList<String>,
    ): String {
        if (built == null) {
            failures += PROGRAM_STAGE
            faults.guard(PROGRAM_STAGE) { error(PROGRAM_FAILURE) }
            return drawPassthrough(inputTexId)
        }
        if (settings.plan.input == InputStage.conversionLut && settings.grade.lut == null) {
            failures += CONVERSION_LUT_STAGE
            faults.guard(CONVERSION_LUT_STAGE) { error(CONVERSION_LUT_FAILURE) }
        } else if (drawStage(built, settings, inputTexId, presentationTimeUs)) {
            if (lookLutMissing()) failures += LOOK_LUT_STAGE
            passLog.frameDrawn()
            return CLIP_VISUAL_STAGE
        } else {
            failures += CLIP_VISUAL_STAGE
        }
        return drawGeometryOnly(built, inputTexId, presentationTimeUs, failures)
    }

    private fun drawGeometryOnly(
        built: GlProgram,
        inputTexId: Int,
        presentationTimeUs: Long,
        failures: MutableList<String>,
    ): String {
        if (drawStage(built, geometryOnly, inputTexId, presentationTimeUs)) {
            passLog.frameDrawn()
            return GEOMETRY_ONLY_STAGE
        }
        failures += GEOMETRY_ONLY_STAGE
        return drawPassthrough(inputTexId)
    }

    private fun report(next: FrameReport, timeUs: Long) {
        if (next == lastReport && settings.intent != RenderIntent.export) return
        lastReport = next
        val verdict = observeMedia3(settings, next, timeUs)
        verdict.halt?.let { throw VideoFrameProcessingException(it) }
        if (!settings.intent.substitutes) return
        if (verdict.unavailable) GradeUnavailable.mark(settings.clip.id) else GradeUnavailable.clear(settings.clip.id)
    }

    private fun drawStage(
        program: GlProgram,
        stage: VisualSettings,
        inputTexId: Int,
        presentationTimeUs: Long,
    ): Boolean = faults.guard(stage.stageId) { drawEffect(program, stage, inputTexId, presentationTimeUs) } != null

    private fun lookLutMissing(): Boolean = settings.clip.lutPath != null &&
        settings.plan.input != InputStage.conversionLut && settings.grade.lut == null

    private fun drawPassthrough(inputTexId: Int): String {
        faults.guard(PASSTHROUGH_STAGE) { passthrough.draw(inputTexId) }
        return PASSTHROUGH_STAGE
    }

    override fun release() {
        super.release()
        try {
            program?.delete()
            GlUtil.deleteTexture(curveTexture)
            GlUtil.deleteTexture(lutTexture)
            GlUtil.deleteTexture(grainTexture)
            passthrough.release()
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
        GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4)
        GlUtil.checkGlError()
    }

    private fun createResources(): GlProgram {
        val space = if (useHdr) settings.spaces.hdr else settings.spaces.sdr
        val created = GlProgram(ClipShaderSource.VERTEX, ClipShaderSource.fragment(space))
        try {
            uploadGradeTextures()
            grainTexture = uploadGrain()
        } catch (failure: Exception) {
            GLES20.glDeleteTextures(2, intArrayOf(curveTexture, lutTexture), 0)
            curveTexture = 0
            lutTexture = 0
            created.delete()
            throw failure
        }
        return created
    }

    private fun uploadGrain(): Int = if (settings.plan.grain == null) {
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

    private fun uploadGradeTextures() {
        val curve = GlTextures.uploadTexels(settings.grade.curve?.texels, requiresHalfFloat = useHdr)
        curveTexture = curve.id
        val hdrLut = useHdr || settings.clip.lutColourSpace != LutColourSpace.rec709
        val lut = GlTextures.uploadTexels(settings.grade.lut?.texels, requiresHalfFloat = hdrLut)
        lutTexture = lut.id
        if (settings.grade.lut != null) GlTextures.reportLutStorage(lut.storage)
        Log.d("FramewellColour", "Curve texture ${curve.storage}, LUT texture ${lut.storage}")
    }
}

private const val CONVERSION_LUT_STAGE = "conversionLut"
private const val CONVERSION_LUT_FAILURE = "Conversion LUT could not be loaded"
private const val PROGRAM_FAILURE = "Clip shader could not be compiled"
private const val LOOK_LUT_STAGE = "lut"

internal data class FrameReport(val draw: String, val failures: List<String>, val maskBound: Boolean)

internal class Media3Verdict(val unavailable: Boolean, val halt: String?)

internal fun observeMedia3(settings: VisualSettings, report: FrameReport, timeUs: Long): Media3Verdict {
    val exporting = settings.intent == RenderIntent.export
    val reply = askCore("render", "media3Observe") {
        put("clip", modelJson(Clip.serializer(), settings.clip))
        put("intent", settings.intent.name)
        put("effects", settings.plan.grade)
        put("timeUs", timeUs)
        put("draw", report.draw)
        putJsonArray("failures") { report.failures.forEach { add(it) } }
        put("maskBound", report.maskBound)
        if (exporting) Media3Ledger.current()?.let { put("ledger", it) }
    }.jsonObject
    if (exporting) reply["ledger"]?.takeUnless { it is JsonNull }?.let(Media3Ledger::update)
    return Media3Verdict(
        unavailable = reply.getValue("unavailable").jsonPrimitive.boolean,
        halt = reply["halt"]?.takeUnless { it is JsonNull }?.jsonPrimitive?.content,
    )
}

internal object Media3Ledger {
    private var session: JsonElement? = null

    @Synchronized
    fun begin(ledger: JsonElement) {
        session = ledger
    }

    @Synchronized
    fun current(): JsonElement? = session

    @Synchronized
    fun update(ledger: JsonElement) {
        if (session != null) session = ledger
    }

    @Synchronized
    fun end(): JsonElement? = session.also { session = null }
}

internal object GradeUnavailable {
    private val clipIds = MutableStateFlow<Set<String>>(emptySet())
    private val media3Ids = mutableSetOf<String>()
    private var openGlIds: Set<String> = emptySet()
    val unavailableClipIds: StateFlow<Set<String>> = clipIds.asStateFlow()

    @Synchronized
    fun replaceOpenGl(ids: Set<String>) {
        openGlIds = ids
        publish()
    }

    @Synchronized
    fun mark(clipId: String) {
        media3Ids += clipId
        publish()
    }

    @Synchronized
    fun clear(clipId: String) {
        media3Ids -= clipId
        publish()
    }

    private fun publish() {
        clipIds.value = openGlIds + media3Ids
    }
}
