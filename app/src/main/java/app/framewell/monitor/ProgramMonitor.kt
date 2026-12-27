package app.framewell.monitor

import android.app.Activity
import android.content.Context
import android.os.Debug
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.view.Surface
import android.view.WindowManager
import app.framewell.engine.CoreJson
import app.framewell.model.Project
import app.framewell.playback.SoftwareFrame
import app.framewell.preview.FrameTiming
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal class ProgramMonitor(
    private val activity: Activity,
    private val gpuSink: (MonitorGpuSink?) -> Unit,
    private val softwareSink: (MonitorGpuSink?) -> Unit,
    private val latestSoftwareFrame: () -> SoftwareFrame?,
    private val playheadUs: () -> Long,
    val localTiming: StateFlow<FrameTiming>,
    blackout: Boolean,
    private val storeBlackout: (Boolean) -> Unit,
) {
    private val main = Handler(Looper.getMainLooper())
    private val displays = MonitorDisplays(activity, main, ::discover)
    private val output = MonitorOutput(main)
    private val preferences = activity.getSharedPreferences("program_monitor", Context.MODE_PRIVATE)
    private val handle = MonitorCore.open(preferences.getBoolean(OFF, false))
    private val mutableState = MutableStateFlow<MonitorState?>(null)
    private var window: ProgramPresentation? = null
    private var surface: Surface? = null
    private var surfaceReadyUs: Long? = null
    private var surfaceSize: Pair<Int, Int>? = null
    private var target: MonitorOutput.Target? = null
    private var resumed = false
    private var closed = false
    private var software = false
    private var gpu = false
    @Volatile private var project: Project? = null

    val state = mutableState.asStateFlow()
    private val power = activity.getSystemService(PowerManager::class.java)

    fun thermalStatus(): Int? = power?.currentThermalStatus

    suspend fun sampleGraphicsMemory() {
        val kib = withContext(Dispatchers.IO) { graphicsMemoryKib() }
        send("graphicsMemory") { put("kib", kib) }
    }

    private fun graphicsMemoryKib(): Long? {
        val info = Debug.MemoryInfo()
        Debug.getMemoryInfo(info)
        return info.getMemoryStat(GRAPHICS_STAT)?.toLongOrNull()?.takeIf { it > 0L }
    }

    init {
        displays.start()
        send("blackout") { put("enabled", blackout) }
    }

    fun resume(value: Boolean) {
        resumed = value
        discover(null)
    }

    fun program(directory: File?, project: Project, software: Boolean, gpu: Boolean) {
        val routeChanged = this.software != software || this.gpu != gpu
        this.project = project.takeIf { directory != null }
        this.software = software
        this.gpu = gpu
        val message = buildJsonObject {
            put("directory", directory?.absolutePath)
            if (directory != null) put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
            put("software", software)
            put("gpu", gpu)
        }
        apply(decode(message.toString(), program = true))
        if (routeChanged) configureOutput()
    }

    fun softwareFrame(frame: SoftwareFrame?) {
        val current = target ?: return
        if (!software || current.hdr != 0 || state.value?.feed != true || state.value?.pattern == true) return
        when {
            frame == null -> output.black(current)
            frame.project == project -> output.bitmap(current, frame.timeUs, frame.bitmap)
        }
    }

    fun setOff(value: Boolean) {
        send("off") { put("off", value) }
        preferences.edit().putBoolean(OFF, value).apply()
    }

    fun select(id: Int) = send("select") { put("id", id) }

    fun blackout(value: Boolean) {
        send("blackout") { put("enabled", value) }
        storeBlackout(value)
    }

    fun pattern(value: Boolean) = send("pattern") { put("enabled", value) }

    fun viewing(name: String) = send("viewing") { put("viewing", name) }

    fun matching(value: Boolean) = send("matching") { put("enabled", value) }

    private fun discover(connectionChanged: Int?) {
        send("discover") {
            put("host", displays.host)
            put("active", resumed && displays.awake)
            put("anotherDisplayReported", displays.externalReported())
            if (connectionChanged != null) put("connectionChanged", connectionChanged)
            val options = displays.presentations().map {
                CoreJson.format.encodeToJsonElement(MonitorDisplay.serializer(), it)
            }
            put("displays", kotlinx.serialization.json.JsonArray(options))
        }
    }

    private fun send(event: String, payload: JsonObjectBuilder.() -> Unit = {}) {
        if (closed) return
        val message = buildJsonObject {
            put("event", event)
            payload()
        }
        apply(decode(message.toString()))
    }

    private fun decode(message: String, program: Boolean = false): MonitorState =
        CoreJson.format.decodeFromString(MonitorState.serializer(), MonitorCore.update(handle, message, program))

    private fun apply(next: MonitorState) {
        val previous = state.value
        mutableState.value = next
        if (!next.show || window?.generation != next.windowGeneration) dismiss()
        if (next.show && window == null) show(next)
        if (state.value !== next) return
        window?.conceal(!next.reveal)
        if (previous?.mode?.targetMillihz != next.mode.targetMillihz) window?.preferRefresh(next.mode.targetMillihz)
        if (previous?.ticket != next.ticket || previous?.size != next.size || previous?.feed != next.feed) {
            configureOutput()
        }
    }

    private fun show(next: MonitorState) {
        val display = next.display?.id?.let(displays::display)
        if (display == null) {
            failed(next.ticket)
            return
        }
        val presentation = ProgramPresentation(activity, display, next.windowGeneration, next.hdrRequest, ::ready, ::lost)
        window = presentation
        presentation.setOnDismissListener { lost(presentation) }
        try {
            presentation.show()
        } catch (_: WindowManager.InvalidDisplayException) {
            failed(next.ticket)
        } catch (_: WindowManager.BadTokenException) {
            failed(next.ticket)
        } catch (_: SecurityException) {
            failed(next.ticket)
        }
    }

    private fun ready(presentation: ProgramPresentation, current: Surface, width: Int, height: Int) {
        val readyUs = MonitorOutput.nowUs()
        main.post {
            if (window !== presentation || !current.isValid) return@post
            val previous = surface
            val size = width to height
            if (previous === current && surfaceSize == size) return@post
            if (presentation.hdr != 0 && previous != null) {
                val currentTicket = state.value?.ticket ?: return@post
                send("surfaceReset") { put("ticket", ticket(currentTicket)) }
                return@post
            }
            surface = current
            surfaceSize = size
            surfaceReadyUs = readyUs
            if (presentation.hdr == 0) {
                surfaceReady(width, height, previous != null && previous !== current, 0)
                return@post
            }
            output.probe(current, presentation.hdr) { confirmed ->
                if (window !== presentation || surface !== current || !current.isValid) return@probe
                if (confirmed) surfaceReady(width, height, false, presentation.hdr)
                else state.value?.ticket?.let(::hdrFailed)
            }
        }
    }

    private fun surfaceReady(width: Int, height: Int, replaced: Boolean, hdr: Int) {
        val currentTicket = state.value?.ticket ?: return
        send("ready") {
            put("ticket", ticket(currentTicket))
            put("width", width)
            put("height", height)
            put("replaced", replaced)
            put("hdr", hdr)
        }
        if (target == null) configureOutput()
    }

    private fun lost(presentation: ProgramPresentation) {
        main.post {
            if (window === presentation) state.value?.ticket?.let(::failed)
        }
    }

    private fun failed(ticket: MonitorTicket) {
        if (state.value?.ticket != ticket) return
        send("failed") { put("ticket", ticket(ticket)) }
        main.post { discover(null) }
    }

    private fun hdrFailed(ticket: MonitorTicket) = send("hdrFailed") { put("ticket", ticket(ticket)) }

    private fun configureOutput() {
        detachOutput()
        val next = state.value ?: return
        val current = surface ?: return
        val readyUs = surfaceReadyUs ?: return
        if (next.size == null) return
        val attached = MonitorOutput.Target(
            current,
            next.viewport,
            next.hdrRequest,
            readyUs,
            submitted = { pts, dropped, sample -> submitted(next.ticket, pts, dropped, sample) },
            failed = {
                if (next.hdrRequest != 0) hdrFailed(next.ticket) else failed(next.ticket)
            },
        )
        target = attached
        when {
            !next.feed -> output.black(attached)
            next.pattern -> output.pattern(attached)
            software -> if (next.hdrRequest == 0) {
                softwareFrame(latestSoftwareFrame())
            } else {
                softwareSink(hdrSink(attached, next.hdrRequest, viewingCode(next.viewing)))
            }
            gpu -> gpuSink(hdrSink(attached, next.hdrRequest, viewingCode(next.viewing), shared = true))
        }
    }

    private fun hdrSink(attached: MonitorOutput.Target, hdr: Int, viewing: Int, shared: Boolean = false) =
        MonitorGpuSink(hdr, viewing) { rendered, timeUs, pixels, renderUs, offset ->
            if (rendered == project) {
                if (shared) output.shared(attached, timeUs, pixels, renderUs, viewing)
                else output.softwareHdr(attached, timeUs, pixels, offset)
            }
        }

    private fun submitted(
        ticket: MonitorTicket, timeUs: Long, dropped: Long, sample: MonitorSubmission,
    ) {
        send("submitted") {
            put("ticket", ticket(ticket))
            put("ptsUs", timeUs)
            put("dropped", dropped)
            put("sample", CoreJson.format.encodeToJsonElement(MonitorSubmission.serializer(), sample))
        }
        send("playhead") {
            put("ticket", ticket(ticket))
            put("clockUs", playheadUs())
        }
    }

    private fun detachOutput() {
        target?.valid = false
        target = null
        gpuSink(null)
        softwareSink(null)
    }

    private fun dismiss() {
        val previous = window
        window = null
        surface = null
        surfaceSize = null
        surfaceReadyUs = null
        detachOutput()
        if (previous != null) output.closeHdr()
        previous?.dismiss()
    }

    fun close() {
        closed = true
        dismiss()
        displays.stop()
        output.close()
        MonitorCore.close(handle)
    }

    private fun ticket(ticket: MonitorTicket) = CoreJson.format.encodeToJsonElement(MonitorTicket.serializer(), ticket)

    private fun viewingCode(name: String): Int = if (name == "srgb") VIEWING_SRGB else VIEWING_REFERENCE

    private companion object {
        const val OFF = "off"
        const val GRAPHICS_STAT = "summary.graphics"
        const val VIEWING_REFERENCE = 0
        const val VIEWING_SRGB = 1
    }
}
