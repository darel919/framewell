package app.framewell.ui.settings

fun isNewerVersion(candidate: String, installed: String): Boolean {
    val wanted = versionParts(candidate)
    val current = versionParts(installed)
    for (index in 0 until maxOf(wanted.size, current.size)) {
        val a = wanted.getOrElse(index) { 0 }
        val b = current.getOrElse(index) { 0 }
        if (a != b) return a > b
    }
    return false
}

private fun versionParts(version: String): List<Int> = version
    .removePrefix("v")
    .split('.')
    .map { part -> part.takeWhile(Char::isDigit).toIntOrNull() ?: 0 }
