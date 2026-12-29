package app.framewell.ml.matting

import android.content.Context
import android.util.Log
import app.framewell.engine.CoreJson
import app.framewell.engine.NativeCore
import app.framewell.ml.InferenceRoute
import app.framewell.ml.LiteRtEngine
import app.framewell.ml.MlOpening
import app.framewell.ml.MlRunner
import app.framewell.ml.MlSession
import app.framewell.ml.npu.HuaweiNpuEngine
import app.framewell.model.Media
import app.framewell.playback.PreviewFiles
import java.io.File
import java.util.concurrent.Executors
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.withContext

internal enum class MattingPhase { Download, Analyse }

internal data class MattingProgress(val phase: MattingPhase, val fraction: Float)

internal suspend fun generateMatte(
    context: Context,
    media: Media,
    checkpoint: suspend () -> Unit,
    progress: suspend (MattingProgress) -> Unit,
): Pair<MattingResult, InferenceRoute> = Executors.newSingleThreadExecutor().asCoroutineDispatcher().use { worker ->
    withContext(worker) {
        checkpoint()
        val model = prepareMattingModel(File(context.filesDir, "matting-model"), checkpoint) { done, total ->
            progress(MattingProgress(MattingPhase.Download, done.toFloat() / total))
        }
        progress(MattingProgress(MattingPhase.Analyse, 0f))
        checkpoint()
        analyse(context, media, model, checkpoint) { done, total ->
            progress(MattingProgress(MattingPhase.Analyse, done.toFloat() / total))
        }
    }
}

private suspend fun analyse(
    context: Context,
    media: Media,
    model: File,
    checkpoint: suspend () -> Unit,
    progress: suspend (Int, Int) -> Unit,
): Pair<MattingResult, InferenceRoute> = try {
    analyseOn(context, media, model, checkpoint, progress, npuAllowed = true)
} catch (failure: NpuRunFailure) {
    Log.w("HuaweiNpu", "Restarting matting through LiteRT after a Huawei inference failure", failure)
    analyseOn(context, media, model, checkpoint, progress, npuAllowed = false)
}

private suspend fun analyseOn(
    context: Context,
    media: Media,
    model: File,
    checkpoint: suspend () -> Unit,
    progress: suspend (Int, Int) -> Unit,
    npuAllowed: Boolean,
): Pair<MattingResult, InferenceRoute> {
    val (handle, count) = NativeCore.openMatting(CoreJson.format.encodeToString(Media.serializer(), media))
    try {
        return PreviewFiles(context).use { files ->
            LiteRtEngine(context).use { engine ->
                val inference = MattingInference(engine, HuaweiNpuEngine(context), npuAllowed) { route ->
                    NativeCore.mattingInput(handle, files, route.tag)
                }
                when (val opening = MlRunner(inference).open(model.path)) {
                    is MlOpening.Ready -> opening.session.use { session ->
                        fillMasks(handle, count.toInt(), session, files, checkpoint, progress) to session.routeUsed
                    }
                    is MlOpening.Unavailable -> error(opening.skipped.joinToString { "${it.route.tag}: ${it.reason}" })
                }
            }
        }
    } finally {
        NativeCore.closeMatting(handle)
    }
}

private suspend fun fillMasks(
    handle: Long,
    count: Int,
    session: MlSession<MattingTensors>,
    files: PreviewFiles,
    checkpoint: suspend () -> Unit,
    progress: suspend (Int, Int) -> Unit,
): MattingResult {
    repeat(count) { index ->
        checkpoint()
        val mask = session.run { tensors ->
            if (index == 0) tensors.first else tensors.infer(NativeCore.mattingInput(handle, files, session.routeUsed.tag))
        }.value
        NativeCore.appendMatting(handle, mask)
        progress(index + 1, count)
    }
    checkpoint()
    return CoreJson.format.decodeFromJsonElement(
        MattingResult.serializer(),
        CoreJson.unwrap(NativeCore.finishMatting(handle)),
    )
}
