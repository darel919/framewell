package app.framewell.ui.grade

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.render.scopes.ScopeSignal

@Composable
internal fun scopeLabel(route: ScopeRoute): String {
    val evidence = route.evidence ?: return ""
    val signal = route.signal?.uppercase() ?: return ""
    val depth = route.depth ?: return ""
    return when (route.tap) {
        ScopeTap.Source.wire -> sourceLabel(route, signal, depth)
        ScopeTap.Clip.wire -> stringResource(R.string.grade_scope_label_clip, signal, depth, evidence.frameIndex)
        ScopeTap.Simulation.wire -> stringResource(
            R.string.grade_scope_label_simulation,
            evidence.frameIndex,
            stringResource(cadenceRes(evidence.cadence)),
        )
        else -> stringResource(
            R.string.grade_scope_label_program,
            stringResource(targetRes(route.signal)),
            evidence.frameIndex,
            stringResource(cadenceRes(evidence.cadence)),
        )
    }
}

@StringRes
private fun targetRes(signal: String?): Int = when (signal) {
    "pq" -> R.string.grade_scope_target_pq
    "hlg" -> R.string.grade_scope_target_hlg
    else -> R.string.grade_scope_target_sdr
}

@Composable
private fun sourceLabel(route: ScopeRoute, signal: String, depth: Int): String {
    val time = stringResource(R.string.grade_scope_time, (route.sourceUs ?: 0L) / 1_000_000.0)
    val range = route.range?.let { stringResource(rangeRes(it)) }
        ?: stringResource(R.string.grade_scope_range_unavailable)
    return stringResource(R.string.grade_scope_label_source_range, signal, depth, range, time)
}

internal fun visibleMarkers(markers: List<ScopeMarker>, luminance: Boolean): List<ScopeMarker> =
    if (luminance) markers.filter { it.nitsCode != null } else markers

@Composable
internal fun markerLegend(markers: List<ScopeMarker>): String = markers.map { markerText(it) }.joinToString(" · ")

@Composable
internal fun scaleText(marker: ScopeMarker): String = when (marker.kind) {
    "ire" -> stringResource(R.string.grade_scope_marker_ire, marker.value)
    "percent" -> stringResource(R.string.grade_scope_scale_percent, marker.value)
    "nits" -> stringResource(R.string.grade_scope_marker_nits, marker.value)
    else -> stringResource(R.string.grade_scope_scale_code, marker.value)
}

@Composable
internal fun gamutName(gamut: String?): String = stringResource(
    if (gamut == "bt2020") R.string.grade_scope_gamut_bt2020 else R.string.grade_scope_gamut_rec709,
)

@StringRes
internal fun waveformNoteRes(signal: ScopeSignal, luminance: Boolean): Int = when {
    !luminance -> R.string.grade_scope_waveform_note
    signal == ScopeSignal.HLG -> R.string.grade_scope_luminance_note_hlg
    else -> R.string.grade_scope_luminance_note_pq
}

@StringRes
internal fun viewLabelRes(signal: ScopeSignal, luminance: Boolean): Int = when {
    signal == ScopeSignal.HLG -> if (luminance) R.string.grade_scope_view_display_nits else R.string.grade_scope_view_percent
    else -> if (luminance) R.string.grade_scope_view_nits else R.string.grade_scope_view_code
}

@StringRes
internal fun warningRes(warning: String): Int? = when (warning) {
    "inputExcursion" -> R.string.grade_scope_warning_input_excursion
    "outputClipping" -> R.string.grade_scope_warning_output_clipping
    "mappedHighlight" -> R.string.grade_scope_warning_mapped_highlight
    else -> null
}

@StringRes
internal fun reasonRes(reason: String?): Int = when (reason) {
    "noAccurateTap" -> R.string.grade_scope_reason_no_accurate_tap
    "mixedProgram" -> R.string.grade_scope_reason_mixed_program
    "unresolvedMaster" -> R.string.grade_scope_reason_unresolved_master
    "missingClip" -> R.string.grade_scope_reason_missing_clip
    "outOfRange" -> R.string.grade_scope_reason_out_of_range
    "missingMedia" -> R.string.grade_scope_reason_missing_media
    "heldValue" -> R.string.grade_scope_reason_held_value
    "previewDegraded" -> R.string.grade_scope_reason_preview_degraded
    "rendererReadbackUnavailable" -> R.string.grade_scope_reason_renderer_readback_unavailable
    else -> R.string.grade_scope_reason_no_picture
}

@StringRes
private fun cadenceRes(cadence: String): Int =
    if (cadence == ScopeRequest.CADENCE_PLAYBACK) R.string.grade_scope_sampling_playback else R.string.grade_scope_sampling_all

@StringRes
private fun rangeRes(range: String): Int =
    if (range == "full") R.string.grade_scope_range_full else R.string.grade_scope_range_limited

@Composable
private fun markerText(marker: ScopeMarker): String = when (marker.kind) {
    "legalBlack" -> stringResource(R.string.grade_scope_marker_legal_black, marker.value)
    "legalWhite" -> stringResource(R.string.grade_scope_marker_legal_white, marker.value)
    "ire" -> stringResource(R.string.grade_scope_marker_ire, marker.value)
    "percent" -> marker.nits?.let { stringResource(R.string.grade_scope_marker_percent_nits, marker.value, it) }
        ?: stringResource(R.string.grade_scope_marker_percent, marker.value)
    else -> stringResource(R.string.grade_scope_marker_nits, marker.value)
}
