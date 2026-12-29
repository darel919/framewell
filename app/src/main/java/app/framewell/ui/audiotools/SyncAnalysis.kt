package app.framewell.ui.audiotools

import app.framewell.device.BackgroundWork
import android.content.Context
import app.framewell.audio.analysis.SyncResult
import app.framewell.audio.analysis.estimateSync
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext

private const val SYNC_MAX_LAG_US = 60_000_000L

internal suspend fun analyzeSync(context: Context, reference: AudioCandidate, target: AudioCandidate): SyncResult =
    coroutineScope {
        val referenceEnvelope = async { loadClipEnvelope(context, reference.media, reference.clip) }
        val targetEnvelope = async { loadClipEnvelope(context, target.media, target.clip) }
        val referencePeaks = referenceEnvelope.await()
        val targetPeaks = targetEnvelope.await()
        BackgroundWork.checkpoint(context)
        val coroutine = currentCoroutineContext()
        withContext(Dispatchers.Default) {
            estimateSync(referencePeaks, targetPeaks, SYNC_MAX_LAG_US) { coroutine.ensureActive() }
        }
    }
