package app.framewell.media.source

import android.content.Context
import android.net.Uri
import app.framewell.engine.CoreJson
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
    val video: VideoTrackFacts?,
)

internal fun probeAudioVisual(context: Context, uri: Uri): ProbedMedia? =
    try {
        MediaFile.open(context, uri).use { file ->
            val probe = CoreJson.format.decodeFromJsonElement(
                AudioVisualProbe.serializer().nullable,
                CoreJson.unwrap(NativeMedia.probe(file.fd, file.offset, file.length)),
            )
            probe?.let {
                ProbedMedia(
                    kind = it.kind,
                    durationUs = it.durationUs,
                    width = it.width,
                    height = it.height,
                    hasAudio = it.hasAudio,
                    frameRate = it.frameRate,
                    videoFacts = it.video,
                    colourEvidence = it.video?.let { video -> probeSourceColour(file, video.mime) },
                )
            }
        }
    } catch (error: Exception) {
        null
    }
