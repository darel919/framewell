package app.framewell.export

import android.media.MediaMuxer
import android.media.MediaFormat
import app.framewell.media.publishFrom
import app.framewell.media.tempSibling
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal object FinalMuxer {
    private const val VIDEO_PREFIX = "video/"
    private const val AUDIO_PREFIX = "audio/"

    suspend fun assemble(
        workspace: ExportWorkspace,
        spans: List<ChunkSpan>,
        audio: File?,
        originUs: Long,
        target: DeliveryTarget,
    ): File =
        withContext(Dispatchers.IO) {
            val part = workspace.assembled.tempSibling()
            part.delete()
            val videoSegments = spans.map { span -> MediaSegment(workspace.chunk(span.index), span.startUs - originUs) }
            mux(videoSegments, audio?.let { MediaSegment(it, 0L) }, part, target)
            workspace.assembled.publishFrom(part)
            workspace.assembled
        }

    private fun mux(videoSegments: List<MediaSegment>, audio: MediaSegment?, output: File, target: DeliveryTarget) {
        val video = SegmentedTrack(videoSegments, VIDEO_PREFIX)
        val videoFormat = checkNotNull(video.format()) { "Rendered video has no video track" }
        check(videoFormat.getString(MediaFormat.KEY_MIME) == target.mime) { "Mux video codec differs from the delivery target." }
        val audioTrack = audio?.let { SegmentedTrack(listOf(it), AUDIO_PREFIX) }
        val audioFormat = audioTrack?.format()
        val muxer = MediaMuxer(output.path, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4)
        try {
            val lanes = buildList<Lane> {
                add(Lane(video, muxer.addTrack(videoFormat)))
                if (audioTrack != null && audioFormat != null) add(Lane(audioTrack, muxer.addTrack(audioFormat)))
            }
            muxer.start()
            interleave(muxer, lanes)
            muxer.stop()
        } finally {
            muxer.release()
        }
    }

    private fun interleave(muxer: MediaMuxer, lanes: List<Lane>) {
        while (true) {
            val next = lanes
                .mapNotNull { lane -> lane.track.current()?.let { cursor -> lane to cursor } }
                .minByOrNull { (_, cursor) -> cursor.timeUs() } ?: return
            next.second.writeTo(muxer, next.first.muxTrack)
        }
    }

    private class Lane(val track: SegmentedTrack, val muxTrack: Int)
}
