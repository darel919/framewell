package app.framewell.engine

import app.framewell.model.Project
import java.io.Closeable
import java.io.File
import java.util.concurrent.Executors
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

data class SessionState(
    val project: Project = Project(),
    val canUndo: Boolean = false,
    val canRedo: Boolean = false,
    val restoredFromBackup: Boolean = false,
    val readOnly: Boolean = false,
)

enum class Interchange { edl, otio, fcpxml }

class ProjectSession private constructor(private var handle: Long) : Closeable {
    private val executor = Executors.newSingleThreadExecutor { Thread(it, "framewell-project") }
    private val dispatcher = executor.asCoroutineDispatcher()
    private val mutableState = MutableStateFlow(SessionState())
    val state: StateFlow<SessionState> = mutableState.asStateFlow()

    suspend fun apply(command: Command) = request("command") {
        put("command", CoreJson.format.encodeToJsonElement(Command.serializer(), command))
    }

    suspend fun undo() = request("undo")

    suspend fun redo() = request("redo")

    suspend fun export(format: Interchange): String = withContext(dispatcher) {
        val data = CoreJson.unwrap(NativeCore.dispatch(handle, message("export") { put("format", JsonPrimitive(format.name)) }))
        CoreJson.string(data)
    }

    private suspend fun request(type: String, body: MutableMap<String, kotlinx.serialization.json.JsonElement>.() -> Unit = {}) {
        withContext(dispatcher) { publish(NativeCore.dispatch(handle, message(type, body))) }
    }

    private fun message(type: String, body: MutableMap<String, kotlinx.serialization.json.JsonElement>.() -> Unit): String {
        val fields = mutableMapOf<String, kotlinx.serialization.json.JsonElement>("type" to JsonPrimitive(type))
        fields.body()
        return JsonObject(fields).toString()
    }

    private fun publish(response: String) {
        mutableState.value = CoreJson.sessionState(CoreJson.unwrap(response))
    }

    override fun close() {
        runBlocking(dispatcher) {
            if (handle != 0L) NativeCore.closeSession(handle)
            handle = 0L
        }
        executor.shutdown()
    }

    companion object {
        suspend fun open(directory: File, defaultName: String): ProjectSession = withContext(kotlinx.coroutines.Dispatchers.IO) {
            directory.mkdirs()
            val session = ProjectSession(NativeCore.openSession(directory.absolutePath, defaultName))
            runCatching { session.request("state") }.onFailure { session.close() }.getOrThrow()
            session
        }
    }
}
