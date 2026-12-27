package app.framewell.ui.grade

import app.framewell.device.BackgroundWork
import android.content.Context
import android.util.Log
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.playback.PreviewFiles
import app.framewell.playback.locationUri
import app.framewell.render.scopes.ScopeAnalyzer
import app.framewell.render.scopes.Scopes
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.put

internal class ScopeAnalysis(private val context: Context) {
    private val files = PreviewFiles(context)
    private val sources = NativeCore.openSources()
    private val sourceLock = Any()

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

    fun close() {
        Thread {
            synchronized(sourceLock) {
                NativeCore.closeSources(sources)
                files.close()
            }
        }.start()
    }

    private fun measure(request: ScopeRequest): ScopeOutcome {
        val projectJson = CoreJson.format.encodeToJsonElement(Project.serializer(), request.project)
        val route = routeFor(request, projectJson, responseIdentity = null)
        if (!route.analyzable) return ScopeOutcome.Unavailable(route)
        val scopes = scopesFor(request, route, projectJson.toString()) ?: return ScopeOutcome.Failed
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
                responseIdentity?.let { put("responseIdentity", it) }
            },
        )

    private fun scopesFor(request: ScopeRequest, route: ScopeRoute, projectJson: String): Scopes? {
        val location = route.location
        if (location != null) {
            return ScopeAnalyzer.analyzeHdrSource(context, locationUri(location), route.sourceUs ?: 0L)
        }
        return synchronized(sourceLock) {
            ScopeAnalyzer.analyzeTap(projectJson, request.timeUs, request.tap.wire, request.clipId, sources, files)
        }
    }

    private companion object {
        const val TAG = "ScopeAnalysis"
    }
}
