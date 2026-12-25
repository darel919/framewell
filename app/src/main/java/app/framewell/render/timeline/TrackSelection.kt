package app.framewell.render.timeline

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.model.Track
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal object TrackSelection {
    @Volatile
    private var lastStates: Pair<Project, Map<String, TrackState>>? = null

    fun visibleVideo(project: Project): List<Track> = tracksOf(project, "visibleVideo")

    fun pictureTracks(project: Project): List<Track> = tracksOf(project, "pictureTracks")

    fun textTracks(project: Project): List<Track> = tracksOf(project, "textTracks")

    fun audibleAudio(project: Project): List<Track> = tracksOf(project, "audibleAudio")

    fun soundingVideo(project: Project): List<Track> = tracksOf(project, "soundingVideo")

    fun hasSound(project: Project, track: Track): Boolean = stateOf(project, track).hasSound

    fun isInactive(project: Project, track: Track): Boolean = stateOf(project, track).isInactive

    fun isSilenced(project: Project, track: Track): Boolean = stateOf(project, track).isSilenced

    fun playsSound(clip: Clip, media: Media?): Boolean = askCore("reference", "playsSound") {
        put("clip", modelJson(Clip.serializer(), clip))
        media?.let { put("media", modelJson(Media.serializer(), it)) }
    }.jsonPrimitive.boolean

    private fun tracksOf(project: Project, list: String): List<Track> {
        val tracks = project.tracks
        val indexes = timelineCall("trackList", project) { put("list", list) }.jsonArray
        return indexes.map { tracks[it.jsonPrimitive.int] }
    }

    private fun stateOf(project: Project, track: Track): TrackState {
        val cached = lastStates?.takeIf { it.first === project }
        val states = cached?.second ?: readStates(project).also { lastStates = project to it }
        return states.getValue(track.id)
    }

    private fun readStates(project: Project): Map<String, TrackState> = CoreJson.format
        .decodeFromJsonElement(ListSerializer(TrackState.serializer()), timelineCall("trackStates", project))
        .associateBy { it.trackId }
}

@Serializable
private data class TrackState(
    val trackId: String,
    val hasSound: Boolean,
    val isInactive: Boolean,
    val isSilenced: Boolean,
)
