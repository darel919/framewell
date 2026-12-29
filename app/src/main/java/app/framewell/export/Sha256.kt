package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import java.io.File
import kotlinx.serialization.json.put

internal fun sha256Of(text: String): String =
    CoreJson.string(askCore("export", "sha256Text") { put("text", text) })

internal fun sha256Of(file: File): String =
    CoreJson.string(askCore("export", "sha256File") { put("path", file.absolutePath) })
