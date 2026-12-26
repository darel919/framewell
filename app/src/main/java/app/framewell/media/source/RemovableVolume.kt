package app.framewell.media.source

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract

private const val EXTERNAL_STORAGE_AUTHORITY = "com.android.externalstorage.documents"
private const val PRIMARY_VOLUME = "primary"

internal fun Uri.isOnRemovableVolume(context: Context): Boolean =
    authority == EXTERNAL_STORAGE_AUTHORITY &&
        DocumentsContract.isDocumentUri(context, this) &&
        DocumentsContract.getDocumentId(this).substringBefore(':') != PRIMARY_VOLUME
