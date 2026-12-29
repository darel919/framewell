package app.framewell.editor

import app.framewell.engine.SessionState
import app.framewell.library.ProjectSummary
import app.framewell.model.Clip
import app.framewell.model.Project
import app.framewell.ui.viewer.ProxyWarnings
import java.io.File

data class EditorState(
    val directory: File? = null,
    val session: SessionState = SessionState(),
    val view: Project = Project(),
    val offlineIds: Set<String> = emptySet(),
    val proxyWarnings: ProxyWarnings = ProxyWarnings(),
    val proxyRevision: String = "",
    val selectedClipId: String? = null,
    val selectedTrackId: String? = null,
    val busy: Boolean = false,
    val projects: List<ProjectSummary> = emptyList(),
    val sourceMatch: SourceMatch? = null,
    val recoverableDirectory: File? = null,
) {
    val isOpen: Boolean get() = directory != null
    val selectedClip: Clip? get() = view.clipById(selectedClipId)
}

data class SourceMatch(val mediaId: String, val positionUs: Long, val requestId: Long)

sealed interface UserMessage {
    data class Toast(val text: String) : UserMessage
    data class Blocker(val title: String, val detail: String) : UserMessage
}
