package app.framewell.playback

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import app.framewell.model.Renderer
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Serializable
internal data class EngineSituation(
    val layered: Boolean,
    val decoderAffected: Boolean,
    val fallbackActive: Boolean,
    val failedLayered: Boolean,
    val projectChanged: Boolean,
    val engineSupports: Boolean,
)

@Serializable
internal enum class EngineStep {
    @SerialName("fallbackLayered") FallbackLayered,
    @SerialName("replaceComposition") ReplaceComposition,
    @SerialName("keep") Keep,
}

@Serializable
internal data class StallStep(val sinceMs: Long? = null, val stalled: Boolean = false)

internal fun engineStep(situation: EngineSituation): EngineStep = CoreJson.format.decodeFromJsonElement(
    EngineStep.serializer(),
    askCore("playback", "engineStep") {
        put("situation", CoreJson.format.encodeToJsonElement(EngineSituation.serializer(), situation))
    },
)

internal fun stallStep(waiting: Boolean, sinceMs: Long?, nowMs: Long): StallStep = CoreJson.format.decodeFromJsonElement(
    StallStep.serializer(),
    askCore("playback", "stallStep") {
        put("waiting", waiting)
        put("sinceMs", sinceMs)
        put("nowMs", nowMs)
    },
)

internal fun isAtEnd(positionMs: Long, durationMs: Long?): Boolean = askCore("playback", "isAtEnd") {
    put("positionMs", positionMs)
    put("durationMs", durationMs)
}.jsonPrimitive.boolean

internal fun engineMixesAudio(project: Project): Boolean = askCore("playback", "engineMixesAudio") {
    put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
}.jsonPrimitive.boolean

internal fun pausesOnFocusChange(change: Int): Boolean = askCore("playback", "pausesOnFocusChange") {
    put("change", change)
}.jsonPrimitive.boolean

@Serializable
internal data class EffectiveRenderer(val renderer: Renderer, val reason: String? = null, val fallback: String? = null)

@Serializable
internal data class RendererChoice(val renderer: Renderer, val available: Boolean, val reason: String? = null)

@Serializable
private data class RendererFailureOffer(val offersSwitch: Boolean)

internal fun effectiveRenderer(
    requested: Renderer,
    nativeVideo: Boolean? = null,
    project: Project? = null,
): EffectiveRenderer = CoreJson.format.decodeFromJsonElement(
    EffectiveRenderer.serializer(),
    askCore("render", "rendererEffective") {
        put("nativeVideo", nativeVideo)
        if (project != null) {
            put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        }
        put("renderer", CoreJson.format.encodeToJsonElement(Renderer.serializer(), requested))
    },
)

internal fun rendererChoices(): List<RendererChoice> = CoreJson.format.decodeFromJsonElement(
    ListSerializer(RendererChoice.serializer()),
    askCore("render", "rendererChoices") {},
)

internal fun rendererFailureOffersSwitch(failed: Renderer): Boolean = CoreJson.format.decodeFromJsonElement(
    RendererFailureOffer.serializer(),
    askCore("render", "rendererFailure") {
        put("renderer", CoreJson.format.encodeToJsonElement(Renderer.serializer(), failed))
    },
).offersSwitch

@Serializable
internal data class ReferenceSpan(val startUs: Long, val endUs: Long)

internal fun loadReferenceSpans(project: Project): List<ReferenceSpan> = CoreJson.format.decodeFromJsonElement(
    ListSerializer(ReferenceSpan.serializer()),
    askCore("reference", "referenceRouteSpans") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
    },
)

internal fun referenceRouteProject(project: Project): Project = CoreJson.format.decodeFromJsonElement(
    Project.serializer(),
    askCore("reference", "referenceRouteProject") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
    },
)

internal fun List<ReferenceSpan>.coversUs(positionUs: Long): Boolean =
    any { positionUs >= it.startUs && positionUs < it.endUs }
