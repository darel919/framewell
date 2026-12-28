package app.framewell.render.timeline

import androidx.media3.common.C
import androidx.media3.transformer.EditedMediaItem
import androidx.media3.transformer.EditedMediaItemSequence
import app.framewell.model.Track
import app.framewell.render.visual.VisualEffectsFactory

internal class TailSequenceBuilder(
    private val items: MediaItemFactory,
    private val visuals: VisualEffectsFactory,
    private val exporting: Boolean,
) {
    fun build(track: Track, pieces: List<TailPiece>): EditedMediaItemSequence {
        val builder = EditedMediaItemSequence.Builder(setOf(C.TRACK_TYPE_VIDEO))
        for (piece in pieces) builder.addItem(itemFor(track, piece))
        return builder.build()
    }

    private fun itemFor(track: Track, piece: TailPiece): EditedMediaItem = when (piece) {
        is GapPiece -> items.transparentItem(piece.durationUs, emptyList())
        is FootagePiece -> items.videoItem(piece.segment, visuals.effectsFor(track, piece.segment), processors = null)
        is GeneratorPiece -> items.generatorItem(piece.segment, visuals.effectsFor(track, piece.segment))
        is HeldPiece -> heldItem(piece)
    }

    private fun heldItem(piece: HeldPiece): EditedMediaItem {
        val hdr = piece.sourcePrecision == PQ || piece.sourcePrecision == HLG
        if (piece.block != null || (exporting && !piece.media3Carries)) {
            throw HeldFrameUnavailable(hdr)
        }
        return items.transparentItem(piece.segment.durationUs, emptyList())
    }
}

private const val PQ = "pq"
private const val HLG = "hlg"
