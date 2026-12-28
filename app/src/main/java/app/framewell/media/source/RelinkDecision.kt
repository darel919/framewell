package app.framewell.media.source

import app.framewell.engine.askCore
import app.framewell.model.Media
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal fun needsContentHash(media: Media, candidate: SourceInfo): Boolean =
    decideRelink("relinkNeedsContentHash", media, candidate, contentHash = null)

internal fun isSameSource(media: Media, candidate: SourceInfo, contentHash: String?): Boolean =
    decideRelink("relinkMatches", media, candidate, contentHash)

internal fun mediaFingerprint(
    edgeHash: String,
    modifiedMs: Long,
    selectedVideoTrackIndex: Int? = null,
): String = buildString {
    append(edgeHash)
    append('|')
    append(modifiedMs)
    selectedVideoTrackIndex?.let {
        append("|videoTrack=")
        append(it)
    }
}

private fun decideRelink(
    op: String,
    media: Media,
    candidate: SourceInfo,
    contentHash: String?,
): Boolean = askCore("media", op) {
    put(
        "media",
        buildJsonObject {
            put("name", media.name)
            put("sizeBytes", media.sizeBytes)
            put("modifiedMs", media.modifiedMs)
            put("edgeHash", media.edgeHash)
        },
    )
    put(
        "candidate",
        buildJsonObject {
            put("name", candidate.name)
            put("sizeBytes", candidate.sizeBytes)
            put("modifiedMs", candidate.modifiedMs)
            put("virtual", candidate.virtual)
        },
    )
    contentHash?.let { put("contentHash", it) }
}.jsonPrimitive.boolean
