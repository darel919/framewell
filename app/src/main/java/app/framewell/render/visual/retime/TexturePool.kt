package app.framewell.render.visual.retime

import androidx.media3.common.GlTextureInfo
import androidx.media3.common.util.GlUtil

internal class TexturePool {
    private val idle = ArrayDeque<GlTextureInfo>()
    private val owned = ArrayList<GlTextureInfo>()

    fun acquire(width: Int, height: Int): GlTextureInfo {
        val reused = idle.firstOrNull { it.width == width && it.height == height }
        if (reused != null) {
            idle.remove(reused)
            return reused
        }
        return newTexture(width, height).also { owned += it }
    }

    fun recycle(texture: GlTextureInfo) {
        if (texture !in idle) idle.addLast(texture)
    }

    fun recycleAll(inFlight: GlTextureInfo?) {
        if (inFlight != null && owned.remove(inFlight)) inFlight.release()
        idle.clear()
        idle.addAll(owned)
    }

    fun release() {
        owned.forEach { it.release() }
        owned.clear()
        idle.clear()
    }

    private fun newTexture(width: Int, height: Int): GlTextureInfo {
        val texId = GlUtil.createTexture(width, height, false)
        val fboId = GlUtil.createFboForTexture(texId)
        return GlTextureInfo(texId, fboId, NO_RENDERBUFFER, width, height)
    }

    private companion object {
        const val NO_RENDERBUFFER = 0
    }
}
