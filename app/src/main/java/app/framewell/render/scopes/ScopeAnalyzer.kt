package app.framewell.render.scopes

import android.content.Context
import android.net.Uri
import app.framewell.media.MediaFile
import app.framewell.playback.PreviewFiles
import java.io.IOException

internal object ScopeAnalyzer {
    fun analyzeTap(
        projectJson: String,
        timeUs: Long,
        tap: String,
        clipId: String,
        sources: Long,
        files: PreviewFiles,
    ): Scopes? = ScopeLayout.decode(ScopeNative.analyzeTap(projectJson, timeUs, tap, clipId, sources, files))

    fun analyzeHdrSource(context: Context, uri: Uri, timeUs: Long): Scopes? = try {
        MediaFile.open(context, uri).use { file ->
            ScopeLayout.decode(ScopeNative.analyzeHdrSource(file.fd, file.offset, file.length, timeUs))
        }
    } catch (error: IOException) {
        null
    } catch (error: SecurityException) {
        null
    }
}
