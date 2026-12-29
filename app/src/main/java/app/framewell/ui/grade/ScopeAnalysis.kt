package app.framewell.ui.grade

import app.framewell.device.BackgroundWork
import android.content.Context
import android.util.Log
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.model.Renderer
import app.framewell.playback.PreviewFiles
import app.framewell.render.scopes.ScopeAnalyzer
import app.framewell.render.scopes.Scopes
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal class ScopeAnalysis(private val context: Context) {
    private val files = PreviewFiles(context)
    private val sources = NativeCore.openSources()
    private val sourceLock = Mutex()

    suspend fun outcomeFor(request: ScopeRequest): ScopeOutcome = try {
        BackgroundWork.checkpoint(context)
        withContext(Dispatchers.Default) { measure(request) }
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        Log.w(TAG, "Scope analysis failed", error)
        ScopeOutcome.Failed
    }

    suspend fun isStillCurrent(latest: ScopeRequest, identity: String): Boolean = try {
        withContext(Dispatchers.Default) {
            val projectJson = CoreJson.format.encodeToJsonElement(Project.serializer(), latest.project)
            routeFor(latest, projectJson, identity).isCurrent
        }
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        Log.w(TAG, "Scope response check failed", error)
        false
    }

    suspend fun close() {
        withContext(Dispatchers.IO + NonCancellable) {
            sourceLock.withLock {
                NativeCore.closeSources(sources)
                files.close()
            }
        }
    }

    private suspend fun measure(request: ScopeRequest): ScopeOutcome {
        val projectJson = CoreJson.format.encodeToJsonElement(Project.serializer(), request.project)
        val route = routeFor(request, projectJson, responseIdentity = null)
        if (!route.analyzable) return ScopeOutcome.Unavailable(route)
        val scopes = try {
            scopesFor(request, projectJson.toString())
        } catch (error: Exception) {
            if (error.message?.contains(VULKAN_SCOPE_UNAVAILABLE) != true) throw error
            Log.w(TAG, "Vulkan Program scope is unavailable", error)
            return ScopeOutcome.Unavailable(
                route.copy(status = "unavailable", reason = VULKAN_SCOPE_REASON),
            )
        } ?: return ScopeOutcome.Failed
        return ScopeOutcome.Ready(route, scopes, ScopeImages.render(scopes))
    }

    private fun routeFor(request: ScopeRequest, projectJson: JsonElement, responseIdentity: String?): ScopeRoute =
        CoreJson.format.decodeFromJsonElement(
            ScopeRoute.serializer(),
            askCore("render", "scopeRoute") {
                put("project", projectJson)
                put("tap", request.tap.wire)
                put("clipId", request.clipId)
                put("timeUs", request.timeUs)
                put("cadence", request.cadence)
                put("previewDegraded", request.previewDegraded)
                put("plan", planJson(request))
                responseIdentity?.let { put("responseIdentity", it) }
            },
        )

    private suspend fun scopesFor(request: ScopeRequest, projectJson: String): Scopes? =
        sourceLock.withLock {
            val settings = request.renderSettings
            ScopeAnalyzer.analyzeTap(
                projectJson,
                request.timeUs,
                request.tap.wire,
                request.clipId,
                settings?.heightLimit ?: if (settings == null) 540 else -1,
                settings?.useProxies ?: false,
                settings?.effects ?: true,
                settings?.nativePreview ?: false,
                settings?.zeroCopy ?: false,
                CoreJson.format.encodeToString(Renderer.serializer(), settings?.renderer ?: Renderer.auto),
                request.proxyRevision,
                sources,
                files,
            )
        }

    private fun planJson(request: ScopeRequest) = buildJsonObject {
        val settings = request.renderSettings
        put("exactPreview", true)
        if (settings == null) put("heightLimit", 540) else {
            if (settings.heightLimit == null) put("heightLimit", JsonNull)
            else put("heightLimit", settings.heightLimit)
        }
        put("useProxies", settings?.useProxies ?: false)
        put("effects", settings?.effects ?: true)
        put("nativePreview", settings?.nativePreview ?: false)
        put("zeroCopy", settings?.zeroCopy ?: false)
        put(
            "renderer",
            CoreJson.format.encodeToJsonElement(
                Renderer.serializer(),
                settings?.renderer ?: Renderer.auto,
            ),
        )
        put("proxyRevision", request.proxyRevision)
    }

    private companion object {
        const val TAG = "ScopeAnalysis"
        const val VULKAN_SCOPE_UNAVAILABLE = "scope.unavailable:vulkanProgramReadback"
        const val VULKAN_SCOPE_REASON = "vulkanProgramReadback"
    }
}
