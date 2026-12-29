package app.framewell.editor

import android.app.Application
import android.content.Context
import app.framewell.R
import app.framewell.engine.Command
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.NewVisualClipSize
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind
import java.util.UUID
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal sealed interface InsertPlan {
    data object MissingMedia : InsertPlan
    data class NoFreeTrack(val kind: TrackKind) : InsertPlan
    data class Ready(val command: Command) : InsertPlan
}

internal fun EditorViewModel.insertIntoTimeline(mediaId: String, sourceInUs: Long = 0, durationUs: Long? = null) =
    guarded(R.string.editor_add_clip_failed) {
        val view = state.value.view
        val context = getApplication<Application>()
        when (val plan = insertPlan(context, view, state.value.selectedTrackId, mediaId, sourceInUs, durationUs)) {
            InsertPlan.MissingMedia -> Unit
            is InsertPlan.NoFreeTrack -> post(
                UserMessage.Blocker(
                    context.getString(R.string.editor_no_free_track_title),
                    context.getString(plan.kind.freeTrackHint()),
                ),
            )
            is InsertPlan.Ready -> session?.apply(view.sequenceId, plan.command)
        }
    }

internal fun EditorViewModel.insertOverlay(clip: Clip) = guarded(R.string.editor_add_clip_failed) {
    val sequenceId = state.value.view.sequenceId
    val track = overlayTrack(state.value.view, clip, state.value.selectedTrackId)
        ?: addTrack(sequenceId, TrackKind.video, R.string.timeline_track_video)
    val identified = clip.copy(id = UUID.randomUUID().toString())
    session?.apply(sequenceId, Command.AddClip(track.id, identified))
    selectClip(identified.id)
    selectTrack(track.id)
}

private suspend fun EditorViewModel.addTrack(sequenceId: String, kind: TrackKind, nameRes: Int): Track {
    val command = newTrackCommand(kind, nameRes)
    session?.apply(sequenceId, command)
    return state.mapNotNull { next -> next.view.sequences.firstOrNull { it.id == sequenceId }?.tracks?.firstOrNull { it.id == command.id } }.first()
}

private fun EditorViewModel.newTrackCommand(kind: TrackKind, nameRes: Int): Command.AddTrack {
    val number = nextTrackNumber(state.value.view, kind)
    val name = getApplication<Application>().getString(nameRes, number)
    return Command.AddTrack(kind, name, UUID.randomUUID().toString())
}

private fun insertPlan(
    context: Context,
    project: Project,
    selectedTrackId: String?,
    mediaId: String,
    sourceInUs: Long,
    durationUs: Long?,
): InsertPlan {
    val reply = askCore("interaction", "insertIntoTimeline") {
        put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
        put("mediaId", mediaId)
        put("selectedTrackId", selectedTrackId)
        put("sourceInUs", sourceInUs)
        put("durationUs", durationUs?.let { JsonPrimitive(it) } ?: JsonNull)
        put(
            "appDefaultSize",
            CoreJson.format.encodeToJsonElement(
                NewVisualClipSize.serializer(),
                NewVisualClipSizePreferences(context).size,
            ),
        )
        put("linkId", UUID.randomUUID().toString())
        put("newAudioTrackId", UUID.randomUUID().toString())
    }.jsonObject
    return when (reply.getValue("status").jsonPrimitive.content) {
        "missingMedia" -> InsertPlan.MissingMedia
        "noFreeTrack" -> InsertPlan.NoFreeTrack(CoreJson.format.decodeFromJsonElement(TrackKind.serializer(), reply.getValue("kind")))
        else -> InsertPlan.Ready(readyCommand(context, reply))
    }
}

private fun readyCommand(context: Context, reply: JsonObject): Command {
    val created = CoreJson.format.decodeFromJsonElement(ListSerializer(NewTrack.serializer()), reply.getValue("newTracks"))
    val commands = created.map { addTrackCommand(context, it) } + reply.getValue("commands").commandList()
    return commands.singleOrNull() ?: Command.Batch(commands)
}
