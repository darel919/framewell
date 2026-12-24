package app.framewell.render.timeline

import app.framewell.model.Clip
import app.framewell.model.ClipKind
import app.framewell.model.Media
import app.framewell.model.MediaKind
import app.framewell.model.Project
import app.framewell.model.Track
import app.framewell.model.TrackKind

internal object SegmentClassifier {
    fun classify(track: Track, clip: Clip, project: Project, startUs: Long, endUs: Long): Segment =
        when (clip.kind) {
            ClipKind.media -> mediaSegment(track.kind, clip, project.mediaById(clip.mediaId), startUs, endUs)
            ClipKind.title, ClipKind.caption -> textSegment(track.kind, clip, startUs, endUs)
            ClipKind.adjustment -> GapSegment(startUs, endUs, black = false)
            ClipKind.generator -> generatorSegment(track.kind, clip, startUs, endUs)
        }

    private fun mediaSegment(kind: TrackKind, clip: Clip, media: Media?, startUs: Long, endUs: Long): Segment {
        if (media == null || (media.offline && media.proxyPath == null)) {
            return GapSegment(startUs, endUs, black = kind == TrackKind.video)
        }
        return if (carries(kind, media)) {
            ClipSegment(startUs, endUs, clip, media)
        } else {
            GapSegment(startUs, endUs, black = false)
        }
    }

    fun carries(kind: TrackKind, media: Media): Boolean = when (kind) {
        TrackKind.video -> media.kind != MediaKind.audio
        TrackKind.audio -> media.kind == MediaKind.audio || (media.kind == MediaKind.video && media.hasAudio)
    }

    private fun textSegment(kind: TrackKind, clip: Clip, startUs: Long, endUs: Long): Segment {
        val style = clip.text
        return if (kind == TrackKind.video && style != null) {
            TitleSegment(startUs, endUs, clip, style)
        } else {
            GapSegment(startUs, endUs, black = false)
        }
    }

    private fun generatorSegment(kind: TrackKind, clip: Clip, startUs: Long, endUs: Long): Segment {
        val generator = clip.generator
        return if (kind == TrackKind.video && generator != null) {
            GeneratorSegment(startUs, endUs, clip, generator)
        } else {
            GapSegment(startUs, endUs, black = false)
        }
    }
}
