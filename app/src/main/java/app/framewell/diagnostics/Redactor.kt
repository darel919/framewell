package app.framewell.diagnostics

internal object Redactor {
    private val contentUri = Regex("content://[^\\s'\"<>]+")
    private val fileUri = Regex("file://[^\\s'\"<>]+")
    private val words = "[^\\s/'\"<>]+(?: [^\\s/'\"<>]+)*"
    private val extensionPath = "(?:$words/)*$words\\.\\w{1,5}\\b"
    private val clauseChar = "(?:[^\\s'\"<>(),;.]|\\.(?!\\s|$)| (?=[^\\s'\"<>(),;.]))"
    private val storagePath = Regex("(?<![\\w:/.~-])/(?:storage|sdcard|data)/(?:$extensionPath|$clauseChar*)")
    private val documentId = Regex(
        "(?<![\\w.-])(?:primary|home|downloads|emulated|raw|[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}):/?" +
            "(?:$extensionPath|(?![\\s'\"<>(),;])$clauseChar+)",
    )
    private val absolutePath = Regex("(?<![\\w:/.~-])/(?:$words/)*(?:$words\\.\\w{1,5}\\b|[^\\s/'\"<>]+)")
    private val webToken = Regex("\\beyJ[\\w-]+\\.[\\w-]+\\.[\\w-]+")
    private val bearer = Regex("(?i)bearer\\s+[\\w.~+/=-]+")
    private val quoted = Regex("\"[^\"\\n]+\"")
    private val credential = Regex(
        "(?i)(token|secret|password|passwd|authorization|api[_-]?key)(\"?\\s*[:=]\\s*\"?)[^\\s\"',;&]+",
    )

    fun redact(text: String): String = text
        .replace(contentUri, "<content-uri>")
        .replace(fileUri, "<file-uri>")
        .replace(storagePath, "<path>")
        .replace(documentId, "<path>")
        .replace(absolutePath, "<path>")
        .replace(webToken, "<token>")
        .replace(bearer, "Bearer <redacted>")
        .replace(quoted, "\"<text>\"")
        .replace(credential, "$1$2<redacted>")
}
