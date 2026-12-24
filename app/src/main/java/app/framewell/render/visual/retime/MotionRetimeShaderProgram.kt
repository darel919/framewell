package app.framewell.render.visual.retime

import androidx.media3.common.GlObjectsProvider
import androidx.media3.common.GlTextureInfo
import androidx.media3.common.VideoFrameProcessingException
import androidx.media3.effect.GlShaderProgram
import java.util.concurrent.Executor

internal class MotionRetimeShaderProgram(
    frameRate: Int,
    private val startUs: Long,
    private val endUs: Long,
) : GlShaderProgram {
    private val ticks = FrameTicks(frameRate)
    private val pass = MotionInterpolator()
    private var nextTick = ticks.indexAtOrAfter(startUs)
    private var previous: Frame? = null
    private var inFlight = 0
    private var busy = false
    private var awaitingRelease = false
    private var inputListener: GlShaderProgram.InputListener? = null
    private var outputListener: GlShaderProgram.OutputListener? = null
    private var errorExecutor: Executor? = null
    private var errorListener: GlShaderProgram.ErrorListener? = null

    override fun setInputListener(listener: GlShaderProgram.InputListener) {
        inputListener = listener
        listener.onReadyToAcceptInputFrame()
    }

    override fun setOutputListener(listener: GlShaderProgram.OutputListener) {
        outputListener = listener
    }

    override fun setErrorListener(executor: Executor, listener: GlShaderProgram.ErrorListener) {
        errorExecutor = executor
        errorListener = listener
    }

    override fun queueInputFrame(
        objectsProvider: GlObjectsProvider,
        inputTexture: GlTextureInfo,
        presentationTimeUs: Long,
    ) {
        busy = true
        try {
            val current = Frame(pass.copy(inputTexture), presentationTimeUs)
            checkNotNull(inputListener) { "Input listener is not set" }.onInputFrameProcessed(inputTexture)
            val from = previous ?: current
            if (hasTicksBefore(presentationTimeUs)) pass.estimate(from.texture, current.texture)
            emitUntil(presentationTimeUs, from, current)
            previous?.let { pass.recycle(it.texture) }
            previous = current
        } catch (error: Exception) {
            reportError(error)
        } finally {
            busy = false
            finishInput()
        }
    }

    override fun releaseOutputFrame(outputTexture: GlTextureInfo) {
        pass.recycle(outputTexture)
        inFlight--
        if (!busy && awaitingRelease && inFlight == 0) signalReady()
    }

    override fun signalEndOfCurrentInputStream() {
        previous?.let { last ->
            if (hasTicksBefore(endUs)) pass.estimate(last.texture, last.texture)
            emitUntil(endUs, last, last)
            pass.recycle(last.texture)
        }
        previous = null
        nextTick = ticks.indexAtOrAfter(startUs)
        checkNotNull(outputListener) { "Output listener is not set" }.onCurrentOutputStreamEnded()
    }

    override fun flush() {
        previous?.let { pass.recycle(it.texture) }
        previous = null
        nextTick = ticks.indexAtOrAfter(startUs)
        inputListener?.onFlush()
        signalReady()
    }

    override fun release() {
        pass.release()
        previous = null
    }

    private fun hasTicksBefore(untilUs: Long): Boolean = ticks.timeUs(nextTick) < minOf(untilUs, endUs)

    private fun emitUntil(untilUs: Long, from: Frame, to: Frame) {
        val limitUs = minOf(untilUs, endUs)
        while (ticks.timeUs(nextTick) < limitUs) {
            val timeUs = ticks.timeUs(nextTick)
            emit(from, to, timeUs)
            nextTick++
        }
    }

    private fun emit(from: Frame, to: Frame, timeUs: Long) {
        val target = pass.interpolate(from.texture, to.texture, mixAt(from, to, timeUs))
        inFlight++
        checkNotNull(outputListener) { "Output listener is not set" }.onOutputFrameAvailable(target, timeUs)
    }

    private fun mixAt(from: Frame, to: Frame, timeUs: Long): Float {
        val spanUs = to.ptsUs - from.ptsUs
        if (spanUs <= 0L) return 0f
        return ((timeUs - from.ptsUs).toDouble() / spanUs).toFloat().coerceIn(0f, 1f)
    }

    private fun finishInput() {
        if (inFlight == 0) signalReady() else awaitingRelease = true
    }

    private fun signalReady() {
        awaitingRelease = false
        inputListener?.onReadyToAcceptInputFrame()
    }

    private fun reportError(error: Exception) {
        val listener = checkNotNull(errorListener) { "Error listener is not set" }
        checkNotNull(errorExecutor) { "Error executor is not set" }
            .execute { listener.onError(VideoFrameProcessingException.from(error)) }
    }

    private class Frame(val texture: GlTextureInfo, val ptsUs: Long)
}
