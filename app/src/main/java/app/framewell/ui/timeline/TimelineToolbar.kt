package app.framewell.ui.timeline

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowRightAlt
import androidx.compose.material.icons.filled.CenterFocusStrong
import androidx.compose.material.icons.filled.Circle
import androidx.compose.material.icons.filled.ContentCut
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Equalizer
import androidx.compose.material.icons.filled.FindReplace
import androidx.compose.material.icons.filled.FirstPage
import androidx.compose.material.icons.filled.Flag
import androidx.compose.material.icons.filled.LastPage
import androidx.compose.material.icons.filled.Link
import androidx.compose.material.icons.filled.LinkOff
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material.icons.filled.MusicNote
import androidx.compose.material.icons.filled.NearMe
import androidx.compose.material.icons.filled.OpenWith
import androidx.compose.material.icons.filled.Palette
import androidx.compose.material.icons.filled.RemoveCircleOutline
import androidx.compose.material.icons.filled.SkipNext
import androidx.compose.material.icons.filled.Straighten
import androidx.compose.material.icons.filled.SwapHoriz
import androidx.compose.material.icons.filled.SyncAlt
import androidx.compose.material.icons.filled.Title
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material.icons.filled.ZoomIn
import androidx.compose.material.icons.filled.ZoomOut
import androidx.compose.material.icons.filled.ZoomOutMap
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorState
import app.framewell.model.Clip
import app.framewell.model.Media
import app.framewell.model.Project
import app.framewell.model.TrackKind
import app.framewell.ui.audiotools.AudioTool
import app.framewell.ui.audiotools.AudioToolHost
import app.framewell.ui.audiotools.audioToolItems
import app.framewell.ui.controls.AdaptiveToolbar
import app.framewell.ui.controls.ToolbarItem
import kotlinx.coroutines.launch

private const val ZOOM_STEP = 1.25f

@Composable
fun TimelineToolbar(
    state: EditorState,
    ts: TimelineState,
    actions: TimelineActions,
    modifier: Modifier = Modifier,
) {
    var choosingGenerator by remember { mutableStateOf(false) }
    var audioTool by remember { mutableStateOf<AudioTool?>(null) }
    val items = editItems(actions) +
        toolItems(ts) +
        insertItems(actions) { choosingGenerator = true } +
        zoomItems(state.view, ts) +
        toggleItems(ts) +
        listOf(markerColorItem(ts)) +
        contextItems(state, ts, actions) +
        rangeItems(ts, actions) +
        attributeItems(state, ts, actions) +
        audioToolItems(state.view, state.selectedClip) { audioTool = it }
    Column(modifier.padding(horizontal = 4.dp)) {
        AdaptiveToolbar(items)
        if (ts.busy) LinearProgressIndicator(Modifier.fillMaxWidth())
    }
    if (choosingGenerator) {
        GeneratorPickerDialog(
            onPick = { choice ->
                choosingGenerator = false
                actions.insertGenerator(choice)
            },
            onDismiss = { choosingGenerator = false },
        )
    }
    audioTool?.let { tool ->
        AudioToolHost(
            tool = tool,
            project = state.view,
            selected = state.selectedClip,
            selectedIds = ts.selectedIds,
            onApply = { commands ->
                actions.applyAll(commands)
                audioTool = null
            },
            onDismiss = { audioTool = null },
        )
    }
}

@Composable
private fun editItems(actions: TimelineActions): List<ToolbarItem> = listOf(
    actionItem(Icons.Filled.ContentCut, R.string.timeline_split, actions, TimelineAction.Split),
    actionItem(Icons.Filled.Delete, R.string.timeline_delete, actions, TimelineAction.Delete),
    actionItem(Icons.Filled.RemoveCircleOutline, R.string.timeline_ripple_delete, actions, TimelineAction.RippleDelete),
    actionItem(Icons.Filled.FirstPage, R.string.timeline_trim_start, actions, TimelineAction.TrimStart),
    actionItem(Icons.Filled.LastPage, R.string.timeline_trim_end, actions, TimelineAction.TrimEnd),
)

@Composable
private fun actionItem(icon: ImageVector, @StringRes label: Int, actions: TimelineActions, action: TimelineAction) =
    ToolbarItem(icon, stringResource(label), { actions.perform(action) })

@Composable
private fun toolItems(ts: TimelineState): List<ToolbarItem> = EditTool.entries.map { tool ->
    ToolbarItem(tool.icon(), stringResource(tool.labelRes()), { ts.tool = tool }, selected = ts.tool == tool)
}

private fun EditTool.icon(): ImageVector = when (this) {
    EditTool.Select -> Icons.Filled.NearMe
    EditTool.Ripple -> Icons.AutoMirrored.Filled.ArrowRightAlt
    EditTool.Roll -> Icons.Filled.SwapHoriz
    EditTool.Slip -> Icons.Filled.SyncAlt
    EditTool.Slide -> Icons.Filled.OpenWith
}

