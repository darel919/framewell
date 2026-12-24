package app.framewell.export

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.graphics.drawable.Icon
import kotlin.math.roundToInt

internal const val NOTIFICATION_ID = 4101

private const val CHANNEL_ID = "export"
private const val TITLE = "Exporting"
private const val PROGRESS_MAX = 100
private const val NO_PERCENT = -1
private const val CANCEL_REQUEST_CODE = 4102

internal class ExportNotifier(private val context: Context) {
    private val manager = context.getSystemService(NotificationManager::class.java)
    private var lastPercent = NO_PERCENT

    fun createChannel() {
        manager.createNotificationChannel(NotificationChannel(CHANNEL_ID, "Exports", NotificationManager.IMPORTANCE_LOW))
    }

    fun preparing(): Notification {
        lastPercent = NO_PERCENT
        return build(text = "Preparing export", percent = null)
    }

    fun update(state: ExportState) {
        val notification = when (state) {
            is ExportState.Running -> runningNotification(state) ?: return
            is ExportState.Paused -> pausedNotification(state)
            else -> return
        }
        manager.notify(NOTIFICATION_ID, notification)
    }

    private fun runningNotification(state: ExportState.Running): Notification? {
        val percent = (state.progress * PROGRESS_MAX).roundToInt()
        if (percent == lastPercent) return null
        lastPercent = percent
        return build(text = describe(state, percent), percent = percent)
    }

    private fun pausedNotification(state: ExportState.Paused): Notification {
        lastPercent = NO_PERCENT
        return build(text = state.reason, percent = null)
    }

    private fun describe(state: ExportState.Running, percent: Int): String {
        val eta = state.etaSeconds?.let { seconds -> " · ${formatEta(seconds)} left" }.orEmpty()
        val note = state.note?.let { " · $it" }.orEmpty()
        return "$percent%$eta$note"
    }

    private fun formatEta(seconds: Long): String = if (seconds >= 60) "${seconds / 60} min" else "$seconds s"

    private fun build(text: String, percent: Int?): Notification {
        val builder = Notification.Builder(context, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_sys_upload)
            .setContentTitle(TITLE)
            .setContentText(text)
            .setCategory(Notification.CATEGORY_PROGRESS)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
            .addAction(cancelAction())
        if (percent == null) {
            builder.setProgress(0, 0, true)
        } else {
            builder.setProgress(PROGRESS_MAX, percent, false)
        }
        return builder.build()
    }

    private fun cancelAction(): Notification.Action {
        val intent = PendingIntent.getService(
            context,
            CANCEL_REQUEST_CODE,
            ExportService.cancelIntent(context),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val icon = Icon.createWithResource(context, android.R.drawable.ic_menu_close_clear_cancel)
        return Notification.Action.Builder(icon, "Cancel", intent).build()
    }
}
