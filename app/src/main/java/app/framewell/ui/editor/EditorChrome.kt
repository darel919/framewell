package app.framewell.ui.editor

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.mapSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalConfiguration
import app.framewell.R

enum class EditTab(@StringRes val labelRes: Int) {
    Media(R.string.tab_media),
    Inspector(R.string.tab_inspector),
    Keyframes(R.string.tab_keyframes),
}

enum class ViewerMode(@StringRes val labelRes: Int) {
    Program(R.string.monitor_program),
    Source(R.string.monitor_source),
}

class EditorChrome(
    initialWorkspace: Workspace?,
    initialEditTab: EditTab = EditTab.Media,
    initialViewerMode: ViewerMode = ViewerMode.Program,
    initialExporting: Boolean = false,
    initialMediaId: String? = null,
    initialTheatre: Boolean = false,
    initialImporting: Boolean = false,
) {
    var workspace by mutableStateOf(initialWorkspace)
    var editTab by mutableStateOf(initialEditTab)
    var viewerMode by mutableStateOf(initialViewerMode)
    var exporting by mutableStateOf(initialExporting)
    var selectedMediaId by mutableStateOf(initialMediaId)
    var theatre by mutableStateOf(initialTheatre)
    var importing by mutableStateOf(initialImporting)

    fun open(target: Workspace) {
        workspace = target
    }

    fun hideSidePane() {
        workspace = null
    }

    fun selectMedia(mediaId: String) {
        selectedMediaId = mediaId
        viewerMode = ViewerMode.Source
    }
}

@Composable
fun rememberEditorChrome(): EditorChrome {
    val wide = LocalConfiguration.current.screenWidthDp >= COMPACT_WIDTH_DP
    return rememberSaveable(saver = EditorChromeSaver) {
        EditorChrome(initialWorkspace = if (wide) Workspace.Edit else null)
    }
}

private val EditorChromeSaver: Saver<EditorChrome, Any> = mapSaver(
    save = { chrome ->
        mapOf(
            "workspace" to chrome.workspace?.name,
            "editTab" to chrome.editTab.name,
            "viewerMode" to chrome.viewerMode.name,
            "exporting" to chrome.exporting,
            "selectedMediaId" to chrome.selectedMediaId,
            "theatre" to chrome.theatre,
            "importing" to chrome.importing,
        )
    },
    restore = { saved ->
        EditorChrome(
            initialWorkspace = (saved["workspace"] as String?)?.let(Workspace::valueOf),
            initialEditTab = EditTab.valueOf(saved["editTab"] as String),
            initialViewerMode = ViewerMode.valueOf(saved["viewerMode"] as String),
            initialExporting = saved["exporting"] as Boolean,
            initialMediaId = saved["selectedMediaId"] as String?,
            initialTheatre = saved["theatre"] as Boolean,
            initialImporting = saved["importing"] as Boolean,
        )
    },
)
