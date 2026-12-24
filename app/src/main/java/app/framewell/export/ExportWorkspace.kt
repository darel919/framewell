package app.framewell.export

import android.content.Context
import java.io.File

internal fun workspaceRoot(context: Context): File = File(context.cacheDir, "export")

internal class ExportWorkspace(root: File, val key: String) {
    val directory = File(root, key)
    val manifest = File(directory, "checkpoints.json")
    val audio = File(directory, "audio.m4a")
    val assembled = File(directory, "assembled.mp4")

    fun chunk(index: Int): File = File(directory, "chunk-$index.mp4")

    fun delete() {
        directory.deleteRecursively()
    }
}
