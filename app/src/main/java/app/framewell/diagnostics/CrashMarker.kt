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
) {
    companion object {
        private const val MAX_FRAMES = 12

        fun of(sessionId: String, thread: Thread, error: Throwable): CrashMarker = CrashMarker(
            sessionId = sessionId,
            time = System.currentTimeMillis(),
            thread = thread.name,
            exception = error.javaClass.name,
            message = Redactor.redact(error.message.orEmpty().take(DiagnosticsPolicy.MAX_MESSAGE_CHARS)),
            frames = error.stackTrace.take(MAX_FRAMES).map { Redactor.redact(it.toString()) },
        )
    }
}
