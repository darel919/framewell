package app.framewell.render.visual

import android.opengl.GLES20
import androidx.media3.common.util.GlUtil
import java.nio.ByteBuffer

internal object GlTextures {
    private const val BLANK_SIZE = 1
    private const val RGBA_BYTES = 4

    fun upload(
        pixels: ByteBuffer?,
        width: Int,
        height: Int,
        filter: Int = GLES20.GL_NEAREST,
        wrapS: Int = GLES20.GL_CLAMP_TO_EDGE,
    ): Int {
        val texture = GlUtil.generateTexture()
        GLES20.glBindTexture(GLES20.GL_TEXTURE_2D, texture)
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MIN_FILTER, filter)
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MAG_FILTER, filter)
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_S, wrapS)
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_T, GLES20.GL_CLAMP_TO_EDGE)
        GLES20.glPixelStorei(GLES20.GL_UNPACK_ALIGNMENT, 1)
        if (pixels == null) {
            pixels(ByteBuffer.allocateDirect(RGBA_BYTES), BLANK_SIZE, BLANK_SIZE)
        } else {
            pixels.rewind()
            pixels(pixels, width, height)
        }
        GlUtil.checkGlError()
        return texture
    }

    private fun pixels(data: ByteBuffer, width: Int, height: Int) {
        GLES20.glTexImage2D(
            GLES20.GL_TEXTURE_2D,
            0,
            GLES20.GL_RGBA,
            width,
            height,
            0,
            GLES20.GL_RGBA,
            GLES20.GL_UNSIGNED_BYTE,
            data,
        )
    }
}
