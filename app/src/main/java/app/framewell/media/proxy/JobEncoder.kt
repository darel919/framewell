package app.framewell.media.proxy

import android.net.Uri
import app.framewell.device.Pressure
import app.framewell.device.PressureLevel
import app.framewell.media.publishFrom
import app.framewell.media.tempSibling
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.selects.select
import kotlinx.coroutines.withContext
import java.io.File

internal class JobEncoder(
    private val transcoder: ProxyTranscoder,
    private val layout: ProxyLayout,
    private val pressure: StateFlow<Pressure>,
    private val report: (ProxyProgress) -> Unit,
) {
    suspend fun encodeSegments(job: ProxyJob): List<SegmentFile> {
        val segments = planSegments(job.durationUs)
        withContext(Dispatchers.IO) { layout.checkpointDir(job.mediaId).mkdirs() }
        for (segment in segments) encodeSegment(job, segments.size, segment)
        return segments.map { SegmentFile(layout.segmentFile(job.mediaId, it.index), it.lengthUs) }
    }

    private suspend fun encodeSegment(job: ProxyJob, count: Int, segment: Segment) {
        val target = layout.segmentFile(job.mediaId, segment.index)
        while (!target.isFile) {
            awaitUnpaused(job, count, segment)
            encodeUnlessPaused(job, count, segment, target)
        }
    }

    private suspend fun encodeUnlessPaused(job: ProxyJob, count: Int, segment: Segment, target: File) {
        val temp = target.tempSibling()
        withContext(Dispatchers.IO) { temp.delete() }
        val finished = coroutineScope { raceEncodeAgainstPause(job, count, segment, temp) }
        if (finished) withContext(Dispatchers.IO) { target.publishFrom(temp) }
    }

    private suspend fun CoroutineScope.raceEncodeAgainstPause(
        job: ProxyJob,
        count: Int,
        segment: Segment,
        temp: File,
    ): Boolean {
        val encoding = async { transcoder.encode(Uri.parse(job.sourceUri), segment, job.sourceHeight, temp) }
        val paused = async { pressure.first { it.level == PressureLevel.Pause } }
        val ticker = launch { reportEvery(job, count, segment) }
        val finished = select {
            encoding.onAwait { true }
            paused.onAwait { false }
        }
        if (finished) paused.cancel() else encoding.cancel()
        ticker.cancel()
        return finished
    }

    private suspend fun awaitUnpaused(job: ProxyJob, count: Int, segment: Segment) {
        if (pressure.value.level != PressureLevel.Pause) return
        report(ProxyProgress(job.name, fraction(count, segment, 0), paused = true))
        pressure.first { it.level != PressureLevel.Pause }
    }

    private suspend fun reportEvery(job: ProxyJob, count: Int, segment: Segment) {
        while (true) {
            delay(PROGRESS_INTERVAL_MS)
            report(ProxyProgress(job.name, fraction(count, segment, transcoder.progressPercent()), paused = false))
        }
    }

    private fun fraction(count: Int, segment: Segment, percent: Int): Float =
        (segment.index + percent / PERCENT_SCALE) / count

    private companion object {
        const val PROGRESS_INTERVAL_MS = 500L
        const val PERCENT_SCALE = 100f
    }
}
