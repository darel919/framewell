package app.framewell.portable

internal object ArchivePath {
    private const val MAX_EXTENSION_LENGTH = 8
    private val mediaName = namePattern(MEDIA_DIRECTORY)
    private val lutName = namePattern(LUT_DIRECTORY)

    fun media(index: Int, sourceName: String): String = "$MEDIA_DIRECTORY/$index${extensionOf(sourceName)}"

    fun lut(index: Int, sourceName: String): String = "$LUT_DIRECTORY/$index${extensionOf(sourceName)}"

    fun accepts(kind: EntryKind, path: String): Boolean = when (kind) {
        EntryKind.project -> path == PROJECT_NAME
        EntryKind.media -> mediaName.matches(path)
        EntryKind.lut -> lutName.matches(path)
    }

    fun isKnown(path: String): Boolean = path == PROJECT_NAME || mediaName.matches(path) || lutName.matches(path)

    private fun namePattern(directory: String): Regex =
        Regex("$directory/[0-9]{1,9}(\\.[a-z0-9]{1,$MAX_EXTENSION_LENGTH})?")

    private fun extensionOf(sourceName: String): String {
        val extension = sourceName.substringAfterLast('.', "")
            .lowercase()
            .filter { it in 'a'..'z' || it in '0'..'9' }
            .take(MAX_EXTENSION_LENGTH)
        return if (extension.isEmpty()) "" else ".$extension"
    }
}
