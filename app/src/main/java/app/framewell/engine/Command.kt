package app.framewell.engine

import app.framewell.model.Bin
import app.framewell.model.Clip
import app.framewell.model.ConformMode
import app.framewell.model.LutKind
import app.framewell.model.Marker
import app.framewell.model.Media
import app.framewell.model.Renderer
import app.framewell.model.SourceProfile
import app.framewell.model.Track
import app.framewell.model.TrackKind
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonClassDiscriminator

@Serializable
data class ClipMove(val clipId: String, val trackId: String, val startUs: Long)

@Serializable
data class ClipPlacement(val trackId: String, val clip: Clip)

@Serializable
enum class Edge { start, end }

@Serializable
enum class TrimMode { normal, ripple, roll }

@Serializable
enum class CorePreset { Linear, EaseIn, EaseOut, EaseInOut, Hold }

@OptIn(ExperimentalSerializationApi::class)
@Serializable
@JsonClassDiscriminator("op")
sealed interface ProjectCommand {
    @Serializable @SerialName("setProjectName") data class SetProjectName(val name: String) : ProjectCommand
    @Serializable @SerialName("setRenderer") data class SetRenderer(val renderer: Renderer) : ProjectCommand

    @Serializable @SerialName("addMedia") data class AddMedia(val media: Media) : ProjectCommand
    @Serializable @SerialName("updateMedia") data class UpdateMedia(val media: Media) : ProjectCommand
    @Serializable @SerialName("removeMedia") data class RemoveMedia(val mediaId: String) : ProjectCommand
    @Serializable @SerialName("addBin") data class AddBin(val bin: Bin) : ProjectCommand
    @Serializable @SerialName("updateBin") data class UpdateBin(val bin: Bin) : ProjectCommand
    @Serializable @SerialName("removeBin") data class RemoveBin(val binId: String) : ProjectCommand

    @Serializable @SerialName("addSequence")
    data class AddSequence(val name: String, val fpsNum: Int, val fpsDen: Int, val width: Int, val height: Int) : ProjectCommand
    @Serializable @SerialName("duplicateSequence") data class DuplicateSequence(val sequenceId: String, val name: String) : ProjectCommand
    @Serializable @SerialName("renameSequence") data class RenameSequence(val sequenceId: String, val name: String) : ProjectCommand
    @Serializable @SerialName("removeSequence") data class RemoveSequence(val sequenceId: String) : ProjectCommand
    @Serializable @SerialName("switchSequence") data class SwitchSequence(val sequenceId: String) : ProjectCommand
}

@OptIn(ExperimentalSerializationApi::class)
@Serializable
@JsonClassDiscriminator("op")
sealed interface Command {
    @Serializable @SerialName("setSequenceRate") data class SetSequenceRate(val fpsNum: Int, val fpsDen: Int) : Command
    @Serializable @SerialName("setSequenceRaster") data class SetSequenceRaster(val width: Int, val height: Int) : Command

    @Serializable @SerialName("addTrack") data class AddTrack(val kind: TrackKind, val name: String, val id: String = "") : Command
    @Serializable @SerialName("updateTrack") data class UpdateTrack(val track: Track) : Command
    @Serializable @SerialName("removeTrack") data class RemoveTrack(val trackId: String) : Command
    @Serializable @SerialName("addClip") data class AddClip(val trackId: String, val clip: Clip) : Command
    @Serializable @SerialName("batch") data class Batch(val commands: List<Command>) : Command
    @Serializable @SerialName("updateClip") data class UpdateClip(val clip: Clip) : Command
    @Serializable @SerialName("removeClip") data class RemoveClip(val clipId: String, val ripple: Boolean) : Command
    @Serializable @SerialName("moveClips") data class MoveClips(val moves: List<ClipMove>) : Command
    @Serializable @SerialName("split") data class Split(val clipId: String, val atUs: Long) : Command
    @Serializable @SerialName("insertClips") data class InsertClips(val atUs: Long, val placements: List<ClipPlacement>) : Command
    @Serializable @SerialName("overwriteClips") data class OverwriteClips(val atUs: Long, val placements: List<ClipPlacement>) : Command
    @Serializable @SerialName("slide") data class Slide(val clipId: String, val deltaUs: Long) : Command
    @Serializable @SerialName("trim") data class Trim(val clipId: String, val edge: Edge, val deltaUs: Long, val mode: TrimMode) : Command
    @Serializable @SerialName("moveClip") data class MoveClip(val clipId: String, val trackId: String, val startUs: Long) : Command
    @Serializable @SerialName("slip") data class Slip(val clipId: String, val deltaUs: Long) : Command
    @Serializable @SerialName("setSpeed") data class SetSpeed(val clipId: String, val speed: Float) : Command
    @Serializable @SerialName("setSpeedKey") data class SetSpeedKey(val clipId: String, val timelineUs: Long, val speed: Float, val preset: CorePreset) : Command
    @Serializable @SerialName("removeSpeedKey") data class RemoveSpeedKey(val clipId: String, val timelineUs: Long) : Command
    @Serializable @SerialName("clearSpeedKeys") data class ClearSpeedKeys(val clipId: String) : Command
    @Serializable @SerialName("setClipConform") data class SetClipConform(val clipId: String, val mode: ConformMode) : Command
    @Serializable @SerialName("setSourceProfile") data class SetSourceProfile(val clipId: String, val profile: SourceProfile) : Command
    @Serializable @SerialName("setLutKind") data class SetLutKind(val clipId: String, val kind: LutKind) : Command
    @Serializable @SerialName("addMarker") data class AddMarker(val marker: Marker) : Command
    @Serializable @SerialName("addMarkers") data class AddMarkers(val markers: List<Marker>) : Command
    @Serializable @SerialName("updateMarker") data class UpdateMarker(val marker: Marker) : Command
    @Serializable @SerialName("removeMarker") data class RemoveMarker(val markerId: String) : Command
}
