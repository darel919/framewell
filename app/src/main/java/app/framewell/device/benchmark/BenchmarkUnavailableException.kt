package app.framewell.device.benchmark

internal class BenchmarkUnavailableException(
    message: String,
    cause: Throwable? = null,
) : RuntimeException(message, cause)

internal inline fun <T> unavailableAsNull(block: () -> T): T? =
    try {
        block()
    } catch (error: BenchmarkUnavailableException) {
        null
    }
