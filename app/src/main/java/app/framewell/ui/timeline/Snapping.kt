package app.framewell.ui.timeline

import app.framewell.model.Project
import kotlin.math.abs

fun snapPoints(project: Project, excluded: Set<String>, playheadUs: Long): LongArray {
    val points = ArrayList<Long>()
    points += 0L
    points += playheadUs
    project.markers.forEach { points += it.timeUs }
    project.tracks.forEach { track ->
        track.clips.forEach { clip ->
            if (clip.id !in excluded) {
                points += clip.startUs
                points += clip.endUs
            }
        }
    }
    return points.toLongArray()
}

fun snapDelta(edgesUs: LongArray, points: LongArray, deltaUs: Long, thresholdUs: Long): Long {
    var bestDistance = Long.MAX_VALUE
    var bestAdjust = 0L
    for (edge in edgesUs) {
        for (point in points) {
            val adjust = point - edge
            val distance = abs(adjust)
            if (distance < bestDistance) {
                bestDistance = distance
                bestAdjust = adjust
            }
        }
    }
    return if (bestDistance <= thresholdUs) deltaUs + bestAdjust else deltaUs
}
