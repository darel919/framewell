package app.framewell.diagnostics

import app.framewell.media.writeAtomically
import java.io.File
import java.nio.file.Files
import kotlinx.serialization.KSerializer
import kotlinx.serialization.json.Json

internal val diagnosticsJson = Json {
    encodeDefaults = true
    ignoreUnknownKeys = true
}

internal class JsonFile<T>(private val file: File, private val serializer: KSerializer<T>) {
    fun read(): T? = if (file.isFile) diagnosticsJson.decodeFromString(serializer, file.readText()) else null

    fun write(value: T) {
        file.writeAtomically { temp -> temp.writeText(diagnosticsJson.encodeToString(serializer, value)) }
    }

    fun delete() {
        Files.deleteIfExists(file.toPath())
    }
}
