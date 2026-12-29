package app.framewell.render.visual

import android.opengl.GLES20
import android.opengl.GLES30
import androidx.media3.common.util.GlUtil
import java.nio.ByteBuffer
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

internal object GlTextures {
    private const val BLANK_SIZE = 1
    private const val RGBA_BYTES = 4
    private const val RGBA_HALF_FLOAT_BYTES = 8
    private const val GL_HALF_FLOAT_OES = 0x8D61
    private const val HALF_FLOAT_EXTENSION = "GL_OES_texture_half_float"
    private const val GLES3_VERSION = "OpenGL ES 3"
    private val lutEightBit = MutableStateFlow(false)

    val lutEightBitFallback: StateFlow<Boolean> = lutEightBit.asStateFlow()

    enum class Storage(val internalFormat: Int, val type: Int) {
        HALF_GLES3(GLES30.GL_RGBA16F, GLES30.GL_HALF_FLOAT),
        HALF_OES(GLES20.GL_RGBA, GL_HALF_FLOAT_OES),
        BYTE(GLES20.GL_RGBA, GLES20.GL_UNSIGNED_BYTE),
    }

    data class Uploaded(val id: Int, val storage: Storage)

    fun reportLutStorage(storage: Storage) {
        lutEightBit.value = storage == Storage.BYTE
    }

    fun upload(
        pixels: ByteBuffer?,
        width: Int,
        height: Int,
        filter: Int = GLES20.GL_NEAREST,
        wrapS: Int = GLES20.GL_CLAMP_TO_EDGE,
    ): Int {
        val texture = allocate(filter, wrapS)
        if (pixels == null) {
            image(Storage.BYTE, ByteBuffer.allocateDirect(RGBA_BYTES), BLANK_SIZE, BLANK_SIZE)
        } else {
            image(Storage.BYTE, pixels, width, height)
        }
        GlUtil.checkGlError()
        return texture
    }

    fun uploadTexels(texels: Texels?, requiresHalfFloat: Boolean): Uploaded {
        if (texels == null && !requiresHalfFloat) return Uploaded(upload(null, BLANK_SIZE, BLANK_SIZE), Storage.BYTE)
        val storage = storage()
        check(!requiresHalfFloat || storage != Storage.BYTE) {
            "HDR colour textures require half-float storage. This GLES context only supports RGBA8."
        }
        val texture = allocate(GLES20.GL_NEAREST, GLES20.GL_CLAMP_TO_EDGE)
        val pixels = when {
            texels == null -> ByteBuffer.allocateDirect(RGBA_HALF_FLOAT_BYTES)
            storage == Storage.BYTE -> texels.rgba8
            else -> texels.rgba16f
        }
        try {
            image(storage, pixels, texels?.width ?: BLANK_SIZE, texels?.height ?: BLANK_SIZE)
            GlUtil.checkGlError()
            return Uploaded(texture, storage)
        } catch (failure: GlUtil.GlException) {
            GLES20.glDeleteTextures(1, intArrayOf(texture), 0)
            throw failure
        }
    }

    private fun storage(): Storage {
        val version = GLES20.glGetString(GLES20.GL_VERSION).orEmpty()
        val extensions = GLES20.glGetString(GLES20.GL_EXTENSIONS).orEmpty().split(' ')
        return when {
            version.startsWith(GLES3_VERSION) -> Storage.HALF_GLES3
            extensions.contains(HALF_FLOAT_EXTENSION) -> Storage.HALF_OES
            else -> Storage.BYTE
        }
    }

    private fun allocate(filter: Int, wrapS: Int): Int {
        val texture = GlUtil.generateTexture()
        GLES20.glBindTexture(GLES20.GL_TEXTURE_2D, texture)
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MIN_FILTER, filter)
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MAG_FILTER, filter)
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_S, wrapS)
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_T, GLES20.GL_CLAMP_TO_EDGE)
        GLES20.glPixelStorei(GLES20.GL_UNPACK_ALIGNMENT, 1)
        return texture
    }

    private fun image(storage: Storage, pixels: ByteBuffer, width: Int, height: Int) {
        pixels.rewind()
        GLES20.glTexImage2D(
            GLES20.GL_TEXTURE_2D,
            0,
            storage.internalFormat,
            width,
            height,
            0,
            GLES20.GL_RGBA,
            storage.type,
            pixels,
        )
    }
}
