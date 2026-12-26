package app.framewell.diagnostics

import java.io.File

internal class DiagnosticsLayout(filesDir: File) {
    private val root = File(filesDir, "diagnostics")
    val logDirectory = File(root, "logs")
    val session = File(root, "session.json")
    val crash = File(root, "crash.json")
    val lastExit = File(root, "last-exit.json")
    val breadcrumbs = File(root, "breadcrumbs.json")
    val exitTrace = File(root, "exit-trace.txt")
}
