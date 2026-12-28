package app.framewell.media

import android.app.ForegroundServiceStartNotAllowedException
import android.app.Notification
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.util.Log
import androidx.core.content.ContextCompat
import app.framewell.FramewellApp
import app.framewell.device.DeviceBenchmark
import app.framewell.engine.CoreJson
import app.framewell.diagnostics.LogLevel
import app.framewell.device.PressureSampler
import app.framewell.device.StorageHousekeeper
import app.framewell.device.storage.CleanupPreferences
import app.framewell.media.proxy.JobEncoder
import app.framewell.media.proxy.ProxyCacheLimit
import app.framewell.media.proxy.ProxyJob
import app.framewell.media.proxy.ProxyLayout
import app.framewell.media.proxy.ProxyNotifier
import app.framewell.media.proxy.ProxyQueue
import app.framewell.media.proxy.ProxyRunner
import app.framewell.media.proxy.ProxyTranscoder
import app.framewell.media.source.mediaFingerprint
import app.framewell.model.MediaColour
import app.framewell.model.Media
import app.framewell.model.MediaKind
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File

class ProxyService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private lateinit var layout: ProxyLayout
    private lateinit var notifier: ProxyNotifier
    private lateinit var sampler: PressureSampler
    private var drainer: Job? = null
    private var wakeRequested = false

    override fun onCreate() {
        super.onCreate()
        layout = ProxyLayout(cacheDir)
        notifier = ProxyNotifier(this)
        notifier.ensureChannel()
        sampler = PressureSampler(applicationContext).also { it.start(scope) }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        promote(notifier.preparing())
        wakeRequested = true
        if (drainer?.isActive != true) drainer = scope.launch { drainUntilIdle() }
        return START_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        drainer?.cancel()
        stopSelf()
    }

    override fun onDestroy() {
        scope.cancel()
        sampler.stop()
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private suspend fun drainUntilIdle() {
        val height = withContext(Dispatchers.IO) { proxyHeight() }
        val runner = ProxyRunner(
            queue = ProxyQueue(layout.queueFile),
            layout = layout,
            encoder = JobEncoder(
                transcoder = ProxyTranscoder(applicationContext, height),
                layout = layout,
                pressure = sampler.pressure,
                responses = sampler.activeResponses,
                report = notifier::update,
                diagnostic = { message ->
                    (application as FramewellApp).diagnostics.record(LogLevel.INFO, "proxy", message)
                },
            ),
            notifier = notifier,
            cacheLimit = ProxyCacheLimit(StorageHousekeeper(applicationContext), notifier, CleanupPreferences(applicationContext)),
            completions = completions,
        )
        do {
            wakeRequested = false
            runner.drain()
        } while (wakeRequested)
        stopSelf()
    }

    private fun proxyHeight(): Int = DeviceBenchmark(applicationContext).profile()?.proxyHeight ?: FALLBACK_PROXY_HEIGHT

    private fun promote(notification: Notification) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.BAKLAVA) {
            startForeground(
                ProxyNotifier.NOTIFICATION_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROCESSING,
            )
        } else {
            startForeground(ProxyNotifier.NOTIFICATION_ID, notification)
        }
    }

    companion object {
        private const val TAG = "ProxyService"
        private const val FALLBACK_PROXY_HEIGHT = 720
        private const val COMPLETION_BUFFER = 16

        private val appScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
        private val completions = MutableSharedFlow<Pair<String, String>>(extraBufferCapacity = COMPLETION_BUFFER)

        val completed: SharedFlow<Pair<String, String>> = completions.asSharedFlow()

        fun enqueue(context: Context, projectDir: File, media: Media) {
            require(media.id.isNotBlank()) { "Media needs a core-assigned id before it can be proxied" }
            if (media.kind != MediaKind.video || media.durationUs <= 0L) return
            val selectedTrackIndex = media.selectedVideoTrackIndex ?: return
            val videoTracks = media.videoTracks.filter { it.mime.startsWith("video/") }
            if (videoTracks.none { it.index == selectedTrackIndex }) return
            val firstVideoTrackIndex = videoTracks.firstOrNull()?.index ?: return
            val app = context.applicationContext
            val job = ProxyJob(
                mediaId = media.id,
                name = media.name,
                sourceUri = media.uri,
                projectDir = projectDir.path,
                durationUs = media.durationUs,
                sourceHeight = media.height,
                selectedVideoTrackIndex = selectedTrackIndex,
                firstVideoTrackIndex = firstVideoTrackIndex,
                frameRate = media.frameRate?.let { rate -> rate.num.toDouble() / rate.den },
                sourceFingerprint = mediaFingerprint(media.edgeHash, media.modifiedMs, selectedTrackIndex),
                sourceColour = media.colour?.let { CoreJson.format.encodeToJsonElement(MediaColour.serializer(), it) },
            )
            appScope.launch {
                queueFor(app).add(job)
                start(app)
            }
        }

        fun resume(context: Context) {
            val app = context.applicationContext
            appScope.launch {
                if (!queueFor(app).isEmpty()) start(app)
            }
        }

        fun enforceCacheLimit(context: Context) {
            val app = context.applicationContext
            appScope.launch {
                val notifier = ProxyNotifier(app).also { it.ensureChannel() }
                ProxyCacheLimit(StorageHousekeeper(app), notifier, CleanupPreferences(app)).enforce()
            }
        }

        private fun queueFor(context: Context): ProxyQueue = ProxyQueue(ProxyLayout(context.cacheDir).queueFile)

        private fun start(context: Context) {
            try {
                ContextCompat.startForegroundService(context, Intent(context, ProxyService::class.java))
            } catch (error: ForegroundServiceStartNotAllowedException) {
                Log.w(TAG, "Proxy queue stays pending until the app can start a foreground service", error)
            }
        }
    }
}
