package app.framewell.media.proxy

import java.io.File

internal class ProxyLayout(cacheDir: File) {
    private val root = File(cacheDir, "proxies")
    val queueFile = File(root, "queue.json")

    fun checkpointDir(mediaId: String): File = File(root, mediaId)

    fun segmentFile(mediaId: String, index: Int): File =
        File(checkpointDir(mediaId), "segment-%04d.mp4".format(index))

    fun outputFile(job: ProxyJob): File = File(checkpointDir(job.mediaId), OUTPUT_NAME)

    fun clear(mediaId: String) {
        checkpointDir(mediaId).listFiles().orEmpty()
            .filter { it.name != OUTPUT_NAME }
            .forEach { it.deleteRecursively() }
    }

    companion object {
        const val OUTPUT_NAME = "proxy.mp4"
    }
}
