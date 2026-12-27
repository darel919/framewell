package app.framewell.media.source

import android.media.MediaCodecInfo
import android.media.MediaCodecList
import android.media.MediaFormat
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

internal object DecoderSupportProbe {
    private val tenBitProfiles: Map<String, Set<Int>> = mapOf(
        MediaFormat.MIMETYPE_VIDEO_HEVC to setOf(
            MediaCodecInfo.CodecProfileLevel.HEVCProfileMain10,
            MediaCodecInfo.CodecProfileLevel.HEVCProfileMain10HDR10,
            MediaCodecInfo.CodecProfileLevel.HEVCProfileMain10HDR10Plus,
        ),
        MediaFormat.MIMETYPE_VIDEO_AV1 to setOf(
            MediaCodecInfo.CodecProfileLevel.AV1ProfileMain10,
            MediaCodecInfo.CodecProfileLevel.AV1ProfileMain10HDR10,
            MediaCodecInfo.CodecProfileLevel.AV1ProfileMain10HDR10Plus,
        ),
    )

    private val cachedReports: JsonArray by lazy {
        runCatching {
            buildJsonArray {
                tenBitProfiles.keys.forEach { mime -> add(reportFor(mime)) }
            }
        }.getOrElse { JsonArray(emptyList()) }
    }

    fun reports(): JsonArray = cachedReports

    private fun reportFor(mime: String): JsonObject = buildJsonObject {
        put("mime", mime)
        put(
            "decoders",
            buildJsonArray {
                decodersFor(mime).forEach { add(decoderReport(it, mime)) }
            },
        )
    }

    private fun decodersFor(mime: String): List<MediaCodecInfo> =
        MediaCodecList(MediaCodecList.REGULAR_CODECS).codecInfos
            .filter { !it.isEncoder && mime in it.supportedTypes }

    private fun decoderReport(info: MediaCodecInfo, mime: String): JsonObject = buildJsonObject {
        val profiles = tenBitProfiles.getValue(mime)
        put("hardware", info.isHardwareAccelerated)
        put("tenBit", info.getCapabilitiesForType(mime).profileLevels.any { it.profile in profiles })
    }
}
