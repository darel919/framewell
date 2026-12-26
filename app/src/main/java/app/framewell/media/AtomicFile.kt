package app.framewell.media

import android.util.Log
import java.io.File
import java.nio.file.Files
import java.nio.file.StandardCopyOption

private const val PARTIAL_EXTENSION = "part"

internal fun File.tempSibling(): File = File("$path.$PARTIAL_EXTENSION")

internal fun File.removePartials() {
    val partials = listFiles { file -> file.extension == PARTIAL_EXTENSION } ?: return
    partials.forEach { if (!it.delete()) Log.w("AtomicFile", "Could not remove ${it.name}") }
}

internal fun File.publishFrom(temp: File) {
    Files.move(temp.toPath(), toPath(), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE)
}

internal fun File.writeAtomically(write: (File) -> Unit) {
    parentFile?.mkdirs()
    val temp = tempSibling()
    try {
        write(temp)
        publishFrom(temp)
    } finally {
        temp.delete()
    }
}
