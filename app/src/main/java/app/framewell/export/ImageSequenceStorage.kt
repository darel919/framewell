package app.framewell.export

import android.content.ContentResolver
import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.Bundle
import android.os.StatFs
import android.os.storage.StorageManager
import android.provider.MediaStore
import app.framewell.R
import java.io.File
import java.io.IOException
import org.json.JSONObject

internal class ImageSequenceStorage(
    private val context: Context,
    private val relativePath: String,
) {
    private val resolver = context.contentResolver
    private val collection = MediaStore.Images.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)
    private val copier = DestinationCopier(context)

    fun invoke(request: JSONObject): Any? = when (request.getString("op")) {
        "space" -> space()
        "find" -> find(request.getString("name"))
        "create" -> create(request.getString("name"))
        "row" -> row(uriOf(request))
        "copy" -> mutation(request) { copier.writeSynced(File(request.getString("path")), it) }
        "rename" -> mutation(request) {
            update(it, ContentValues().apply { put(DISPLAY_NAME, request.getString("name")) })
        }
        "publish" -> mutation(request) { update(it, ContentValues().apply { put(IS_PENDING, 0) }) }
        "discard" -> mutation(request) {
            check(resolver.delete(it, pendingQuery()) == 1) { context.getString(R.string.image_storage_pending_removed) }
        }
        else -> error(context.getString(R.string.image_storage_unknown_op))
    }

    private fun space(): JSONObject {
        val root = context.getSystemService(StorageManager::class.java)?.primaryStorageVolume?.directory
            ?: throw IOException(context.getString(R.string.image_storage_primary_unavailable))
        check(File(root, relativePath).isDirectory) { context.getString(R.string.image_storage_folder_unavailable) }
        return JSONObject()
            .put("local", StatFs(context.filesDir.path).availableBytes)
            .put("destination", StatFs(root.path).availableBytes)
    }

    private fun find(name: String): String? {
        val args = ownerQuery().apply {
            putInt(MediaStore.QUERY_ARG_MATCH_PENDING, MediaStore.MATCH_ONLY)
            putString(ContentResolver.QUERY_ARG_SQL_SELECTION, "$OWNER = ? AND $PATH = ? AND $DISPLAY_NAME = ?")
            putStringArray(ContentResolver.QUERY_ARG_SQL_SELECTION_ARGS, arrayOf(context.packageName, relativePath, name))
        }
        val cursor = resolver.query(collection, arrayOf(MediaStore.MediaColumns._ID), args, null)
            ?: throw IOException(context.getString(R.string.image_storage_lookup_failed))
        return cursor.use {
            if (!it.moveToFirst()) return@use null
            val uri = ContentUris.withAppendedId(collection, it.getLong(0)).toString()
            check(!it.moveToNext()) { context.getString(R.string.image_storage_duplicate_rows) }
            uri
        }
    }

    private fun create(name: String): String {
        val values = ContentValues().apply {
            put(DISPLAY_NAME, name)
            put(PATH, relativePath)
            put(MediaStore.MediaColumns.MIME_TYPE, "image/png")
            put(IS_PENDING, 1)
        }
        return resolver.insert(collection, values)?.toString()
            ?: throw IOException(context.getString(R.string.image_storage_insert_failed))
    }

    private fun row(uri: Uri): JSONObject? {
        val cursor = resolver.query(uri, arrayOf(DISPLAY_NAME, IS_PENDING), ownerQuery(), null)
            ?: throw IOException(context.getString(R.string.image_storage_state_unreported))
        return cursor.use {
            if (!it.moveToFirst()) return@use null
            JSONObject().put("name", it.getString(0)).put("pending", it.getInt(1) == 1)
        }
    }

    private fun mutation(request: JSONObject, action: (Uri) -> Unit): Any? {
        val uri = uriOf(request)
        check(row(uri)?.getBoolean("pending") == true) { context.getString(R.string.image_storage_not_confirmed) }
        action(uri)
        return null
    }

    private fun update(uri: Uri, values: ContentValues) {
        check(resolver.update(uri, values, pendingQuery()) == 1) { context.getString(R.string.image_storage_update_failed) }
    }

    private fun uriOf(request: JSONObject): Uri = Uri.parse(request.getString("uri")).also { uri ->
        check(uri.authority == collection.authority && uri.pathSegments.dropLast(1) == collection.pathSegments &&
            uri.lastPathSegment?.toLongOrNull() != null) { context.getString(R.string.image_storage_invalid_uri) }
    }

    private fun ownerQuery(): Bundle = pendingQuery().apply {
        putString(ContentResolver.QUERY_ARG_SQL_SELECTION, "$OWNER = ? AND $PATH = ?")
        putStringArray(ContentResolver.QUERY_ARG_SQL_SELECTION_ARGS, arrayOf(context.packageName, relativePath))
    }

    private fun pendingQuery(): Bundle = Bundle().apply {
        putInt(MediaStore.QUERY_ARG_MATCH_PENDING, MediaStore.MATCH_INCLUDE)
    }

    private companion object {
        const val OWNER = MediaStore.MediaColumns.OWNER_PACKAGE_NAME
        const val PATH = MediaStore.MediaColumns.RELATIVE_PATH
        const val DISPLAY_NAME = MediaStore.MediaColumns.DISPLAY_NAME
        const val IS_PENDING = MediaStore.MediaColumns.IS_PENDING
    }
}
