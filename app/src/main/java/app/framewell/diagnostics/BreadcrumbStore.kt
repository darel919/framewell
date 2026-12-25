package app.framewell.diagnostics

import java.io.IOException
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

internal class BreadcrumbStore(
    private val file: JsonFile<Breadcrumbs>,
    initial: Breadcrumbs,
    private val scope: CoroutineScope,
    private val writer: CoroutineDispatcher,
    private val log: DiagnosticLog,
) {
    private val persistQueued = AtomicBoolean(false)

    @Volatile
    var current: Breadcrumbs = initial
        private set

    fun begin() = schedulePersist()

    fun update(transform: (Breadcrumbs) -> Breadcrumbs) {
        synchronized(this) {
            val next = transform(current)
            if (next == current) return
            current = next
        }
        schedulePersist()
    }

    private fun schedulePersist() {
        if (persistQueued.compareAndSet(false, true)) {
            scope.launch(writer) { persistLatest() }
        }
    }

    private fun persistLatest() {
        persistQueued.set(false)
        try {
            file.write(current)
        } catch (failure: IOException) {
            log.record(LogLevel.ERROR, SUBSYSTEM, "Breadcrumbs not persisted: $failure")
        }
    }

    private companion object {
        const val SUBSYSTEM = "diagnostics"
    }
}
