package app.framewell.export

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

internal object ExportStatus {
    private val mutableState = MutableStateFlow<ExportState>(ExportState.Idle)
    val state: StateFlow<ExportState> = mutableState.asStateFlow()

    private val mutableQueue = MutableStateFlow<List<QueuedExport>>(emptyList())
    val queue: StateFlow<List<QueuedExport>> = mutableQueue.asStateFlow()

    @Volatile
    var busy: Boolean = false

    fun publish(next: ExportState) {
        mutableState.value = next
    }

    fun publishQueue(jobs: List<QueuedExport>) {
        mutableQueue.value = jobs
    }
}
