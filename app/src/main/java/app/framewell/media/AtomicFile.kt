package app.framewell.media

import java.io.File
import java.nio.file.Files
import java.nio.file.StandardCopyOption

internal fun File.tempSibling(): File = File("$path.part")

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
