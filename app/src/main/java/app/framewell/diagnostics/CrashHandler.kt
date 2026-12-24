package app.framewell.diagnostics

internal class CrashHandler(
    private val sessionId: String,
    private val marker: JsonFile<CrashMarker>,
) : Thread.UncaughtExceptionHandler {
    private val delegate = Thread.getDefaultUncaughtExceptionHandler()

    fun install() {
        Thread.setDefaultUncaughtExceptionHandler(this)
    }

    override fun uncaughtException(thread: Thread, error: Throwable) {
        try {
            marker.write(CrashMarker.of(sessionId, thread, error))
        } finally {
            delegate?.uncaughtException(thread, error)
        }
    }
}
