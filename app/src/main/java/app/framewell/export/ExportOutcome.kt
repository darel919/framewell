package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.put

@Serializable
internal enum class ExportKind {
    @SerialName("idle") Idle,
    @SerialName("running") Running,
    @SerialName("paused") Paused,
    @SerialName("blocked") Blocked,
    @SerialName("failed") Failed,
    @SerialName("done") Done,
}

@Serializable
internal data class Settlement(val keepsJob: Boolean, val discardsOutput: Boolean)

@Serializable
internal enum class LaunchStep {
    @SerialName("resume") Resume,
    @SerialName("pauseAfterCrash") PauseAfterCrash,
    @SerialName("ignore") Ignore,
}

internal fun settlementOf(state: ExportState): Settlement = CoreJson.format.decodeFromJsonElement(
    Settlement.serializer(),
    askCore("export", "settleOutcome") {
        put("kind", CoreJson.format.encodeToJsonElement(ExportKind.serializer(), kindOf(state)))
    },
)

internal fun launchStepOf(crashed: Boolean, busy: Boolean, hasPending: Boolean): LaunchStep =
    CoreJson.format.decodeFromJsonElement(
        LaunchStep.serializer(),
        askCore("export", "launchStep") {
            put("crashed", crashed)
            put("busy", busy)
            put("hasPending", hasPending)
        },
    )

private fun kindOf(state: ExportState): ExportKind = when (state) {
    ExportState.Idle -> ExportKind.Idle
    is ExportState.Running -> ExportKind.Running
    is ExportState.Paused -> ExportKind.Paused
    is ExportState.Blocked -> ExportKind.Blocked
    is ExportState.Failed -> ExportKind.Failed
    is ExportState.Done -> ExportKind.Done
}

@Serializable
internal data class CancelPlan(val discardsOutput: Boolean, val deletesWorkspace: Boolean)

@Serializable
internal data class ResumePlan(val software: Boolean, val clearsFailure: Boolean)

internal fun cancelPlanOf(hasJob: Boolean, unpublishedOutput: Boolean): CancelPlan = CoreJson.format.decodeFromJsonElement(
    CancelPlan.serializer(),
    askCore("export", "queueCancel") {
        put("hasJob", hasJob)
        put("unpublishedOutput", unpublishedOutput)
    },
)

internal fun resumePlanOf(failed: Boolean, software: Boolean, softwareRequested: Boolean): ResumePlan =
    CoreJson.format.decodeFromJsonElement(
        ResumePlan.serializer(),
        askCore("export", "queueResume") {
            put("failed", failed)
            put("software", software)
            put("softwareRequested", softwareRequested)
        },
    )
