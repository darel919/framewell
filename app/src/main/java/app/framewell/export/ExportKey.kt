package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.model.Project
import java.security.MessageDigest

internal fun exportKey(project: Project, preset: ExportPreset, audioOnly: Boolean): String {
    val canonical = CoreJson.format.encodeToString(Project.serializer(), project) + "|${preset.id}|$audioOnly"
    return MessageDigest.getInstance("SHA-256")
        .digest(canonical.toByteArray(Charsets.UTF_8))
        .joinToString("") { byte -> "%02x".format(byte) }
}