@StringRes
private fun EditTool.labelRes(): Int = when (this) {
    EditTool.Select -> R.string.timeline_tool_select
    EditTool.Ripple -> R.string.timeline_tool_ripple
    EditTool.Roll -> R.string.timeline_tool_roll
    EditTool.Slip -> R.string.timeline_tool_slip
    EditTool.Slide -> R.string.timeline_tool_slide
}

@Composable
private fun insertItems(actions: TimelineActions, onGenerator: () -> Unit): List<ToolbarItem> = listOf(
    ToolbarItem(Icons.Filled.Title, stringResource(R.string.timeline_insert_title), actions::insertTitle),
    actionItem(Icons.Filled.Flag, R.string.timeline_add_marker, actions, TimelineAction.AddMarker),
    ToolbarItem(Icons.Filled.Movie, stringResource(R.string.timeline_add_video_track), { actions.addTrack(TrackKind.video) }),
    ToolbarItem(Icons.Filled.MusicNote, stringResource(R.string.timeline_add_audio_track), { actions.addTrack(TrackKind.audio) }),
    ToolbarItem(Icons.Filled.Tune, stringResource(R.string.timeline_insert_adjustment), actions::insertAdjustment),
    ToolbarItem(Icons.Filled.Palette, stringResource(R.string.generator_insert), onGenerator),
)

@Composable
private fun zoomItems(project: Project, ts: TimelineState): List<ToolbarItem> = listOf(
    ToolbarItem(Icons.Filled.ZoomIn, stringResource(R.string.timeline_zoom_in), { ts.zoomAround(ZOOM_STEP, ts.viewportPx / 2f) }),
    ToolbarItem(Icons.Filled.ZoomOut, stringResource(R.string.timeline_zoom_out), { ts.zoomAround(1f / ZOOM_STEP, ts.viewportPx / 2f) }),
    ToolbarItem(Icons.Filled.ZoomOutMap, stringResource(R.string.timeline_zoom_fit), { ts.fitTo(project.durationUs) }),
)

@Composable
private fun toggleItems(ts: TimelineState): List<ToolbarItem> = listOf(
    ToolbarItem(Icons.Filled.Straighten, stringResource(R.string.timeline_snapping), { ts.snapping = !ts.snapping }, selected = ts.snapping),
    ToolbarItem(
        if (ts.linkedSelection) Icons.Filled.Link else Icons.Filled.LinkOff,
        stringResource(R.string.timeline_linked_selection),
        { ts.linkedSelection = !ts.linkedSelection },
        selected = ts.linkedSelection,
    ),
    ToolbarItem(
        Icons.Filled.SkipNext,
        stringResource(R.string.timeline_select_forward),
        { ts.selectForward = !ts.selectForward },
        selected = ts.selectForward,
    ),
)

@Composable
private fun markerColorItem(ts: TimelineState) = ToolbarItem(
    Icons.Filled.Circle,
    stringResource(R.string.timeline_marker_color),
    { ts.markerColorIndex = (ts.markerColorIndex + 1) % MARKER_PALETTE.size },
    tint = Color(MARKER_PALETTE[ts.markerColorIndex]),
)

@Composable
private fun contextItems(state: EditorState, ts: TimelineState, actions: TimelineActions): List<ToolbarItem> {
    val scope = rememberCoroutineScope()
    val clip = state.selectedClip
    val match = clip?.let { matchFrameItem(it, actions) }
    val relink = relinkItem(clip?.let { state.view.mediaById(it.mediaId) }, actions)
    val beats = clip?.let { selected ->
        ToolbarItem(
            Icons.Filled.Equalizer,
            stringResource(R.string.timeline_generate_beats),
            { scope.launch { actions.generateBeats(selected) } },
            enabled = !ts.busy,
        )
    }
    return listOfNotNull(match, relink, beats) + linkItems(state.view, ts, actions)
}

@Composable
private fun matchFrameItem(clip: Clip, actions: TimelineActions) = ToolbarItem(
    Icons.Filled.CenterFocusStrong,
    stringResource(R.string.timeline_match_frame),
    { actions.matchFrame(clip) },
    enabled = clip.mediaId != null,
)

@Composable
private fun linkItems(project: Project, ts: TimelineState, actions: TimelineActions): List<ToolbarItem> {
    val selected = unlockedClips(project, ts.selectedIds)
    return listOf(
        ToolbarItem(
            Icons.Filled.Link,
            stringResource(R.string.timeline_link_selected),
            actions::linkSelection,
            enabled = selected.size > 1,
        ),
        ToolbarItem(
            Icons.Filled.LinkOff,
            stringResource(R.string.timeline_unlink_clips),
            actions::unlinkSelection,
            enabled = selected.any { it.linkId != null },
        ),
    )
}

@Composable
private fun relinkItem(media: Media?, actions: TimelineActions): ToolbarItem? {
    var target by remember { mutableStateOf<String?>(null) }
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        val mediaId = target ?: return@rememberLauncherForActivityResult
        if (uri != null) actions.relink(mediaId, uri)
    }
    val label = stringResource(R.string.timeline_relink)
    if (media?.offline != true) return null
    return ToolbarItem(Icons.Filled.FindReplace, label, {
        target = media.id
        picker.launch(arrayOf("*/*"))
    })
}
