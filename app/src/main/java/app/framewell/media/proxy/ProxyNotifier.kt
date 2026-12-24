package app.framewell.media.proxy

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.text.format.Formatter
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import app.framewell.R
import app.framewell.device.ProxyCandidate

internal class ProxyNotifier(private val context: Context) {
    private val manager = NotificationManagerCompat.from(context)

    fun ensureChannel() {
        manager.createNotificationChannel(
            NotificationChannel(CHANNEL_ID, CHANNEL_NAME, NotificationManager.IMPORTANCE_LOW),
        )
    }

    fun preparing(): Notification = ongoing("Preparing proxies", "Starting", percent = null)

    fun update(progress: ProxyProgress) {
        val percent = (progress.fraction * PERCENT_SCALE).toInt().coerceIn(0, PERCENT_SCALE.toInt())
        val text = if (progress.paused) PAUSED_TEXT else "$percent% of ${progress.name}"
        post(NOTIFICATION_ID, ongoing("Creating proxies", text, percent))
    }

    fun failed(name: String, reason: String?) {
        val notification = NotificationCompat.Builder(context, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_notify_error)
            .setContentTitle("Proxy failed for $name")
            .setContentText(reason ?: FAILED_TEXT)
            .setAutoCancel(true)
            .build()
        post(FAILED_NOTIFICATION_ID, notification)
    }

    fun cacheOverLimit(candidates: List<ProxyCandidate>) {
        val size = Formatter.formatShortFileSize(context, candidates.sumOf { it.bytes })
        val notification = NotificationCompat.Builder(context, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_sys_warning)
            .setContentTitle(context.getString(R.string.proxy_cache_over_limit_title))
            .setContentText(
                context.resources.getQuantityString(
                    R.plurals.proxy_cache_over_limit_detail,
                    candidates.size,
                    candidates.size,
                    size,
                ),
            )
            .setAutoCancel(true)
            .build()
        post(CACHE_LIMIT_NOTIFICATION_ID, notification)
    }

    private fun post(id: Int, notification: Notification) {
        val permission = ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS)
        val granted = Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU || permission == PackageManager.PERMISSION_GRANTED
        if (granted) manager.notify(id, notification)
    }

    private fun ongoing(title: String, text: String, percent: Int?): Notification =
        NotificationCompat.Builder(context, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_sys_download)
            .setContentTitle(title)
            .setContentText(text)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setProgress(PERCENT_SCALE.toInt(), percent ?: 0, percent == null)
            .build()

    companion object {
        const val NOTIFICATION_ID = 4101
        private const val FAILED_NOTIFICATION_ID = 4102
        private const val CACHE_LIMIT_NOTIFICATION_ID = 4103
        private const val CHANNEL_ID = "proxy-generation"
        private const val CHANNEL_NAME = "Proxy generation"
        private const val PAUSED_TEXT = "Paused while the device is under pressure"
        private const val FAILED_TEXT = "Framewell will not retry this file."
        private const val PERCENT_SCALE = 100f
    }
}
