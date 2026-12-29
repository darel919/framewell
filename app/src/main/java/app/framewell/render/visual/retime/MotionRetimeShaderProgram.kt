package app.framewell.render.visual.retime

import androidx.media3.common.GlObjectsProvider
import androidx.media3.common.GlTextureInfo
import androidx.media3.common.VideoFrameProcessingException
import androidx.media3.effect.GlShaderProgram
import app.framewell.model.Rate
import java.util.concurrent.Executor

internal class MotionRetimeShaderProgram(
    frameRate: Rate,
    private val startUs: Long,
    private val endUs: Long,
) : GlShaderProgram {
    private val ticks = frameRate
    private val pass = MotionInterpolator()
    private var nextTick = 0L
    private var previous: Frame? = null
    private var pending: Frame? = null
    private var inFlight: GlTextureInfo? = null
    private var ending = false
    private var estimated = false
    private var draining = false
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
        try {
            pending = Frame(pass.copy(inputTexture), presentationTimeUs)
            checkNotNull(inputListener).onInputFrameProcessed(inputTexture)
            drain()
        } catch (error: Exception) {
            reportError(error)
        }
    }

    override fun releaseOutputFrame(outputTexture: GlTextureInfo) {
        if (outputTexture !== inFlight) return
        inFlight = null
        pass.recycle(outputTexture)
        drain()
    }

    override fun signalEndOfCurrentInputStream() {
        ending = true
        drain()
    }

    override fun flush() {
        pass.reset(inFlight)
        clearState()
        inputListener?.onFlush()
        inputListener?.onReadyToAcceptInputFrame()
    }

    override fun release() {
        clearState()
        pass.release()
    }

    private fun clearState() {
        previous = null
        pending = null
        inFlight = null
        nextTick = 0L
        ending = false
        estimated = false
    }

    private fun drain() {
        if (draining) return
        draining = true
        try {
            while (inFlight == null && (pending != null || ending)) advance()
        } catch (error: Exception) {
            reportError(error)
        } finally {
            draining = false
        }
    }

    private fun advance() {
        val from = previous
        val current = pending
        val limitUs = minOf(current?.ptsUs ?: endUs, endUs)
        if (from != null && ticks.timeUs(nextTick) < limitUs) {
            emit(from, current ?: from)
            return
        }
        if (from == null && current != null) {
            nextTick = ticks.indexAtOrAfter(maxOf(startUs, current.ptsUs))
        }
        from?.let { pass.recycle(it.texture) }
        previous = current
        pending = null
        estimated = false
        if (current == null) {
            ending = false
            checkNotNull(outputListener).onCurrentOutputStreamEnded()
        } else if (!ending) {
            inputListener?.onReadyToAcceptInputFrame()
        }
    }

    private fun emit(from: Frame, to: Frame) {
        if (!estimated) {
            pass.estimate(from.texture, to.texture)
            estimated = true
        }
        val timeUs = ticks.timeUs(nextTick++)
        val target = pass.interpolate(from.texture, to.texture, mixAt(from, to, timeUs))
        inFlight = target
        checkNotNull(outputListener).onOutputFrameAvailable(target, timeUs)
    }

    private fun mixAt(from: Frame, to: Frame, timeUs: Long): Float {
        val spanUs = to.ptsUs - from.ptsUs
        if (spanUs <= 0L) return 0f
        return ((timeUs - from.ptsUs).toDouble() / spanUs).toFloat().coerceIn(0f, 1f)
    }

    private fun reportError(error: Exception) {
        val listener = checkNotNull(errorListener) { "Error listener is not set" }
        checkNotNull(errorExecutor) { "Error executor is not set" }
            .execute { listener.onError(VideoFrameProcessingException.from(error)) }
    }

    private class Frame(val texture: GlTextureInfo, val ptsUs: Long)
}
