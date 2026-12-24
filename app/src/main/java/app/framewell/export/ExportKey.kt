package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.model.Project
import java.security.MessageDigest

internal fun exportKey(project: Project, preset: ExportPreset, audioOnly: Boolean, range: ExportRange): String {
    val settings = "${preset.id}|${preset.videoBitrate}|$audioOnly${rangeSuffix(project, range)}"
    val canonical = CoreJson.format.encodeToString(Project.serializer(), project) + "|$settings"
    return MessageDigest.getInstance("SHA-256")
        .digest(canonical.toByteArray(Charsets.UTF_8))
        .joinToString("") { byte -> "%02x".format(byte) }
}

private fun rangeSuffix(project: Project, range: ExportRange): String =
    if (range == ExportRange.wholeOf(project.durationUs)) "" else "|${range.startUs}-${range.endUs}"
