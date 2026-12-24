package app.framewell.export

import android.content.Context
import android.net.Uri
import app.framewell.media.source.readSourceInfo
import app.framewell.model.Project
import java.io.File

internal fun sourceFingerprint(context: Context, project: Project): String {
    val media = neededMediaIds(project)
        .mapNotNull { id -> project.mediaById(id) }
        .map { media -> identityOf(context, Uri.parse(media.uri)) }
    val luts = project.tracks
        .flatMap { track -> track.clips }
        .mapNotNull { clip -> clip.lutPath }
        .distinct()
        .map { path -> identityOf(File(path)) }
    return sha256Of((media + luts).joinToString("|").toByteArray(Charsets.UTF_8))
}

private fun identityOf(context: Context, uri: Uri): String {
    if (uri.scheme == "file") return identityOf(File(uri.path.orEmpty()))
    val info = readSourceInfo(context, uri)
    return "$uri:${info.sizeBytes}:${info.modifiedMs}"
}

private fun identityOf(file: File): String = "${file.path}:${file.length()}:${file.lastModified()}"
