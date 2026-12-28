package app.framewell.export

import android.content.Context
import android.media.MediaCodecInfo
import android.os.SystemClock
import android.util.Log
import androidx.annotation.Keep
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.publishFrom
import app.framewell.media.tempSibling
import app.framewell.model.Project
import app.framewell.model.Renderer
import app.framewell.playback.PreviewFiles
import app.framewell.ui.viewer.PreviewPreferences
import java.io.Closeable
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.job
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.add
import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.putJsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

@Serializable
internal data class RenderRoute(
    val renderer: Renderer,
    val unavailable: Boolean,
    val checkpoint: String,
    val video: JsonObject?,
    val nativeAudio: Boolean,
    val compatibility: String?,
    val problemCode: String? = null,
    val problem: JsonObject? = null,
    val target: JsonObject?,
    val zeroCopyRequested: Boolean = false,
    val renderDecision: JsonObject? = null,
) {
    val description: String get() = if (video != null) renderer.toString() else "Media3"
    val zeroCopy: Boolean get() = video?.get("zeroCopy")?.jsonPrimitive?.booleanOrNull == true
}

internal fun renderRoute(context: Context, project: Project, preset: ExportPreset, job: PendingExport, size: OutputSize?, range: ExportRange): RenderRoute {
    val reply = askCore("export", "renderRoute") {
        putProject(project)
        putPreset(preset)
        put("range", CoreJson.format.encodeToJsonElement(ExportRange.serializer(), range))
        put("software", job.software)
        job.retryRenderer?.let { put("retryRenderer", CoreJson.format.encodeToJsonElement(Renderer.serializer(), it)) }
        put("audioOnly", job.audioOnly)
        put("experimentalZeroCopy", PreviewPreferences(context).experimentalZeroCopy)
        job.hdrOverride?.let { put("hdrOverride", it) }
        putEncoders(size?.let { EncoderCatalog.matching(preset, it) }.orEmpty(), preset.videoMime)
    }
    return CoreJson.format.decodeFromJsonElement(RenderRoute.serializer(), reply).also { route ->
        route.compatibility?.let { Log.i(TAG, "Using Media3 for $it") }
    }
}

internal fun JsonObjectBuilder.putEncoders(encoders: List<MediaCodecInfo>, mime: String) {
    putJsonArray("encoders") {
        encoders.forEach { encoder ->
            addJsonObject {
                put("name", encoder.name)
                val capabilities = encoder.getCapabilitiesForType(mime)
                putJsonArray("formats") { capabilities.colorFormats.forEach { add(it) } }
                putJsonArray("profiles") { capabilities.profileLevels.forEach { add(it.profile) } }
            }
        }
    }
}

@Keep
internal class ExportCallbacks(
    context: Context,
    private val job: Job,
    private val report: (Float) -> Unit,
) : Closeable {
    private val files = PreviewFiles(context)
    private var lastUpdate = 0L
    var encoderName: String? = null
        private set

    fun open(uri: String): LongArray = files.open(uri)

    fun still(
        uri: String,
        width: Int,
        height: Int,
        displayP3: Boolean,
        baseLayer: Boolean,
    ): ShortArray =
        files.still(uri, width, height, displayP3, baseLayer)

    fun stillHead(uri: String): ByteArray = files.stillHead(uri)

    fun progress(fraction: Float): Boolean {
        val now = SystemClock.elapsedRealtime()
        if (job.isActive && now - lastUpdate >= 250L) {
            report(fraction)
            lastUpdate = now
        }
        return job.isActive
    }

    fun encoder(name: String) {
        encoderName = name
        Log.i(TAG, "NDK encoder=$name")
    }

    override fun close() = files.close()
}

internal class RenderOutcome(
    val evidence: JsonObject,
    val ledger: JsonElement,
    val held: JsonObject?,
    val zeroCopyFallback: Boolean,
)

internal class NativeExport(
    private val context: Context,
    private val project: Project,
    private val preset: ExportPreset,
    private val size: OutputSize,
    private val delivery: DeliveryTarget?,
    private val frameOriginUs: Long,
) {
    suspend fun render(
        range: ExportRange,
        target: File,
        video: JsonObject?,
        ledger: JsonElement?,
        onProgress: (Float) -> Unit,
    ): RenderOutcome = withContext(Dispatchers.IO) {
        val part = target.tempSibling()
        val request = buildJsonObject {
            putProject(project)
            putPreset(preset)
            put("path", part.path)
            put("frameOriginUs", frameOriginUs)
            put("range", CoreJson.format.encodeToJsonElement(ExportRange.serializer(), range))
            put("size", CoreJson.format.encodeToJsonElement(OutputSize.serializer(), size))
            put("video", video ?: JsonNull)
            put("target", delivery?.wire ?: JsonNull)
            put("ledger", ledger ?: JsonNull)
        }
        val (reply, encoder) = try {
            ExportCallbacks(context, currentCoroutineContext().job, onProgress).use { callbacks ->
                CoreJson.unwrap(ExportCore.renderPart(request.toString(), callbacks)).jsonObject to callbacks.encoderName
            }
        } finally {
            currentCoroutineContext().ensureActive()
        }
        val held = reply["held"]?.takeUnless { it is JsonNull }?.jsonObject
        held?.get("diagnostic")?.jsonPrimitive?.content?.let { Log.w(TAG, "Native render held: $it") }
        if (held == null) target.publishFrom(part) else part.delete()
        RenderOutcome(
            evidence = buildJsonObject {
                put("videoEncoder", encoder)
                put("requestedEncoder", video?.get("name")?.jsonPrimitive?.content)
                put("requestedInputFormat", video?.get("format") ?: JsonNull)
                put("luminance", reply["luminance"] ?: JsonNull)
                put("frameEvidence", reply["frameEvidence"] ?: JsonNull)
                put("firstFrameEvidence", reply["firstFrameEvidence"] ?: JsonNull)
            },
            ledger = reply.getValue("ledger"),
            held = held,
            zeroCopyFallback = reply["zeroCopyFallback"]?.jsonPrimitive?.booleanOrNull == true,
        )
    }
}

internal suspend fun assembleNative(
    workspace: ExportWorkspace,
    spans: List<ChunkSpan>,
    audio: File?,
    originUs: Long,
    delivery: DeliveryTarget,
    route: String,
): File = withContext(Dispatchers.IO) {
    val part = workspace.assembled.tempSibling()
    val request = buildJsonObject {
        put("output", part.path)
        put("target", delivery.wire)
        put("route", route)
        put("manifest", workspace.manifest.path)
        putJsonArray("video") {
            spans.forEach { span ->
                addJsonObject {
                    put("path", workspace.chunk(span.index).path)
                    put("offsetUs", span.startUs - originUs)
                    put("luminance", chunkLuminance(workspace, span.index))
                    put("range", CoreJson.format.encodeToJsonElement(ExportRange.serializer(), ExportRange(span.startUs, span.endUs)))
                }
            }
        }
        audio?.let {
            putJsonObject("audio") {
                put("path", it.path)
                put("offsetUs", 0L)
            }
        }
    }
    ExportCore.assemble(request.toString())
    currentCoroutineContext().ensureActive()
    workspace.assembled.publishFrom(part)
    workspace.assembled
}

private fun chunkLuminance(workspace: ExportWorkspace, index: Int): JsonElement {
    val evidence = workspace.chunkEvidence(index)
    if (!evidence.isFile) return JsonNull
    val encoder = CoreJson.format.parseToJsonElement(evidence.readText()).jsonObject["encoder"] as? JsonObject
    return encoder?.get("luminance") ?: JsonNull
}

private const val TAG = "NativeExport"
