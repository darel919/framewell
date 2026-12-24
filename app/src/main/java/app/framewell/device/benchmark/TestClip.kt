package app.framewell.device.benchmark

import java.nio.ByteBuffer
import kotlin.random.Random

internal class TestClip {
    private val noise = Random(SEED).nextBytes(FRAME_BYTES + FRAME_COUNT * NOISE_STEP_BYTES)

    fun writeFrame(buffer: ByteBuffer, index: Int): Int {
        buffer.put(noise, index * NOISE_STEP_BYTES, FRAME_BYTES)
        return FRAME_BYTES
    }

    companion object {
        const val WIDTH = 1280
        const val HEIGHT = 720
        const val PIXELS = WIDTH * HEIGHT
        const val FPS = 30
        const val FRAME_COUNT = 60
        const val MIME = "video/avc"
        const val FRAME_BYTES = PIXELS * 3 / 2
        private const val NOISE_STEP_BYTES = 16
        private const val SEED = 7
    }
}
