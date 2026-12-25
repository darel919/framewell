package app.framewell.export

internal fun progressText(state: ExportState.Running, percent: Int): String {
    val eta = state.etaSeconds?.let { seconds -> " · ${formatEta(seconds)} left" }.orEmpty()
    val note = state.note?.let { " · $it" }.orEmpty()
    return "$percent%$eta$note"
}

private fun formatEta(seconds: Long): String = if (seconds >= 60) "${seconds / 60} min" else "$seconds s"
