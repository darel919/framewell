package app.framewell.device.benchmark

import android.app.Service
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.os.Bundle
import android.os.Handler
import android.os.HandlerThread
import android.os.IBinder
import android.os.Looper
import android.os.Message
import android.os.Messenger
import android.util.Log
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.File
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

class RendererProbeService : Service() {
    private val worker = HandlerThread("RendererProbe")

    override fun onCreate() {
        super.onCreate()
        worker.start()
    }

    override fun onBind(intent: Intent): IBinder = Messenger(
        Handler(worker.looper) { message ->
            val report = runCatching { runStep(requireNotNull(message.data.getString(STEP))) }
                .onFailure { Log.e(TAG, "Renderer probe failed", it) }
                .getOrElse { transportFailure() }
            val reply = Message.obtain().apply {
                data = Bundle().apply { putString(REPORT, report.toString()) }
            }
            runCatching { message.replyTo.send(reply) }
            true
        },
    ).binder

    private fun runStep(step: String): JsonElement =
        requireNotNull(resources.openRawResourceFd(R.raw.renderer_probe)).use { clip ->
            val result = askCore("render", "runProbe") {
                put("step", step)
                put("fd", clip.parcelFileDescriptor.fd)
                put("offset", clip.startOffset)
                put("length", clip.length)
            }.jsonObject
            val report = result.getValue("report").jsonObject
            if (result.getValue("measureFillRate").jsonPrimitive.boolean) {
                val speed = runCatching { GlFillRate.measure() }.getOrNull()
                buildJsonObject {
                    report.forEach { (key, value) -> put(key, value) }
                    put("fillRateMpxPerSec", speed)
                }
            } else report
        }

    override fun onDestroy() {
        worker.quitSafely()
        super.onDestroy()
    }
}

internal object RendererProbes {
    private val ready = CompletableDeferred<Unit>()

    suspend fun await() = ready.await()

    suspend fun start(context: Context) {
        try {
            val identity = BuildIdentity.of(context)
            val path = File(context.noBackupFilesDir, "renderer-probe.json").path
            var reply: JsonElement = JsonNull
            while (true) {
                val step = askCore("render", "advanceProbe") {
                    put("path", path)
                    put("build", CoreJson.format.encodeToJsonElement(BuildIdentity.serializer(), identity))
                    put("reply", reply)
                }
                if (step == JsonNull) return
                val name = step.jsonPrimitive.content
                reply = ProbeConnection(name).execute(context)
                Log.i(TAG, "$name $reply")
            }
        } catch (failure: Exception) {
            Log.e(TAG, "Could not complete renderer discovery", failure)
        } finally {
            ready.complete(Unit)
        }
    }
}

private class ProbeConnection(private val step: String) : ServiceConnection {
    private val answer = CompletableDeferred<JsonElement>()
    private val reply = Messenger(
        Handler(Looper.getMainLooper()) { message ->
            val json = message.data.getString(REPORT)
            answer.complete(json?.let { CoreJson.format.parseToJsonElement(it) } ?: transportFailure())
            true
        },
    )

    suspend fun execute(context: Context): JsonElement {
        val intent = Intent(context, RendererProbeService::class.java)
        val bound = runCatching {
            context.bindIsolatedService(intent, Context.BIND_AUTO_CREATE, step, context.mainExecutor, this)
        }.getOrDefault(false)
        if (!bound) return transportFailure()
        return try {
            withTimeoutOrNull(30_000L) { answer.await() } ?: transportFailure()
        } finally {
            context.unbindService(this)
        }
    }

    override fun onServiceConnected(name: ComponentName, service: IBinder) {
        if (answer.isCompleted) return
        val request = Message.obtain().apply {
            data = Bundle().apply { putString(STEP, step) }
            replyTo = reply
        }
        runCatching { Messenger(service).send(request) }
            .onFailure { answer.complete(transportFailure()) }
    }

    override fun onServiceDisconnected(name: ComponentName) {
        answer.complete(transportFailure())
    }

    override fun onBindingDied(name: ComponentName) {
        answer.complete(transportFailure())
    }

    override fun onNullBinding(name: ComponentName) {
        answer.complete(transportFailure())
    }
}

private fun transportFailure() = buildJsonObject { put("failure", "crashed") }

private const val TAG = "RendererProbe"
private const val STEP = "step"
private const val REPORT = "report"
