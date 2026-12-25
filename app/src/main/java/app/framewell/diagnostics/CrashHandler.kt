package app.framewell.diagnostics

import java.io.IOException
import kotlinx.serialization.SerializationException

internal class CrashHandler(
    private val marker: JsonFile<CrashMarker>,
    private val breadcrumbs: BreadcrumbStore,
) : Thread.UncaughtExceptionHandler {
    private val delegate = Thread.getDefaultUncaughtExceptionHandler()

    fun install() {
        Thread.setDefaultUncaughtExceptionHandler(this)
    }

    override fun uncaughtException(thread: Thread, error: Throwable) {
        try {
            marker.write(CrashMarker.of(breadcrumbs.current, thread, error))
        } catch (failure: IOException) {
            error.addSuppressed(failure)
        } catch (failure: SerializationException) {
            error.addSuppressed(failure)
        } finally {
            report(thread, error)
        }
    }

    private fun report(thread: Thread, error: Throwable) {
        if (delegate != null) {
            delegate.uncaughtException(thread, error)
        } else {
            System.err.print("Exception in thread \"${thread.name}\" ")
            error.printStackTrace()
        }
    }
}
