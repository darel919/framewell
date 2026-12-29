package app.framewell.media.source

import android.content.Context
import android.net.Uri
import app.framewell.engine.CoreJson
import app.framewell.media.ImportException
import app.framewell.media.MediaFile
import app.framewell.media.NativeMedia
import app.framewell.model.MediaKind
import app.framewell.model.Rate
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.nullable

@Serializable
private data class AudioVisualProbe(
    val kind: MediaKind,
    val durationUs: Long,
    val width: Int,
    val height: Int,
    val hasAudio: Boolean,
    val frameRate: Rate?,
    val selectedVideoTrackIndex: Int?,
    val video: VideoTrackFacts?,
)

internal fun probeAudioVisual(
    context: Context,
    uri: Uri,
    selectedTrackIndex: Int? = null,
): ProbedMedia? =
    try {
        MediaFile.open(context, uri).use { file ->
            val tracks = sourceVideoTracks(file)
            if (selectedTrackIndex != null && tracks.none { it.index == selectedTrackIndex }) {
                throw ImportException("The selected video track is no longer available.")
            }
            val probe = CoreJson.format.decodeFromJsonElement(
                AudioVisualProbe.serializer().nullable,
                CoreJson.unwrap(NativeMedia.probe(file.fd, file.offset, file.length, selectedTrackIndex ?: -1)),
            )
            probe?.let {
                val selected = it.selectedVideoTrackIndex?.let { index ->
                    tracks.firstOrNull { track -> track.index == index }
                        ?: throw ImportException("The selected video track is no longer available.")
                }
                if (selectedTrackIndex != null && selected?.index != selectedTrackIndex) {
                    throw ImportException("The selected video track could not be inspected.")
                }
                val probedTracks = if (selected == null) {
                    tracks
                } else {
                    tracks.map { track ->
                        if (track.index == selected.index) {
                            track.copy(rotation = it.video?.rotation ?: track.rotation)
                        } else {
                            track
                        }
                    }
                }
                ProbedMedia(
                    kind = it.kind,
                    durationUs = it.durationUs,
                    width = it.width,
                    height = it.height,
                    hasAudio = it.hasAudio,
                    frameRate = it.frameRate,
                    videoFacts = it.video,
                    colourEvidence = selected?.let { track -> probeSourceColour(file, track) },
                    videoTracks = probedTracks,
                    selectedVideoTrackIndex = selected?.index,
                )
            }
        }
    } catch (error: Exception) {
        null
    }
