package app.framewell.export

import android.content.Context
import android.net.Uri
import android.os.SystemClock
import android.util.Log
import androidx.annotation.Keep
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.media.MediaFile
import app.framewell.media.publishFrom
import app.framewell.media.tempSibling
import app.framewell.model.Project
import app.framewell.model.Renderer
import java.io.Closeable
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.job
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.add
import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.putJsonObject

@Serializable
internal data class RenderRoute(
    val renderer: Renderer,
    val unavailable: Boolean,
    val checkpoint: String,
    val video: JsonObject?,
    val nativeAudio: Boolean,
    val compatibility: String?,
)

internal fun renderRoute(project: Project, preset: ExportPreset, job: PendingExport, size: OutputSize?): RenderRoute {
    val reply = askCore("export", "renderRoute") {
        putProject(project)
        put("hdr", preset.hdr)
        put("software", job.software)
        put("audioOnly", job.audioOnly)
        putJsonArray("encoders") {
            size?.let { output ->
                EncoderCatalog.matching(preset, output).forEach { encoder ->
                    addJsonObject {
                        put("name", encoder.name)
                        putJsonArray("formats") {
                            encoder.getCapabilitiesForType(preset.videoMime).colorFormats.forEach { add(it) }
                        }
                    }
                }
            }
        }
    }
    return CoreJson.format.decodeFromJsonElement(RenderRoute.serializer(), reply).also { route ->
        route.compatibility?.let { Log.i(TAG, "Using Media3 for $it") }
    }
}

@Keep
internal class ExportCallbacks(
    private val context: Context,
    private val job: Job,
    private val report: (Float) -> Unit,
) : Closeable {
    private var source: MediaFile? = null
    private var lastUpdate = 0L

    fun open(uri: String): LongArray = runCatching {
        close()
        val file = MediaFile.open(context, Uri.parse(uri)).also { source = it }
        longArrayOf(file.fd.toLong(), file.offset, file.length)
    }.getOrElse { failure ->
        Log.w(TAG, "Cannot open an export source", failure)
        longArrayOf(-1L, 0L, 0L)
    }

    fun progress(fraction: Float): Boolean {
        val now = SystemClock.elapsedRealtime()
        if (job.isActive && now - lastUpdate >= 250L) {
            report(fraction)
            lastUpdate = now
        }
        return job.isActive
    }

    fun encoder(name: String) {
        Log.i(TAG, "NDK encoder=$name")
    }

    override fun close() {
        source?.close()
        source = null
    }
}

internal class NativeExport(
    private val context: Context,
    private val project: Project,
    private val preset: ExportPreset,
    private val size: OutputSize,
) {
    suspend fun render(
        range: ExportRange,
        target: File,
        video: JsonObject?,
        onProgress: (Float) -> Unit,
    ) = withContext(Dispatchers.IO) {
        val part = target.tempSibling()
        val request = buildJsonObject {
            putProject(project)
            putPreset(preset)
            put("path", part.path)
            put("range", CoreJson.format.encodeToJsonElement(ExportRange.serializer(), range))
            put("size", CoreJson.format.encodeToJsonElement(OutputSize.serializer(), size))
            put("video", video ?: JsonNull)
        }
        try {
            ExportCallbacks(context, currentCoroutineContext().job, onProgress).use {
                ExportCore.renderPart(request.toString(), it)
            }
        } finally {
            currentCoroutineContext().ensureActive()
        }
        if (video != null) requireEveryFrame(part, expectedFrames(range.durationUs, preset.frameRate))
        target.publishFrom(part)
    }
}

internal suspend fun assembleNative(
    workspace: ExportWorkspace,
    spans: List<ChunkSpan>,
    audio: File?,
    originUs: Long,
): File = withContext(Dispatchers.IO) {
    val part = workspace.assembled.tempSibling()
    val request = buildJsonObject {
        put("output", part.path)
        put("manifest", workspace.manifest.path)
        putJsonArray("video") {
            spans.forEach { span ->
                addJsonObject {
                    put("path", workspace.chunk(span.index).path)
                    put("offsetUs", span.startUs - originUs)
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

private const val TAG = "NativeExport"
