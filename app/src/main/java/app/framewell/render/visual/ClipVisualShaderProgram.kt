package app.framewell.render.visual

import android.content.Context
import android.opengl.GLES20
import android.os.SystemClock
import android.util.Log
import androidx.media3.common.VideoFrameProcessingException
import androidx.media3.common.util.GlProgram
import androidx.media3.common.util.GlUtil
import androidx.media3.common.util.Size
import androidx.media3.effect.BaseGlShaderProgram
import app.framewell.R
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.LutColourSpace
import app.framewell.model.Project
import app.framewell.render.RenderContext
import kotlinx.serialization.json.buildJsonObject
import app.framewell.render.health.EffectFaults
import app.framewell.render.timeline.modelJson
import java.io.File
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import app.framewell.export.OutputCheck
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.add
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

internal class ClipVisualShaderProgram(
    private val settings: VisualSettings,
    private val useHdr: Boolean,
    private val appContext: Context,
) : BaseGlShaderProgram(useHdr, 1) {
    private var program: GlProgram? = null
    private var curveTexture = 0
    private val lutTextures = IntArray(5)
    private var uploadedLut: CubeLut? = null
    private var grainTexture = 0
    private var inputWidth = 0
    private var inputHeight = 0
    private val passthrough = PassthroughProgram()
    private val passLog = EffectPassLog(settings.clip.id, settings.stageId)
    private val faults by lazy { EffectFaults(settings.clip) }
    private val geometryOnly by lazy { settings.geometryOnly() }
    private val appleLogNeeded = !settings.adjustment && settings.plan.input == InputStage.builtIn
    private var inputTransform: InputTransform? = null
    private var confirmedOutcome: DrawOutcome? = null
    private var confirmedComplete: Boolean? = null
    private var lastConfirmationAttemptMs = 0L
    private var pendingOutcome: DrawOutcome? = null
    @Volatile private var released = false
    private val gradeSession = settings.gradeSession

    override fun configure(inputWidth: Int, inputHeight: Int): Size {
        this.inputWidth = inputWidth
        this.inputHeight = inputHeight
        if (program == null) program = faults.guard(PROGRAM_STAGE) { createResources() }
        return Size(settings.output.width, settings.output.height)
    }

    override fun drawFrame(inputTexId: Int, presentationTimeUs: Long) {
        if (settings.plan.unavailable) {
            drawUnavailable()
            reportAfterDraw(
                DrawOutcome(PASSTHROUGH_STAGE, emptyList(), false, emptyList()),
                settings.timing.timelineTimeUs(presentationTimeUs),
            )
            return
        }
        val failures = mutableListOf<String>()
        val stages = mutableListOf<String>()
        val draw = drawWith(program, inputTexId, presentationTimeUs, failures, stages)
        reportAfterDraw(
            DrawOutcome(draw, failures, settings.plan.mask != null, stages),
            settings.timing.timelineTimeUs(presentationTimeUs),
        )
    }

    private fun drawWith(
        built: GlProgram?,
        inputTexId: Int,
        presentationTimeUs: Long,
        failures: MutableList<String>,
        stageIds: MutableList<String>,
    ): String {
        if (built == null) {
            failures += PROGRAM_STAGE
            faults.guard(PROGRAM_STAGE) { error(clipFailureMessage(appContext, PROGRAM_STAGE)) }
            return drawPassthrough(inputTexId)
        }
        if (settings.plan.input == InputStage.conversionLut && settings.grade.lut == null) {
            failures += CONVERSION_LUT_STAGE
            faults.guard(CONVERSION_LUT_STAGE) { error(clipFailureMessage(appContext, CONVERSION_LUT_STAGE)) }
        } else if (appleLogReady(failures)) {
            val drawnStages = drawStage(built, settings, inputTexId, presentationTimeUs)
            if (drawnStages != null) {
                stageIds += drawnStages
                if (lookLutMissing()) failures += LOOK_LUT_STAGE
                passLog.frameDrawn()
                return CLIP_VISUAL_STAGE
            }
            failures += CLIP_VISUAL_STAGE
        }
        return drawGeometryOnly(built, inputTexId, presentationTimeUs, failures, stageIds)
    }

    private fun appleLogReady(failures: MutableList<String>): Boolean {
        if (!appleLogNeeded || inputTransform != null) return true
        inputTransform = faults.guard(APPLE_LOG2_STAGE) {
            checkNotNull(InputTransform.of(settings.clip.sourceProfile)) { "The Apple Log 2 transform is unavailable" }
        }
        if (inputTransform == null) failures += APPLE_LOG2_STAGE
        return inputTransform != null
    }

    private fun drawGeometryOnly(
        built: GlProgram,
        inputTexId: Int,
        presentationTimeUs: Long,
        failures: MutableList<String>,
        stageIds: MutableList<String>,
    ): String {
        val drawnStages = drawStage(built, geometryOnly, inputTexId, presentationTimeUs)
        if (drawnStages != null) {
            stageIds += drawnStages
            passLog.frameDrawn()
            return GEOMETRY_ONLY_STAGE
        }
        failures += GEOMETRY_ONLY_STAGE
        return drawPassthrough(inputTexId)
    }

    private fun reportAfterDraw(outcome: DrawOutcome, timeUs: Long) {
        if (settings.intent == RenderIntent.export) {
            reportExportAfterDraw(outcome, timeUs)
            return
        }
        reportInteractiveAfterDraw(outcome, timeUs)
    }

    private fun reportExportAfterDraw(outcome: DrawOutcome, timeUs: Long) {
        val complete = outcome.stages.isEmpty() || Media3DrawFence.awaitAfterDraw()
        report(outcome.frameReport(complete), timeUs)
    }

    private fun reportInteractiveAfterDraw(outcome: DrawOutcome, timeUs: Long) {
        val shouldReport = synchronized(this) {
            val nowMs = SystemClock.elapsedRealtime()
            val sameOutcome = outcome == confirmedOutcome
            val recentlyFailed = sameOutcome && confirmedComplete == false &&
                nowMs - lastConfirmationAttemptMs < FENCE_RETRY_MS
            if (
                released || !gradeSessionIsCurrent() || outcome == pendingOutcome ||
                (sameOutcome && confirmedComplete == true) || recentlyFailed
            ) {
                false
            } else {
                pendingOutcome = outcome
                lastConfirmationAttemptMs = nowMs
                true
            }
        }
        if (!shouldReport) return
        val confirm: (Boolean) -> Unit = { complete ->
            val accepted = synchronized(this) {
                if (released || !gradeSessionIsCurrent()) {
                    if (pendingOutcome == outcome) pendingOutcome = null
                    false
                } else {
                    if (pendingOutcome == outcome) pendingOutcome = null
                    confirmedOutcome = outcome
                    confirmedComplete = complete
                    lastConfirmationAttemptMs = SystemClock.elapsedRealtime()
                    true
                }
            }
            if (accepted) {
                try {
                    report(outcome.frameReport(complete), timeUs)
                } catch (failure: Exception) {
                    synchronized(this) {
                        confirmedOutcome = outcome
                        confirmedComplete = false
                        lastConfirmationAttemptMs = SystemClock.elapsedRealtime()
                    }
                    gradeSession?.let { GradeUnavailable.mark(settings.clip.id, it) }
                    Log.e("FramewellColour", "Media3 preview stage confirmation failed", failure)
                }
            }
        }
        if (outcome.stages.isEmpty()) {
            Media3DrawFence.enqueue { confirm(true) }
        } else {
            Media3DrawFence.afterDraw(confirm)
        }
    }

    private fun report(next: FrameReport, timeUs: Long) {
        val verdict = observeMedia3(settings, next, timeUs)
        verdict.halt?.let { throw VideoFrameProcessingException(media3HaltMessage(appContext, it, verdict.refusal)) }
        gradeSession?.let { session ->
            if (verdict.unavailable) {
                GradeUnavailable.mark(settings.clip.id, session)
            } else {
                GradeUnavailable.clear(settings.clip.id, session)
            }
        }
    }

    private fun gradeSessionIsCurrent(): Boolean =
        gradeSession?.let { GradeUnavailable.isCurrent(it) } ?: true

    private fun drawStage(
        program: GlProgram,
        stage: VisualSettings,
        inputTexId: Int,
        presentationTimeUs: Long,
    ): List<String>? = faults.guard(stage.stageId) { drawEffect(program, stage, inputTexId, presentationTimeUs) }

    private fun lookLutMissing(): Boolean = settings.clip.lutPath != null &&
        settings.plan.input != InputStage.conversionLut && settings.grade.lut == null

    private fun drawUnavailable() {
        GLES20.glClearColor(0f, 0f, 0f, 0f)
        GLES20.glClear(GLES20.GL_COLOR_BUFFER_BIT)
        GlUtil.checkGlError()
    }

    private fun drawPassthrough(inputTexId: Int): String {
        faults.guard(PASSTHROUGH_STAGE) { passthrough.draw(inputTexId) }
        return PASSTHROUGH_STAGE
    }

    override fun release() {
        released = true
        super.release()
        try {
            program?.delete()
            GlUtil.deleteTexture(curveTexture)
            lutTextures.filter { it != 0 }.forEach { GlUtil.deleteTexture(it) }
            GlUtil.deleteTexture(grainTexture)
            passthrough.release()
        } catch (e: GlUtil.GlException) {
            throw VideoFrameProcessingException.from(e)
        }
    }

    private fun drawEffect(
        program: GlProgram,
        settings: VisualSettings,
        inputTexId: Int,
        presentationTimeUs: Long,
    ): List<String> {
        val clipTimeUs = settings.timing.clipTimeUs(presentationTimeUs)
        val motion = settings.motion.valuesAt(clipTimeUs)
        motion[Animatable.OPACITY.ordinal] *= settings.fade(clipTimeUs)
        val stageIds = mutableListOf<String>()
        program.use()
        bindSamplers(program, inputTexId)
        val lut = uploadedLut.takeIf { settings.grade.lut != null }
        program.bindStage(stageIds, APPLE_LOG2_STAGE) { bindInputTransform(inputTransform) }
        program.bindStage(stageIds, CONVERSION_LUT_STAGE) { bindConversionLut(settings.plan.input, lut) }
        program.bindStage(stageIds, GEOMETRY_STAGE, OPACITY_STAGE, FADE_STAGE) {
            bindGeometry(motion, inputWidth, inputHeight, settings.plan.aspect)
        }
        program.bindStage(stageIds, CHROMA_KEY_STAGE) { bindChromaKey(settings.plan.chromaKey) }
        program.bindStage(stageIds, GRADE_STAGE, CURVE_STAGE) { bindGrade(settings.grade, lut) }
        program.bindStage(stageIds, MASK_STAGE) { bindGradeMask(settings.plan.mask) }
        program.bindStage(stageIds, GRAIN_STAGE) {
            bindGrain(settings.plan.grain, settings.timing.timelineTimeUs(presentationTimeUs))
        }
        program.bindStage(stageIds, TRANSITION_STAGE) {
            bindTransitions(settings.plan.transition, settings.plan.transitionOut, clipTimeUs)
        }
        if (lut != null) stageIds += LOOK_LUT_STAGE
        drawQuad(program, settings, presentationTimeUs)
        return stageIds
    }

    private fun drawQuad(program: GlProgram, settings: VisualSettings, presentationTimeUs: Long) {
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

    private fun bindSamplers(program: GlProgram, inputTexId: Int) {
        program.setSamplerTexIdUniform("uTexSampler", inputTexId, 0)
        program.setSamplerTexIdUniform("uCurve", curveTexture, 1)
        program.setSamplerTexIdUniform("uLut", lutTextures[0], 2)
        for (bank in 1..4) {
            program.setSamplerTexIdUniform("uLutBank$bank", lutTextures[bank].takeIf { it != 0 } ?: lutTextures[0], bank + 3)
        }
        program.setSamplerTexIdUniform("uGrain", grainTexture, 3)
    }

    private fun GlProgram.bindStage(bound: MutableList<String>, vararg stages: String, bind: GlProgram.() -> Unit) {
        bind()
        bound += stages
    }

    private fun createResources(): GlProgram {
        val space = if (useHdr) settings.spaces.hdr else settings.spaces.sdr
        val created = GlProgram(ClipShaderSource.VERTEX, ClipShaderSource.fragment(space))
        try {
            uploadGradeTextures()
            grainTexture = uploadGrain()
        } catch (failure: Exception) {
            GLES20.glDeleteTextures(1, intArrayOf(curveTexture), 0)
            GLES20.glDeleteTextures(lutTextures.size, lutTextures, 0)
            curveTexture = 0
            lutTextures.fill(0)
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

    private fun fitLut(lut: CubeLut): CubeLut {
        val limit = IntArray(1)
        GLES20.glGetIntegerv(GLES20.GL_MAX_TEXTURE_SIZE, limit, 0)
        val edge = limit[0]
        if (lut.texels.width <= edge && lut.texels.height <= edge) return lut
        check(edge > 0) { "The GLES texture limit is unavailable" }
        val path = checkNotNull(settings.clip.lutPath)
        val fitted = ColorNative.cubeLut(File(path).readText(), edge)
        Log.d("FramewellColour", "LUT atlas uses ${fitted.pages.size} GLES texture banks")
        return fitted
    }

    private fun uploadGradeTextures() {
        val curve = GlTextures.uploadTexels(settings.grade.curve?.texels, requiresHalfFloat = useHdr)
        curveTexture = curve.id
        val hdrLut = useHdr || settings.clip.lutColourSpace != LutColourSpace.rec709
        uploadedLut = settings.grade.lut?.let(::fitLut)
        val pages = uploadedLut?.pages.orEmpty()
        if (pages.isEmpty()) {
            lutTextures[0] = GlTextures.upload(null, 1, 1)
            return
        }
        for ((bank, page) in pages.withIndex()) {
            val uploaded = GlTextures.uploadTexels(
                page,
                requiresHalfFloat = hdrLut || settings.intent == RenderIntent.export,
            )
            lutTextures[bank] = uploaded.id
            GlTextures.reportLutStorage(uploaded.storage)
        }
    }
}

private const val CONVERSION_LUT_STAGE = "conversionLut"
private const val LOOK_LUT_STAGE = "lut"
private const val GEOMETRY_STAGE = "geometry"
private const val OPACITY_STAGE = "opacity"
private const val FADE_STAGE = "fade"
private const val GRADE_STAGE = "grade"
private const val CURVE_STAGE = "curve"
private const val APPLE_LOG2_STAGE = "appleLog2"
private const val CHROMA_KEY_STAGE = "chromaKey"
private const val MASK_STAGE = "mask"
private const val GRAIN_STAGE = "grain"
private const val TRANSITION_STAGE = "transition"
private const val FENCE_RETRY_MS = 1_000L

internal fun clipFailureMessage(context: Context, stage: String): String = context.getString(
    when (stage) {
        CONVERSION_LUT_STAGE -> R.string.clip_conversion_lut_failed
        else -> R.string.clip_shader_compile_failed
    },
)

internal data class FrameReport(
    val draw: String,
    val failures: List<String>,
    val maskBound: Boolean,
    val completed: List<String>,
)

private data class DrawOutcome(
    val draw: String,
    val failures: List<String>,
    val maskBound: Boolean,
    val stages: List<String>,
) {
    fun frameReport(complete: Boolean): FrameReport = FrameReport(
        draw,
        failures,
        maskBound,
        stages.takeIf { complete }.orEmpty(),
    )
}

internal class Media3Verdict(val unavailable: Boolean, val halt: String?, val refusal: JsonObject?)

internal fun media3HaltMessage(context: Context, code: String, refusal: JsonObject?): String = when (code) {
    "diagnosticFault" -> context.getString(R.string.media3_diagnostic_fault)
    else -> refusal?.let { requiredStageMessage(context, it) } ?: context.getString(R.string.media3_export_held)
}

private fun requiredStageMessage(context: Context, refusal: JsonObject): String = context.getString(
    R.string.check_required_stage,
    OutputCheck.stageLabel(context, refusal.getValue("stage").jsonPrimitive.content),
    refusal.getValue("clipId").jsonPrimitive.content,
    OutputCheck.routeLabel(context, refusal.getValue("backend").jsonPrimitive.content),
)

internal fun observeMedia3(settings: VisualSettings, report: FrameReport, timeUs: Long): Media3Verdict = synchronized(Media3Ledger) {
    val exporting = settings.intent == RenderIntent.export
    val reply = askCore("render", "media3Observe") {
        put("clip", modelJson(Clip.serializer(), settings.clip))
        put("intent", settings.intent.name)
        put("effects", settings.plan.grade)
        put("timeUs", timeUs)
        put("draw", report.draw)
        putJsonArray("failures") { report.failures.forEach { add(it) } }
        putJsonArray("completed") { report.completed.forEach { add(it) } }
        put("maskBound", report.maskBound)
        if (exporting) Media3Ledger.current()?.let { put("ledger", it) }
    }.jsonObject
    if (exporting) reply["ledger"]?.takeUnless { it is JsonNull }?.let(Media3Ledger::update)
    Media3Verdict(
        unavailable = reply.getValue("unavailable").jsonPrimitive.boolean,
        halt = reply["halt"]?.takeUnless { it is JsonNull }?.jsonPrimitive?.content,
        refusal = reply["refusal"]?.takeUnless { it is JsonNull }?.jsonObject,
    )
}

internal object Media3Ledger {
    private var session: JsonElement? = null

    @Synchronized
    fun begin(ledger: JsonElement) {
        session = ledger
    }

    @Synchronized
    fun plan(context: RenderContext) {
        val previous = session ?: return
        session = askCore("render", "beginMedia3Obligations") {
            put("project", modelJson(Project.serializer(), context.project))
            put("span", buildJsonObject {
                put("startUs", context.window.startUs)
                put("endUs", context.window.endUs)
            })
            put("useProxies", context.options.useProxies)
            put("ledger", previous)
        }
    }

    @Synchronized
    fun current(): JsonElement? = session

    @Synchronized
    fun update(ledger: JsonElement) {
        if (session != null) session = ledger
    }

    @Synchronized
    fun end(): JsonElement? {
        val previous = session ?: return null
        session = null
        return askCore("render", "finishMedia3Obligations") { put("ledger", previous) }
    }
}

internal object GradeUnavailable {
    private val clipIds = MutableStateFlow<Set<String>>(emptySet())
    private val media3Ids = mutableSetOf<String>()
    private var openGlIds: Set<String> = emptySet()
    private var media3Session = 0L
    val unavailableClipIds: StateFlow<Set<String>> = clipIds.asStateFlow()

    @Synchronized
    fun beginMedia3Session(): Long {
        media3Session += 1L
        media3Ids.clear()
        publish()
        return media3Session
    }

    @Synchronized
    fun isCurrent(session: Long): Boolean = session == media3Session

    @Synchronized
    fun clearMedia3Session() {
        media3Session += 1L
        media3Ids.clear()
        publish()
    }

    @Synchronized
    fun replaceOpenGl(ids: Set<String>) {
        openGlIds = ids
        publish()
    }

    @Synchronized
    fun mark(clipId: String, session: Long) {
        if (session != media3Session) return
        media3Ids += clipId
        publish()
    }

    @Synchronized
    fun clear(clipId: String, session: Long) {
        if (session != media3Session) return
        media3Ids -= clipId
        publish()
    }

    private fun publish() {
        clipIds.value = openGlIds + media3Ids
    }
}
