package app.framewell.device

import app.framewell.engine.CoreJson
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URI
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

data class Release(val tag: String, val url: String, val apkUrl: String? = null)

object UpdateChecker {
    suspend fun latest(): Release? = withContext(Dispatchers.IO) {
        val connection = URI.create(LATEST_RELEASE_URL).toURL().openConnection() as HttpURLConnection
        try {
            request(connection)
        } finally {
            connection.disconnect()
        }
    }

    private fun request(connection: HttpURLConnection): Release? {
        connection.requestMethod = "GET"
        connection.connectTimeout = TIMEOUT_MS
        connection.readTimeout = TIMEOUT_MS
        connection.setRequestProperty("Accept", "application/vnd.github+json")
        connection.setRequestProperty("X-GitHub-Api-Version", API_VERSION)
        connection.setRequestProperty("User-Agent", USER_AGENT)
        return when (val code = connection.responseCode) {
            HttpURLConnection.HTTP_OK -> parseRelease(connection.inputStream.bufferedReader().use { it.readText() })
            HttpURLConnection.HTTP_NOT_FOUND -> null
            else -> throw IOException("Release check failed with HTTP $code")
        }
    }

    internal fun parseRelease(body: String): Release {
        val latest = CoreJson.format.decodeFromString(LatestRelease.serializer(), body)
        val apk = latest.assets.firstOrNull { it.name.endsWith(".apk") }
        return Release(tag = latest.tagName, url = latest.htmlUrl, apkUrl = apk?.downloadUrl)
    }

    @Serializable
    private data class LatestRelease(
        @SerialName("tag_name") val tagName: String,
        @SerialName("html_url") val htmlUrl: String,
        val assets: List<Asset> = emptyList(),
    )

    @Serializable
    private data class Asset(
        val name: String,
        @SerialName("browser_download_url") val downloadUrl: String,
    )

    private const val LATEST_RELEASE_URL = "https://api.github.com/repos/darel919/framewell/releases/latest"
    private const val API_VERSION = "2022-11-28"
    private const val USER_AGENT = "update-check"
    private const val TIMEOUT_MS = 10_000
}
