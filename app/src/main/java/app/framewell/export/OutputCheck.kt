package app.framewell.export

import android.content.Context
import app.framewell.R
import app.framewell.engine.CoreException
import app.framewell.engine.CoreJson
import app.framewell.media.writeAtomically
import app.framewell.model.Project
import java.io.File
import kotlinx.coroutines.CancellationException
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

private const val US_PER_SECOND = 1_000_000.0
private const val US_PER_MILLI = 1_000.0

internal class OutputRejected(message: String, val hold: IssueHold? = null) : Exception(message)

internal object OutputCheck {
    suspend fun requireValid(
        context: Context,
        file: File,
        expectation: OutputExpectation,
        reportFile: File,
        encoder: JsonElement? = null,
        faults: JsonArray = JsonArray(emptyList()),
        compatibilityProject: Project? = null,
    ): String? {
        val report = try {
            val timeline = OutputProbe.ofFile(file, !expectation.audioOnly, encoder, faults)
            OutputIntegrity.report(expectation, timeline, compatibilityProject)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (_: Exception) {
            recordFailure(reportFile, expectation, encoder)
            throw OutputRejected(
                "${context.getString(R.string.check_inspection_failed)} ${affected(context, expectation.range, expectation.route)} ${context.getString(R.string.check_retry)} ${recoveryAction(context, "retryAfterFix")}",
            )
        }
        val packetReport = if (expectation.snapshotSha256 == null) report else buildJsonObject {
            report.forEach { (key, value) -> put(key, value) }
            put("evidencePacket", evidencePacket(context, report, expectation))
        }
        reportFile.writeAtomically { it.writeText(packetReport.toString()) }
        val issue = report.getValue("issue")
        if (issue != JsonNull) {
            val finding = CoreJson.format.decodeFromJsonElement(IntegrityIssue.serializer(), issue)
            val hold = CoreJson.format.decodeFromJsonElement(IssueHold.serializer(), issue.jsonObject.getValue("hold"))
            val range = hold.range ?: expectation.range
            val route = hold.route ?: expectation.route
            throw OutputRejected(issueText(context, finding, hold, range, route), hold)
        }
        return when (report["lossy"]?.jsonObject?.get("verdict")?.jsonPrimitive?.contentOrNull) {
            "unqualified" -> context.getString(R.string.check_lossy_unqualified)
            "unmeasured", "unavailable" -> context.getString(R.string.check_lossy_unmeasured)
            "exceeded" -> context.getString(R.string.check_lossy_exceeded)
            else -> null
        }
    }

    private fun evidencePacket(
        context: Context,
        report: kotlinx.serialization.json.JsonObject,
        expectation: OutputExpectation,
    ) =
        buildJsonObject {
            put("schemaVersion", 2)
            put("fixtureId", "unavailable")
            put("projectSnapshotSha256", expectation.snapshotSha256 ?: "unavailable")
            put("codeRevision", "unavailable")
            put("appVersion", expectation.appVersion ?: "unavailable")
            put("sequenceId", expectation.sequenceId ?: "unavailable")
            put("policyRevision", expectation.policyRevision ?: "unavailable")
            put("decoderEvidence", report["decode"] ?: JsonNull)
            put("frameEvidence", report["frameEvidence"] ?: JsonNull)
            put("firstFrameEvidence", report["firstFrameEvidence"] ?: JsonNull)
            put("backend", report["route"] ?: JsonNull)
            put("surfaceFormats", report["android"] ?: JsonNull)
            put("transformOrder", report["renderDecision"] ?: JsonNull)
            put("target", report["target"] ?: JsonNull)
            put("metadataDisclosureCode", report["metadataDisclosure"] ?: JsonNull)
            put("metadataDisclosure", metadataDisclosure(context, report["metadataDisclosure"]))
            put("dynamicMetadataDisclosureCode", report["dynamicMetadataDisclosure"] ?: JsonNull)
            put("dynamicMetadataDisclosure", metadataDisclosure(context, report["dynamicMetadataDisclosure"]))
            putJsonArray("sourceFacts") { expectation.sourceFacts.forEach { add(it) } }
            put("errors", report["issue"] ?: JsonNull)
            put("numericQualitySummary", JsonNull)
            put("measurementMethod", "outputIntegrityAndContainerProbe")
            put("measurementResult", report["decision"] ?: JsonNull)
            put("lossyMeasurement", report["lossy"] ?: JsonNull)
            put("rawTables", report["file"] ?: JsonNull)
            put("capturesStatus", "notCaptured")
            put("reproductionCommandsStatus", "notAvailable")
            put("exportReport", report)
        }

    private fun metadataDisclosure(context: Context, code: JsonElement?): JsonElement {
        val key = (code as? JsonPrimitive)?.contentOrNull ?: return JsonNull
        val resource = when (key) {
            "contentLightMeasuredOnEveryPqFrameOnly" -> R.string.export_metadata_disclosure
            "dynamicMetadataNotCarried" -> R.string.export_dynamic_metadata_disclosure
            else -> return JsonNull
        }
        return JsonPrimitive(context.getString(resource))
    }

    fun recordFailure(reportFile: File, expectation: OutputExpectation, encoder: JsonElement? = null) {
        val report = buildJsonObject {
            put("expectation", CoreJson.format.encodeToJsonElement(OutputExpectation.serializer(), expectation))
            put("decision", "hold")
            put("failureCode", "outputInspectionFailed")
            put("frameEvidence", (encoder as? JsonObject)?.get("frameEvidence") ?: JsonNull)
        }
        reportFile.writeAtomically { it.writeText(report.toString()) }
    }

    private fun describe(context: Context, issue: IntegrityIssue): String = when (issue) {
        is IntegrityIssue.FrameCount ->
            context.getString(R.string.check_frame_count, issue.found, issue.expected)
        is IntegrityIssue.RepeatedFrame ->
            context.getString(R.string.check_repeated_frame, seconds(issue.atUs))
        is IntegrityIssue.OffGridFrame ->
            context.getString(R.string.check_off_grid, seconds(issue.atUs), millis(issue.offsetUs), millis(issue.frameUs))
        is IntegrityIssue.Duration ->
            context.getString(R.string.check_duration, seconds(issue.actualUs), seconds(issue.plannedUs))
        is IntegrityIssue.Raster -> context.getString(
            R.string.check_raster,
            issue.found.width,
            issue.found.height,
            issue.expected.width,
            issue.expected.height,
        )
        IntegrityIssue.Delivery -> context.getString(R.string.check_delivery_summary)
        is IntegrityIssue.RequiredStage -> context.getString(
            R.string.check_required_stage,
            stageLabel(context, issue.stage),
            issue.clipId,
            routeLabel(context, issue.renderer),
        )
        IntegrityIssue.AudioMissing -> context.getString(R.string.check_audio_missing)
        is IntegrityIssue.AudioChannels ->
            context.getString(R.string.check_audio_channels, issue.found, issue.expected)
        is IntegrityIssue.AudioStart ->
            context.getString(R.string.check_audio_start, millis(issue.offsetUs), millis(issue.limitUs))
        is IntegrityIssue.AudioEnd ->
            context.getString(R.string.check_audio_end, millis(issue.offsetUs), millis(issue.limitUs))
        is IntegrityIssue.AudioGap ->
            context.getString(R.string.check_audio_gap, millis(issue.gapUs), seconds(issue.atUs))
        is IntegrityIssue.AudioOrder ->
            context.getString(R.string.check_audio_order, seconds(issue.atUs))
    }

    private fun evidenceFacts(context: Context, hold: IssueHold): String = context.getString(
        R.string.check_evidence,
        fieldLabel(context, hold.field),
        valueLabel(context, hold.expected),
        valueLabel(context, hold.observed),
        sourceLabel(context, hold.source),
    )

    private fun affected(context: Context, range: ExportRange, route: String): String =
        context.getString(
            R.string.check_affected,
            seconds(range.startUs),
            seconds(range.endUs),
            routeLabel(context, route),
        )

    private fun recoveryAction(context: Context, recovery: String): String = context.getString(
        when (recovery) {
            "chooseSequenceTarget" -> R.string.check_recovery_sequence_target
            "chooseDelivery" -> R.string.check_recovery_delivery
            "chooseRenderer" -> R.string.check_recovery_renderer
            "reviseSource" -> R.string.check_recovery_source
            else -> R.string.check_recovery_retry
        },
    )

    private fun fieldLabel(context: Context, code: String): String = context.getString(
        when (code) {
            "container" -> R.string.check_field_container
            "frameTiming" -> R.string.check_field_frame_timing
            "duration" -> R.string.check_field_duration
            "raster" -> R.string.check_field_raster
            "audio" -> R.string.check_field_audio
            "audioChannels" -> R.string.check_field_audio_channels
            "audioStart" -> R.string.check_field_audio_start
            "audioEnd" -> R.string.check_field_audio_end
            "audioGap" -> R.string.check_field_audio_gap
            "audioOrder" -> R.string.check_field_audio_order
            "sampleCount", "decodedSampleCount" -> R.string.check_field_sample_count
            "codec", "videoMime" -> R.string.check_field_codec
            "hdrMode" -> R.string.check_field_hdr_mode
            "height" -> R.string.check_field_height
            "width" -> R.string.check_field_width
            "decode", "decodedPts", "firstDecodedPts", "lastDecodedPts" -> R.string.check_field_decode
            "decoderFormat" -> R.string.check_field_decoder_format
            "video" -> R.string.check_field_video
            "requiredEffect" -> R.string.check_field_effects
            "displayRotation" -> R.string.check_field_rotation
            "codecHeader" -> R.string.check_field_codec_header
            "depth" -> R.string.check_field_depth
            "profile" -> R.string.check_field_profile
            "subsampling" -> R.string.check_field_subsampling
            "primaries" -> R.string.check_field_primaries
            "transfer" -> R.string.check_field_transfer
            "matrix" -> R.string.check_field_matrix
            "range" -> R.string.check_field_range
            "standard" -> R.string.check_field_standard
            "contentLight" -> R.string.check_field_content_light
            "hdrMetadata" -> R.string.check_field_hdr_metadata
            "deliveryTarget" -> R.string.check_field_delivery_target
            "config" -> R.string.check_field_config
            "colourTarget" -> R.string.check_field_colour_target
            "colourPolicy" -> R.string.check_field_colour_policy
            "hdrOutputTransform" -> R.string.check_field_hdr_output_transform
            "sourceTransfer" -> R.string.check_field_source_transfer
            "sourceContent" -> R.string.check_field_source_content
            "backgroundMatte" -> R.string.check_field_background_matte
            "lutRecord" -> R.string.check_field_lut_record
            "lutTexture" -> R.string.check_field_lut_texture
            "stillHdr" -> R.string.check_field_still_hdr
            "sourceInterpretation" -> R.string.check_field_source_interpretation
            "renderer" -> R.string.check_field_renderer
            "encoder" -> R.string.check_field_encoder
            "referenceTone" -> R.string.check_field_reference_tone
            else -> R.string.check_field_unknown
        },
    )

    internal fun stageLabel(context: Context, code: String): String = context.getString(
        when (code) {
            "geometry" -> R.string.check_stage_geometry
            "opacity" -> R.string.check_stage_opacity
            "fade" -> R.string.check_stage_fade
            "grade" -> R.string.check_stage_grade
            "curve" -> R.string.check_stage_curve
            "lut" -> R.string.check_stage_lut
            "conversionLut" -> R.string.check_stage_conversion_lut
            "appleLog2" -> R.string.check_stage_apple_log2
            "chromaKey" -> R.string.check_stage_chroma_key
            "mask" -> R.string.check_stage_mask
            "grain" -> R.string.check_stage_grain
            "transition" -> R.string.check_stage_transition
            else -> R.string.check_value_unknown
        },
    )

    private fun sourceLabel(context: Context, source: JsonElement): String {
        val segment = (source as? JsonObject)?.get("segment")?.jsonPrimitive?.contentOrNull
        if (segment != null) return context.getString(R.string.check_source_segment, segment)
        val code = (source as? JsonPrimitive)?.contentOrNull.orEmpty()
        return context.getString(sourceResource(code))
    }

    private fun sourceResource(code: String): Int = when (code) {
        "file" -> R.string.check_source_file
        "container" -> R.string.check_source_container
        "mp4SampleTable" -> R.string.check_source_mp4_sample_table
        "media3Encoder" -> R.string.check_source_media3_encoder
        "media3Fallback" -> R.string.check_source_media3_fallback
        "decoder" -> R.string.check_source_decoder
        "sampleDescription" -> R.string.check_source_sample_description
        "bitstream" -> R.string.check_source_bitstream
        "androidMediaFormat" -> R.string.check_source_android_format
        "renderFaultLedger" -> R.string.check_source_render_faults
        "containerOrBitstream" -> R.string.check_source_container_or_bitstream
        "contradictory" -> R.string.check_source_contradictory
        "encodedVideo" -> R.string.check_source_encoded_video
        "encodedAudio" -> R.string.check_source_encoded_audio
        "exportPlan" -> R.string.check_source_export_plan
        "sequencePolicy" -> R.string.check_source_sequence_policy
        "sourceMedia" -> R.string.check_source_source_media
        "encoderCatalog" -> R.string.check_source_encoder_catalog
        "rendererAvailability" -> R.string.check_source_renderer
        else -> R.string.check_source_unknown
    }

    private fun valueLabel(context: Context, value: JsonElement): String {
        val item = value as? JsonObject ?: return context.getString(R.string.check_value_unknown)
        val kind = item["kind"]?.jsonPrimitive?.contentOrNull ?: return context.getString(R.string.check_value_unknown)
        val content = (item["value"] as? JsonPrimitive)?.contentOrNull
            ?: return context.getString(R.string.check_value_unknown)
        return when (kind) {
            "code" -> context.getString(valueResource(content))
            "number", "text" -> content
            else -> context.getString(R.string.check_value_unknown)
        }
    }

    private fun valueResource(code: String): Int = when (code) {
        "unavailable" -> R.string.check_value_unavailable
        "unspecified" -> R.string.check_value_unspecified
        "unsupported" -> R.string.check_value_unsupported
        "constantFormat" -> R.string.check_value_constant_format
        "changedFormat" -> R.string.check_value_changed_format
        "codedSequenceHeader" -> R.string.check_value_coded_header
        "inspectableMp4" -> R.string.check_value_inspectable_mp4
        "decodedStream" -> R.string.check_value_decoded_stream
        "decodeFailed" -> R.string.check_value_decode_failed
        "codedTrack" -> R.string.check_value_coded_track
        "allEffectsCompleted" -> R.string.check_value_effects_completed
        "faulted" -> R.string.check_value_faulted
        "explicitTarget" -> R.string.check_value_explicit_target
        "explicitTransform" -> R.string.check_value_explicit_transform
        "unresolved" -> R.string.check_value_unresolved
        "unset" -> R.string.check_value_unset
        "supported" -> R.string.check_value_supported
        "available" -> R.string.check_value_available
        "resolved" -> R.string.check_value_resolved
        "consistent" -> R.string.check_value_consistent
        "mixed" -> R.string.check_value_mixed
        "valid" -> R.string.check_value_valid
        "hdrCapable" -> R.string.check_value_hdr_capable
        "nativeVideoEncoder" -> R.string.check_value_native_video_encoder
        "profileAndLayout" -> R.string.check_value_profile_layout
        "nativeAudioRoute" -> R.string.check_value_native_audio_route
        "notUsed" -> R.string.check_value_not_used
        "present" -> R.string.check_value_present
        "ascending" -> R.string.check_value_ascending
        "outOfOrder" -> R.string.check_value_out_of_order
        "absent" -> R.string.check_value_absent
        "none" -> R.string.check_value_none
        "metadataPresent" -> R.string.check_value_metadata_present
        "omitUnverifiedLight" -> R.string.check_value_omit_light
        "omitUnverifiedMetadata" -> R.string.check_value_omit_metadata
        "sameCodedConfig" -> R.string.check_value_same_config
        "differentCodedConfig" -> R.string.check_value_different_config
        "bt709" -> R.string.check_value_bt709
        "bt2020" -> R.string.check_value_bt2020
        "bt2020Ncl" -> R.string.check_value_bt2020_ncl
        "sdr" -> R.string.check_value_sdr
        "pq" -> R.string.check_value_pq
        "hlg" -> R.string.check_value_hlg
        "limited" -> R.string.check_value_limited
        "full" -> R.string.check_value_full
        "uniqueTimestamps" -> R.string.check_value_unique_timestamps
        "float16" -> R.string.check_value_float16
        else -> R.string.check_value_unknown
    }

    fun holdOf(element: JsonElement?): IssueHold? = element?.let {
        runCatching { CoreJson.format.decodeFromJsonElement(IssueHold.serializer(), it) }.getOrNull()
    }

    fun assemblyRefusal(context: Context, failure: CoreException, range: ExportRange, route: String): OutputRejected? {
        val reported = runCatching { CoreJson.format.parseToJsonElement(failure.message.orEmpty()).jsonObject }.getOrNull()
            ?: return null
        if (reported["type"]?.jsonPrimitive?.contentOrNull != "delivery") return null
        val hold = holdOf(reported["hold"]) ?: return null
        return OutputRejected(issueText(context, IntegrityIssue.Delivery, hold, hold.range ?: range, hold.route ?: route), hold)
    }

    fun heldHeadline(context: Context, hold: IssueHold): String = context.getString(
        R.string.export_held_fields,
        fieldLabel(context, hold.field),
        valueLabel(context, hold.expected),
        valueLabel(context, hold.observed),
    )

    fun nativeHoldMessage(context: Context, held: JsonObject, range: ExportRange, route: String): String {
        val code = held.getValue("code").jsonPrimitive.content
        val issue = held["issue"]?.let { CoreJson.format.decodeFromJsonElement(IntegrityIssue.serializer(), it) }
            ?: return routeHoldMessage(context, code, held["hold"]?.jsonObject, range, route)
        val hold = CoreJson.format.decodeFromJsonElement(IssueHold.serializer(), held.getValue("hold"))
        return issueText(context, issue, hold, hold.range ?: range, hold.route ?: route)
    }

    private fun issueText(
        context: Context,
        finding: IntegrityIssue,
        hold: IssueHold,
        range: ExportRange,
        route: String,
    ): String =
        "${describe(context, finding)} ${evidenceFacts(context, hold)} ${affected(context, range, route)} ${context.getString(R.string.check_retry)} ${recoveryAction(context, hold.recovery)}"

    fun routeHoldMessage(
        context: Context,
        code: String,
        problem: JsonObject?,
        range: ExportRange,
        route: String,
    ): String {
        val hold = problem?.let { CoreJson.format.decodeFromJsonElement(IssueHold.serializer(), it) }
        val element = hold?.observed?.let { valueLabel(context, it) }.orEmpty()
        val affectedRange = hold?.range ?: range
        val affectedRoute = hold?.route ?: route
        val recovery = hold?.recovery ?: "chooseRenderer"
        val facts = hold?.let { " ${evidenceFacts(context, it)}" }.orEmpty()
        return "${context.getString(routeResource(code), element)}$facts ${affected(context, affectedRange, affectedRoute)} ${recoveryAction(context, recovery)}"
    }

    private fun routeResource(code: String): Int = when (code) {
        "unresolvedTarget" -> R.string.export_route_unresolved_target
        "unsupportedColourPolicy" -> R.string.export_route_colour_policy
        "sdrOverrideRequired" -> R.string.export_route_sdr_override
        "unresolvedHdrTarget" -> R.string.export_route_unresolved_hdr
        "unknownSourceTransfer" -> R.string.export_route_unknown_transfer
        "mixedSourceTransfers" -> R.string.export_route_mixed_transfers
        "deliveryUnsupported" -> R.string.export_route_delivery_unsupported
        "contentUnsupported" -> R.string.export_route_content_unsupported
        "matteUnsupported" -> R.string.export_route_matte_unsupported
        "lutRecordInvalid" -> R.string.export_route_lut_invalid
        "heldHdrFrame" -> R.string.export_route_held_hdr
        "lutEightBitTexture" -> R.string.export_route_lut_precision
        "stillHdrLimitation" -> R.string.export_route_still_hdr
        "sourceInterpretationUnresolved" -> R.string.export_route_interpretation_unresolved
        "sourceInterpretationUnsupported" -> R.string.export_route_interpretation_unsupported
        "heldSourceValue" -> R.string.export_route_held_source_value
        "rendererUnavailable" -> R.string.export_route_renderer_unavailable
        "reverseNeedsNative" -> R.string.export_route_reverse_native
        "noEncoderForProfile" -> R.string.export_route_no_encoder
        "referenceToneNeedsNative" -> R.string.export_route_reference_tone
        "reverseRenderFailed" -> R.string.export_route_reverse_failed
        else -> R.string.export_route_unavailable
    }

    internal fun routeLabel(context: Context, route: String): String = when (route.lowercase()) {
        "media3" -> context.getString(R.string.check_route_media3)
        "software" -> context.getString(R.string.check_route_software)
        "opengles", "open_gl_es", "open gles" -> context.getString(R.string.check_route_opengles)
        "vulkan" -> context.getString(R.string.check_route_vulkan)
        else -> context.getString(R.string.check_route_unknown)
    }

    private fun seconds(us: Long): Double = us / US_PER_SECOND

    private fun millis(us: Long): Double = us / US_PER_MILLI
}
