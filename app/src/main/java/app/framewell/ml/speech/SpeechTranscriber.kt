package app.framewell.ml.speech

import android.content.Context
import android.net.Uri
import android.util.Log
import app.framewell.engine.SubtitleCue
import app.framewell.media.MediaJob
import app.framewell.ml.InferenceRoute
import app.framewell.ml.LiteRtEngine
import app.framewell.ml.MlOpening
import app.framewell.ml.MlRunner
import app.framewell.ml.MlSession
import app.framewell.ml.SkippedRoute
import app.framewell.ml.npu.HuaweiNpuEngine
import app.framewell.ml.npu.NpuOpening
import com.google.ai.edge.litert.CompiledModel
import java.io.File

internal const val SPEECH_SAMPLE_RATE = 16_000
private const val TAG = "AutoCaptions"
private const val MODEL_DIRECTORY = "ml/whisper-tiny"
private const val ENCODER_NPU_MODEL = "whisper-encoder.om"

internal enum class SpeechPhase { Downloading, Transcribing }

internal fun interface SpeechListener {
    fun onProgress(phase: SpeechPhase, fraction: Float)
}

internal class SpeechUnavailable(val skipped: List<SkippedRoute>) :
    IllegalStateException("No inference route can run the speech model")

internal data class SpeechTranscript(
    val cues: List<SubtitleCue>,
    val decoder: InferenceRoute?,
    val encoders: List<InferenceRoute>,
    val skipped: List<SkippedRoute>,
    val languages: List<String>,
    val windows: Long,
    val silentWindows: Long,
)

internal class SpeechTranscriber(
    private val context: Context,
    private val listener: SpeechListener,
    private val awaitInference: () -> Unit = {},
) {
    private val directory = File(context.filesDir, MODEL_DIRECTORY)

    fun transcribe(uri: Uri, clip: SpeechClip): SpeechTranscript {
        awaitInference()
        val modelFile = SpeechModelDownload.ensureReady(directory) { done, total ->
            listener.onProgress(SpeechPhase.Downloading, fraction(done, total))
            awaitInference()
        }
        awaitInference()
        return LiteRtEngine(context).use { engine ->
            when (val opening = MlRunner(engine).open(modelFile.path)) {
                is MlOpening.Unavailable -> {
                    logSkipped(opening.skipped)
                    throw SpeechUnavailable(opening.skipped)
                }
                is MlOpening.Ready -> opening.session.use { session -> transcribeOn(session, uri, clip) }
            }
        }
    }

    private fun transcribeOn(session: MlSession<CompiledModel>, uri: Uri, clip: SpeechClip): SpeechTranscript {
        val encoder = HuaweiNpuEngine(context).open(ENCODER_NPU_MODEL)
        val npu = (encoder as? NpuOpening.Ready)?.model
        return try {
            val result = session.run { model ->
                WhisperSession(model, npu).use { whisper -> decodeClip(whisper, uri, clip) to whisper.encoderUse() }
            }
            val (closed, usage) = result.value
            val inferredWindows = closed.windows - closed.silentWindows
            val skipped = session.skipped + listOfNotNull(
                (encoder as? NpuOpening.Skipped)?.let { SkippedRoute(InferenceRoute.Npu, it.reason) },
                usage.npuFailure?.let { SkippedRoute(InferenceRoute.Npu, it) },
            )
            logSkipped(skipped)
            SpeechTranscript(
                cues = closed.cues,
                decoder = result.routeUsed.takeIf { inferredWindows > 0 },
                encoders = listOfNotNull(
                    InferenceRoute.Npu.takeIf { usage.npuWindows > 0 },
                    result.routeUsed.takeIf { inferredWindows > usage.npuWindows },
                ).distinct(),
                skipped = skipped,
                languages = closed.languages,
                windows = closed.windows,
                silentWindows = closed.silentWindows,
            )
        } finally {
            npu?.close()
        }
    }

    private fun decodeClip(whisper: WhisperSession, uri: Uri, clip: SpeechClip): SpeechClosed {
        val handle = SpeechCore.open(directory.path, clip)
        return try {
            streamAudio(handle, whisper, uri, clip)
            drainWindows(handle, whisper, flush = true)
            SpeechCore.close(handle)
        } catch (failure: Throwable) {
            runCatching { SpeechCore.close(handle) }
            throw failure
        }
    }

    private fun streamAudio(handle: Long, whisper: WhisperSession, uri: Uri, clip: SpeechClip) {
        try {
            MediaJob.stream(context, uri, SPEECH_SAMPLE_RATE, clip.sourceInUs).use { job ->
                SpeechCore.origin(handle, job.origin)
                job.consume(checkpoint = awaitInference) { chunk ->
                    val progress = SpeechCore.push(handle, chunk)
                    listener.onProgress(SpeechPhase.Transcribing, progress.fraction)
                    drainWindows(handle, whisper, flush = false)
                    if (progress.complete) throw ClipComplete
                }
            }
        } catch (complete: ClipComplete) {
            Log.i(TAG, complete.message.orEmpty())
        }
    }

    private fun drainWindows(handle: Long, whisper: WhisperSession, flush: Boolean) {
        while (true) {
            awaitInference()
            val window = SpeechCore.window(handle, flush)
            val mel = window.mel
            if (!window.ready || mel == null) return
            transcribeWindow(handle, whisper, SpeechCore.melValues(mel))
        }
    }

    private fun transcribeWindow(handle: Long, whisper: WhisperSession, mel: FloatArray) {
        awaitInference()
        val encoded = whisper.encode(mel)
        var state = SpeechCore.decodeStart(handle, whisper.tokenCount)
        while (true) {
            awaitInference()
            val logits = whisper.logitsAt(encoded, state.tokens.toIntArray(), state.position)
            val step = SpeechCore.decodeStep(handle, logits)
            if (step.done) return
            state = SpeechDecoderState(step.tokens, step.position)
        }
    }

    private fun logSkipped(skipped: List<SkippedRoute>) {
        skipped.forEach { Log.i(TAG, "Skipped ${it.route.label()}: ${it.reason}") }
    }
}

private object ClipComplete : RuntimeException("The clip's audio has been read")

private fun fraction(done: Long, total: Long): Float =
    if (total <= 0L) 0f else (done.toFloat() / total).coerceIn(0f, 1f)
