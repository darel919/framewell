package app.framewell.diagnostics

import java.io.IOException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.launch

internal class BreadcrumbStore(
    private val file: JsonFile<Breadcrumbs>,
    initial: Breadcrumbs,
    scope: CoroutineScope,
    private val log: DiagnosticLog,
) {
    private val pending = Channel<Breadcrumbs>(Channel.CONFLATED)

    @Volatile
    var current: Breadcrumbs = initial
        private set

    init {
        scope.launch(Dispatchers.IO) {
            for (snapshot in pending) persist(snapshot)
        }
    }

    fun begin() {
        synchronized(this) { pending.trySend(current) }
    }

    fun update(transform: (Breadcrumbs) -> Breadcrumbs) {
        synchronized(this) {
            val next = transform(current)
            if (next == current) return
            current = next
            pending.trySend(next)
        }
    }

    private fun persist(snapshot: Breadcrumbs) {
        try {
            file.write(snapshot)
        } catch (failure: IOException) {
            log.record(LogLevel.ERROR, SUBSYSTEM, "Breadcrumbs not persisted: $failure")
        }
    }

    private companion object {
        const val SUBSYSTEM = "diagnostics"
    }
}
