package app.framewell.export

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.graphics.drawable.Icon
import app.framewell.R
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.ui.time.formatElapsed
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.put

internal const val NOTIFICATION_ID = 4101

private const val CHANNEL_ID = "export"
private const val PROGRESS_MAX = 100
private const val CANCEL_REQUEST_CODE = 4102

internal class ExportNotifier(private val context: Context) {
    private val manager = context.getSystemService(NotificationManager::class.java)
    private var lastPercent: Int? = null

    fun createChannel() {
        manager.createNotificationChannel(
            NotificationChannel(CHANNEL_ID, context.getString(R.string.export_notification_channel), NotificationManager.IMPORTANCE_LOW),
        )
    }

    fun clear() {
        manager.cancel(NOTIFICATION_ID)
    }

    fun preparing(): Notification {
        lastPercent = null
        return build(text = context.getString(R.string.export_preparing), percent = null)
    }

    fun update(state: ExportState) {
        val notification = when (state) {
            is ExportState.Running -> runningNotification(state) ?: return
            is ExportState.Paused -> pausedNotification(state)
            is ExportState.Blocked -> blockedNotification()
            else -> return
        }
        manager.notify(NOTIFICATION_ID, notification)
    }

    private fun blockedNotification(): Notification {
        lastPercent = null
        return build(text = context.getString(R.string.export_waiting_for_media), percent = null)
    }

    private fun runningNotification(state: ExportState.Running): Notification? {
        val notice = progressNotice(state, lastPercent) ?: return null
        lastPercent = notice.percent
        val percent = context.getString(R.string.export_progress_percent, notice.percent)
        val progress = notice.etaSeconds?.let { eta ->
            context.getString(R.string.export_progress_eta, percent, formatElapsed(eta))
        } ?: percent
        val text = notice.note?.takeIf(String::isNotBlank)?.let { "$progress · $it" } ?: progress
        return build(text = text, percent = notice.percent, imageSequence = state.imageSequence)
    }

    private fun pausedNotification(state: ExportState.Paused): Notification {
        lastPercent = null
        val failure = state.failure ?: return build(text = state.reason, percent = null)
        val builder = Notification.Builder(context, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_notify_error)
            .setContentTitle(failure.title)
            .setContentText(failure.detail)
            .setStyle(Notification.BigTextStyle().bigText(failure.detail))
            .setOnlyAlertOnce(true)
            .addAction(retryAction(false, R.string.renderer_retry))
        if (failure.offersSwitch) builder.addAction(retryAction(true, R.string.renderer_switch_software))
        return builder.build()
    }

    private fun retryAction(software: Boolean, label: Int): Notification.Action {
        val action = PendingIntent.getForegroundService(
            context,
            label,
            ExportService.retryIntent(context, software),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val icon = Icon.createWithResource(context, android.R.drawable.ic_popup_sync)
        return Notification.Action.Builder(icon, context.getString(label), action).build()
    }

    private fun build(text: String, percent: Int?, imageSequence: Boolean = false): Notification {
        val builder = Notification.Builder(context, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_sys_upload)
            .setContentTitle(context.getString(R.string.export_notifier_title))
            .setContentText(text)
            .setCategory(Notification.CATEGORY_PROGRESS)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
            .addAction(cancelAction(imageSequence))
        if (percent == null) {
            builder.setProgress(0, 0, true)
        } else {
            builder.setProgress(PROGRESS_MAX, percent, false)
        }
        return builder.build()
    }

    private fun cancelAction(imageSequence: Boolean): Notification.Action {
        val intent = PendingIntent.getService(
            context,
            CANCEL_REQUEST_CODE,
            ExportService.cancelIntent(context),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val icon = Icon.createWithResource(context, android.R.drawable.ic_menu_close_clear_cancel)
        val label = context.getString(if (imageSequence) R.string.export_image_pause else R.string.export_cancel)
        return Notification.Action.Builder(icon, label, intent).build()
    }
}

@Serializable
private data class RunningNotice(val percent: Int, val etaSeconds: Long?, val note: String?)

private fun progressNotice(state: ExportState.Running, lastPercent: Int?): RunningNotice? {
    val reply = askCore("export", "progressNotice") {
        put("progress", state.progress)
        put("etaSeconds", state.etaSeconds)
        put("note", state.note)
        put("lastPercent", lastPercent)
    }
    if (reply is JsonNull) return null
    return CoreJson.format.decodeFromJsonElement(RunningNotice.serializer(), reply)
}
