package app.framewell.device.log

internal object LogRedactor {
    private val contentUri = Regex("content://[^\\s'\"<>]+")
    private val fileUri = Regex("file://[^\\s'\"<>]+")
    private val absolutePath = Regex("(?<![\\w:/.~-])/(?:[\\w.+@~-]+/)*[\\w.+@~-]+")

    fun redact(text: String): String = text
        .replace(contentUri, "<content-uri>")
        .replace(fileUri, "<file-uri>")
        .replace(absolutePath, "<path>")
}
