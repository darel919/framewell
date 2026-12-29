package app.framewell.device

sealed interface Reading<out T> {
    data class Available<out T>(val value: T) : Reading<T>

    data class Unavailable(val reason: String) : Reading<Nothing>
}
