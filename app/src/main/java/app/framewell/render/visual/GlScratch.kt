package app.framewell.render.visual

import android.graphics.Bitmap
import androidx.media3.common.util.GlUtil
import java.nio.ByteBuffer

internal class GlScratch {
    private val textures = ArrayList<Int>()
    private val framebuffers = ArrayList<Int>()

    fun bitmapTexture(bitmap: Bitmap): Int {
        val argb = if (bitmap.config == Bitmap.Config.ARGB_8888) {
            bitmap
        } else {
            checkNotNull(bitmap.copy(Bitmap.Config.ARGB_8888, false))
        }
        val pixels = ByteBuffer.allocateDirect(argb.byteCount)
        argb.copyPixelsToBuffer(pixels)
        return pixelTexture(pixels, argb.width, argb.height)
    }

    fun pixelTexture(pixels: ByteBuffer?, width: Int, height: Int): Int =
        GlTextures.upload(pixels, width, height).also { textures += it }

    fun framebuffer(width: Int, height: Int): Int {
        val texture = GlUtil.createTexture(width, height, false)
        textures += texture
        return GlUtil.createFboForTexture(texture).also { framebuffers += it }
    }

    fun release() {
        framebuffers.forEach(GlUtil::deleteFbo)
        textures.forEach(GlUtil::deleteTexture)
    }
}
