package app.framewell.editor

import app.framewell.media.Relinker
import app.framewell.media.SourceMonitor
import app.framewell.model.Media
import app.framewell.model.Project
import android.content.Context
import android.net.Uri
import java.io.File
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

class SourceOverlay(context: Context) {
    private val proxyRoot = File(context.cacheDir, "proxies")
    private val monitor = SourceMonitor(context)
    private val relinker = Relinker(context)
    private val mutableOffline = MutableStateFlow(emptySet<String>())

    val offline: StateFlow<Set<String>> = mutableOffline.asStateFlow()

    suspend fun watch(media: () -> List<Media>) {
        monitor.watch(media).collect { unreachable ->
            val returned = mutableOffline.value - unreachable
            val mismatched = returned.filter { id ->
                media().firstOrNull { it.id == id }?.let { !relinker.matches(it, Uri.parse(it.uri)) } ?: false
            }
            mutableOffline.value = unreachable + mismatched
        }
    }

    fun proxyFile(mediaId: String): File = File(File(proxyRoot, mediaId), "proxy.mp4")

    fun apply(project: Project, offlineIds: Set<String>): Project = project.copy(
        media = project.media.map { media ->
            val proxy = proxyFile(media.id).takeIf { it.isFile }?.path
            media.copy(offline = media.id in offlineIds, proxyPath = proxy)
        },
    )
}
