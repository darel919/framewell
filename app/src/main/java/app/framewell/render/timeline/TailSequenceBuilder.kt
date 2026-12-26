package app.framewell.render.timeline

import androidx.media3.common.C
import androidx.media3.transformer.EditedMediaItem
import androidx.media3.transformer.EditedMediaItemSequence
import app.framewell.model.Track
import app.framewell.render.RenderContext
import app.framewell.render.visual.RenderIntent
import app.framewell.render.visual.VisualEffectsFactory

internal class TailSequenceBuilder(
    private val items: MediaItemFactory,
    private val visuals: VisualEffectsFactory,
    private val frames: HeldFrameFiles,
    private val render: RenderContext,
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
        is HeldPiece -> heldItem(track, piece)
    }

    private fun heldItem(track: Track, piece: HeldPiece): EditedMediaItem {
        if (piece.blocked) return unavailableHeldItem(piece, hdr = piece.precision == "pq" || piece.precision == "hlg")
        val source = SourceSelection.uri(piece.segment.media, render.options.useProxies)
        val frame = frames.uri(piece, source)
        if (frame == null) {
            return unavailableHeldItem(piece, hdr = piece.precision == "pq" || piece.precision == "hlg")
        }
        return items.heldItem(piece.segment, frame, visuals.heldEffects(track, piece.segment))
    }

    private fun unavailableHeldItem(piece: HeldPiece, hdr: Boolean): EditedMediaItem {
        if (render.options.intent == RenderIntent.export) throw HeldFrameUnavailable(hdr)
        return items.transparentItem(piece.segment.durationUs, emptyList())
    }
}

internal class HeldFrameUnavailable(val hdr: Boolean) : IllegalStateException()
