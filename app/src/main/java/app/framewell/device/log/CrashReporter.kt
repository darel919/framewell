package app.framewell.device.log

import java.io.File
import java.time.Instant

internal class CrashReporter(private val report: File) : Thread.UncaughtExceptionHandler {
    private var delegate: Thread.UncaughtExceptionHandler? = null

    fun install() {
        val current = Thread.getDefaultUncaughtExceptionHandler()
        if (current is CrashReporter) return
        delegate = current
        Thread.setDefaultUncaughtExceptionHandler(this)
    }

    override fun uncaughtException(thread: Thread, error: Throwable) {
        try {
            report.parentFile?.mkdirs()
            report.writeText(render(thread, error))
        } finally {
            delegate?.uncaughtException(thread, error)
        }
    }

    private fun render(thread: Thread, error: Throwable): String =
        "time: ${Instant.now()}\nthread: ${thread.name}\n${error.stackTraceToString()}"
}
