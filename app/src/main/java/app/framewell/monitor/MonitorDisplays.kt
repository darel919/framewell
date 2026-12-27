package app.framewell.monitor

import android.app.Activity
import android.app.KeyguardManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.hardware.display.DisplayManager
import android.os.Handler
import android.os.PowerManager
import android.view.Display
import android.view.ViewTreeObserver
import androidx.core.content.ContextCompat
import kotlin.math.roundToInt

internal class MonitorDisplays(
    private val activity: Activity,
    private val handler: Handler,
    private val changed: (Int?) -> Unit,
) : DisplayManager.DisplayListener {
    private val manager = activity.getSystemService(DisplayManager::class.java)
    private val keyguard = activity.getSystemService(KeyguardManager::class.java)
    private val power = activity.getSystemService(PowerManager::class.java)
    private val hostLayout = ViewTreeObserver.OnGlobalLayoutListener {
        if (lastHost != host) changed(null)
    }
    private val screen = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = changed(null)
    }
    private var lastHost: Int? = null

    val host: Int get() = activity.display?.displayId ?: Display.INVALID_DISPLAY
    val awake: Boolean get() = power?.isInteractive == true && keyguard?.isDeviceLocked != true

    fun start() {
        manager?.registerDisplayListener(this, handler)
        activity.window.decorView.viewTreeObserver.addOnGlobalLayoutListener(hostLayout)
        ContextCompat.registerReceiver(
            activity,
            screen,
            IntentFilter().apply {
                addAction(Intent.ACTION_SCREEN_OFF)
                addAction(Intent.ACTION_SCREEN_ON)
                addAction(Intent.ACTION_USER_PRESENT)
            },
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
    }

    fun stop() {
        activity.unregisterReceiver(screen)
        activity.window.decorView.viewTreeObserver.removeOnGlobalLayoutListener(hostLayout)
        manager?.unregisterDisplayListener(this)
    }

    fun externalReported(): Boolean = manager?.displays.orEmpty().any { it.isValid && it.displayId != host }

    fun presentations(): List<MonitorDisplay> {
        lastHost = host
        return manager?.getDisplays(DisplayManager.DISPLAY_CATEGORY_PRESENTATION).orEmpty()
            .filter { it.isValid && it.flags and Display.FLAG_PRESENTATION != 0 }
            .map(::information)
    }

    fun display(id: Int): Display? = manager?.getDisplay(id)?.takeIf(Display::isValid)

    private fun information(display: Display): MonitorDisplay {
        val mode = display.mode
        return MonitorDisplay(
            display.displayId,
            display.name,
            mode.physicalWidth,
            mode.physicalHeight,
            (mode.refreshRate * 1_000).roundToInt(),
            display.rotation,
            (display.hdrCapabilities?.supportedHdrTypes ?: intArrayOf()).sorted(),
            display.supportedModes.map { (it.refreshRate * 1_000).roundToInt() }.distinct(),
        )
    }

    override fun onDisplayAdded(displayId: Int) = changed(null)

    override fun onDisplayRemoved(displayId: Int) = changed(displayId)

    override fun onDisplayChanged(displayId: Int) = changed(null)
}
