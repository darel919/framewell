package app.framewell.media.proxy

import android.util.Log
import app.framewell.device.Pressure
import app.framewell.device.PressureLevel
import app.framewell.device.response.policy.PressureResponse
import app.framewell.media.publishFrom
import app.framewell.media.tempSibling
import java.io.File
import java.io.IOException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.selects.select
import kotlinx.coroutines.withContext

internal class JobEncoder(
    private val transcoder: ProxyTranscoder,
    private val layout: ProxyLayout,
    private val pressure: StateFlow<Pressure>,
    private val responses: StateFlow<Set<PressureResponse>>,
    private val report: (ProxyProgress) -> Unit,
    private val diagnostic: (String) -> Unit,
) {
    private val verifier = ProxyVerifier(layout)

    suspend fun encodeSegments(job: ProxyJob): List<SegmentFile> {
        val segments = planSegments(job.durationUs)
        val routes = mutableMapOf<Int, Route>()
        withContext(Dispatchers.IO) { prepareCheckpoint(job) }
        withContext(Dispatchers.IO) {
            segments.forEach { segment ->
                Route.fromWire(layout.readSegmentRoute(job.mediaId, segment.index))?.let {
                    routes[segment.index] = it
                }
            }
        }
        for (segment in segments) encodeSegment(job, segments.size, segment, routes, Route.Native)
        verifySegments(job, segments, routes)
        diagnostic(
            "proxy segment routes: native=${routes.values.count { it == Route.Native }}, " +
                "media3=${routes.values.count { it == Route.Media3 }}, " +
                "unknown=${segments.size - routes.size}, total=${segments.size}",
        )
        return segments.map { SegmentFile(layout.segmentFile(job.mediaId, it.index), it.lengthUs) }
    }

    private fun prepareCheckpoint(job: ProxyJob) {
        layout.checkpointDir(job.mediaId).mkdirs()
        val identity = verifier.identity(
            job,
            transcoder.targetHeight,
            transcoder.checkpointCodecConfiguration(),
        )
        if (layout.readIdentity(job.mediaId) == identity) return
        layout.clear(job.mediaId)
        layout.writeIdentity(job.mediaId, identity)
    }

    private suspend fun verifySegments(job: ProxyJob, segments: List<Segment>, routes: MutableMap<Int, Route>) {
        val mismatches = parityMismatches(job, segments, routes)
        if (mismatches.isEmpty()) return
        val indices = mismatches.map { it.index }.distinct()
        Log.w(TAG, "${job.name}: segments $indices differ from the others, rebuilding them on the other route")
        for (index in indices) rebuildSegment(job, segments, index, routes)
        val remaining = parityMismatches(job, segments, routes)
        if (remaining.isNotEmpty()) {
            val fields = remaining.joinToString { "${it.index} ${it.field}" }
            throw IOException("Proxy segments still differ after a rebuild: $fields")
        }
    }

    private suspend fun parityMismatches(
        job: ProxyJob,
        segments: List<Segment>,
        routes: Map<Int, Route>,
    ): List<ParityMismatch> = withContext(Dispatchers.IO) { verifier.parity(job, segments, routes) }

    private suspend fun rebuildSegment(job: ProxyJob, segments: List<Segment>, index: Int, routes: MutableMap<Int, Route>) {
        val segment = segments.first { it.index == index }
        val alternate = routes[index]?.alternate() ?: Route.Media3
        withContext(Dispatchers.IO) { layout.segmentFile(job.mediaId, index).delete() }
        encodeSegment(job, segments.size, segment, routes, alternate)
    }

    private suspend fun encodeSegment(
        job: ProxyJob,
        count: Int,
        segment: Segment,
        routes: MutableMap<Int, Route>,
        preferred: Route,
    ) {
        val target = layout.segmentFile(job.mediaId, segment.index)
        while (!target.isFile) {
            awaitUnpaused(job, count, segment)
            encodeUnlessPaused(job, count, segment, target, preferred)?.let { route ->
                routes[segment.index] = route
                withContext(Dispatchers.IO) { layout.writeSegmentRoute(job.mediaId, segment.index, route.wire) }
            }
        }
    }

    private suspend fun encodeUnlessPaused(
        job: ProxyJob,
        count: Int,
        segment: Segment,
        target: File,
        preferred: Route,
    ): Route? {
        val temp = target.tempSibling()
        withContext(Dispatchers.IO) { temp.delete() }
        try {
            val route = coroutineScope { raceEncodeAgainstPause(job, count, segment, temp, preferred) } ?: return null
            withContext(Dispatchers.IO) { target.publishFrom(temp) }
            return route
        } finally {
            withContext(NonCancellable + Dispatchers.IO) { temp.delete() }
        }
    }

    private suspend fun CoroutineScope.raceEncodeAgainstPause(
        job: ProxyJob,
        count: Int,
        segment: Segment,
        temp: File,
        preferred: Route,
    ): Route? {
        val encoding = async { transcoder.encode(job, segment, temp, preferred) }
        val paused = async { pressure.first { it.level == PressureLevel.Pause } }
        val ticker = launch { reportEvery(job, count, segment) }
        val finished = select {
            encoding.onAwait { true }
            paused.onAwait { false }
        }
        if (finished) paused.cancel() else encoding.cancel()
        ticker.cancel()
        return if (finished) encoding.await() else null
    }

    private suspend fun awaitUnpaused(job: ProxyJob, count: Int, segment: Segment) {
        if (pressure.value.level != PressureLevel.Pause && PressureResponse.SlowBackgroundWork !in responses.value) return
        report(ProxyProgress(job.name, fraction(count, segment, 0), paused = true))
        pressure.first { it.level != PressureLevel.Pause }
        responses.first { PressureResponse.SlowBackgroundWork !in it }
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
        const val TAG = "JobEncoder"
        const val PROGRESS_INTERVAL_MS = 500L
        const val PERCENT_SCALE = 100f
    }
}
