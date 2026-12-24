package app.framewell.ui.export

import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.net.Uri

private const val FALLBACK_MIME = "*/*"

internal fun viewIntent(context: Context, uri: Uri): Intent = Intent(Intent.ACTION_VIEW)
    .setDataAndType(uri, mimeOf(context, uri))
    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)

internal fun shareIntent(context: Context, uri: Uri): Intent {
    val send = Intent(Intent.ACTION_SEND)
        .setType(mimeOf(context, uri))
        .putExtra(Intent.EXTRA_STREAM, uri)
        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    send.clipData = ClipData.newRawUri(null, uri)
    return Intent.createChooser(send, null)
}

private fun mimeOf(context: Context, uri: Uri): String = context.contentResolver.getType(uri) ?: FALLBACK_MIME
