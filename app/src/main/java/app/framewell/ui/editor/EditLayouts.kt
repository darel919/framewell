package app.framewell.ui.editor

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.PrimaryScrollableTabRow
import androidx.compose.material3.SecondaryTabRow
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.framewell.R
import app.framewell.editor.EditorViewModel
import app.framewell.ui.inspector.InspectorColumn
import app.framewell.ui.mediapool.MediaPoolPanel
import app.framewell.ui.timeline.TimelinePanel
import app.framewell.ui.viewer.PreviewViewModel
import app.framewell.ui.viewer.SourceViewer
import app.framewell.ui.viewer.ViewerPanel

@Composable
fun EditLayout(
    wide: Boolean,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    selectedMediaId: String?,
    onSelectMedia: (String) -> Unit,
) {
    if (wide) {
        WideEditLayout(editor, preview, selectedMediaId, onSelectMedia)
    } else {
        StackedEditLayout(editor, preview, selectedMediaId, onSelectMedia)
    }
}

private val SideBySideViewersWidth = 1280.dp

@Composable
private fun WideEditLayout(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    selectedMediaId: String?,
    onSelectMedia: (String) -> Unit,
) {
    Column(Modifier.fillMaxSize()) {
        BoxWithConstraints(Modifier.weight(0.5f)) {
            val sideBySide = maxWidth >= SideBySideViewersWidth
            Row(Modifier.fillMaxSize()) {
                MediaPoolPanel(editor, selectedMediaId, onSelectMedia, Modifier.weight(0.24f))
                if (sideBySide) {
                    SourceViewer(editor, selectedMediaId, Modifier.weight(0.22f))
                    ViewerPanel(editor, preview, Modifier.weight(0.22f))
                } else {
                    TabbedViewers(editor, preview, selectedMediaId, Modifier.weight(0.46f))
                }
                InspectorColumn(editor, preview, Modifier.weight(if (sideBySide) 0.32f else 0.30f))
            }
        }
        TimelinePanel(editor, preview, Modifier.weight(0.5f))
    }
}

@Composable
private fun TabbedViewers(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    selectedMediaId: String?,
    modifier: Modifier,
) {
    var showSource by rememberSaveable { mutableStateOf(false) }
    var seenMediaId by rememberSaveable { mutableStateOf(selectedMediaId) }
    LaunchedEffect(selectedMediaId) {
        if (selectedMediaId != seenMediaId) {
            seenMediaId = selectedMediaId
            showSource = true
        }
    }
    Column(modifier) {
        SecondaryTabRow(selectedTabIndex = if (showSource) 0 else 1) {
            Tab(selected = showSource, onClick = { showSource = true }, text = { Text(stringResource(R.string.tab_source)) })
            Tab(selected = !showSource, onClick = { showSource = false }, text = { Text(stringResource(R.string.tab_viewer)) })
        }
        if (showSource) {
            SourceViewer(editor, selectedMediaId, Modifier.weight(1f).fillMaxWidth())
        } else {
            ViewerPanel(editor, preview, Modifier.weight(1f).fillMaxWidth())
        }
    }
}

private enum class StackedTab(@StringRes val labelRes: Int) {
    Media(R.string.tab_media),
    Source(R.string.tab_source),
    Viewer(R.string.tab_viewer),
    Timeline(R.string.tab_timeline),
    Inspector(R.string.tab_inspector),
}

@Composable
private fun StackedEditLayout(
    editor: EditorViewModel,
    preview: PreviewViewModel,
    selectedMediaId: String?,
    onSelectMedia: (String) -> Unit,
) {
    var tab by rememberSaveable { mutableStateOf(0) }
    Column(Modifier.fillMaxSize()) {
        PrimaryScrollableTabRow(selectedTabIndex = tab) {
            StackedTab.entries.forEachIndexed { index, item ->
                Tab(
                    selected = index == tab,
                    onClick = { tab = index },
                    text = { Text(stringResource(item.labelRes)) },
                )
            }
        }
        Box(Modifier.weight(1f).fillMaxWidth()) {
            StackedPage(StackedTab.entries[tab], editor, preview, selectedMediaId, onSelectMedia)
        }
    }
}

@Composable
private fun StackedPage(
    tab: StackedTab,
    editor: EditorViewModel,
    preview: PreviewViewModel,
    selectedMediaId: String?,
    onSelectMedia: (String) -> Unit,
) {
    val fill = Modifier.fillMaxSize()
    when (tab) {
        StackedTab.Media -> MediaPoolPanel(editor, selectedMediaId, onSelectMedia, fill)
        StackedTab.Source -> SourceViewer(editor, selectedMediaId, fill)
        StackedTab.Viewer -> ViewerPanel(editor, preview, fill)
        StackedTab.Timeline -> TimelinePanel(editor, preview, fill)
        StackedTab.Inspector -> InspectorColumn(editor, preview, fill)
    }
}
