package app.framewell.diagnostics

import kotlinx.serialization.Serializable

@Serializable
internal data class CrashMarker(
    val sessionId: String,
    val time: Long,
    val thread: String,
    val exception: String,
    val message: String,
    val frames: List<String>,
    val breadcrumbs: Breadcrumbs,
) {
    companion object {
        private const val MAX_FRAMES = 12
        private const val MAX_CRASH_MESSAGE_CHARS = 512

        fun of(breadcrumbs: Breadcrumbs, thread: Thread, error: Throwable): CrashMarker = CrashMarker(
            sessionId = breadcrumbs.sessionId,
            time = System.currentTimeMillis(),
            thread = thread.name,
            exception = error.javaClass.name,
            message = Redactor.redact(error.message.orEmpty().take(MAX_CRASH_MESSAGE_CHARS)),
            frames = error.stackTrace.take(MAX_FRAMES).map(StackTraceElement::toString),
            breadcrumbs = breadcrumbs,
        )
    }
}
