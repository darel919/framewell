package app.framewell.editor

import android.content.Context
import app.framewell.R
import app.framewell.engine.Command
import app.framewell.engine.CoreJson
import app.framewell.model.Media
import app.framewell.model.NewVisualClipSize
import app.framewell.model.Project
import app.framewell.model.TrackKind
import java.util.UUID
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

internal const val STILL_DURATION_US = 5_000_000L

enum class PlaceMode { Insert, Overwrite }

data class SourceEdit(
    val media: Media,
    val sourceInUs: Long,
    val durationUs: Long,
    val atUs: Long,
    val mode: PlaceMode,
)

fun sourceEditCommands(context: Context, project: Project, selectedTrackId: String?, edit: SourceEdit): List<Command> {
    val reply = interactionCall("sourcePlacement", project) {
        put("media", CoreJson.format.encodeToJsonElement(Media.serializer(), edit.media))
        put("selectedTrackId", selectedTrackId)
        put("sourceInUs", edit.sourceInUs)
        put("durationUs", edit.durationUs)
        put("atUs", edit.atUs)
        put("mode", edit.mode.name)
        put(
            "appDefaultSize",
            CoreJson.format.encodeToJsonElement(
                NewVisualClipSize.serializer(),
                NewVisualClipSizePreferences(context).size,
            ),
        )
        put("linkId", UUID.randomUUID().toString())
        put("newVideoTrackId", UUID.randomUUID().toString())
        put("newAudioTrackId", UUID.randomUUID().toString())
    }.jsonObject
    val created = CoreJson.format.decodeFromJsonElement(ListSerializer(NewTrack.serializer()), reply.getValue("newTracks"))
    return created.map { addTrackCommand(context, it) } + reply.getValue("commands").commandList()
}

internal fun addTrackCommand(context: Context, track: NewTrack): Command.AddTrack {
    val label = if (track.kind == TrackKind.video) R.string.timeline_track_video else R.string.timeline_track_audio
    return Command.AddTrack(track.kind, context.getString(label, track.number), track.id)
}
