package app.framewell.render.visual

import app.framewell.device.BackgroundWork
import android.content.Context
import android.util.Log
import android.util.LruCache
import app.framewell.model.Project
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal class GradeAssets {
    fun lut(path: String?): CubeLut? = path?.let(::load)

    fun curve(points: List<List<Float>>): CurveTable? = CurveTable.from(points)

    companion object {
        private const val TAG = "GradeAssets"
        private const val CACHE_BYTES = 32 * 1024 * 1024
        private val luts = object : LruCache<String, CubeLut>(CACHE_BYTES) {
            override fun sizeOf(key: String, value: CubeLut): Int = value.texels.byteSize
        }

        fun uncached(project: Project): List<String> = project.tracks.asSequence()
            .flatMap { it.clips }
            .mapNotNull { it.lutPath }
            .distinct()
            .filter { path -> File(path).let { it.isFile && luts.get(keyOf(it)) == null } }
            .toList()

        suspend fun preload(context: Context, paths: List<String>) {
            if (paths.isEmpty()) return
            withContext(Dispatchers.IO) {
                for (path in paths) {
                    BackgroundWork.checkpoint(context)
                    load(path)
                }
            }
        }

        fun trimMemory(retainedPercent: Int) {
            luts.trimToSize((luts.maxSize().toLong() * retainedPercent / 100).toInt())
        }

        private fun load(path: String): CubeLut? {
            val file = File(path)
            if (!file.isFile) {
                Log.w(TAG, "LUT not found, grade skipped: $path")
                return null
            }
            val key = keyOf(file)
            return luts.get(key) ?: parse(file)?.also { luts.put(key, it) }
        }

        private fun parse(file: File): CubeLut? = try {
            CubeLut.parse(file.readText())
        } catch (error: Exception) {
            Log.w(TAG, "LUT unreadable, grade skipped: ${file.path}", error)
            null
        }

        private fun keyOf(file: File): String = "${file.path}:${file.length()}:${file.lastModified()}"
    }
}
