package app.framewell.ui.viewer

import android.content.pm.ActivityInfo
import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Project
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

@Composable
internal fun HdrDisplay(project: Project, preview: PreviewViewModel) {
    val window = LocalActivity.current?.window ?: return
    val software by preview.softwareActive.collectAsStateWithLifecycle()
    val hdr = remember(project) { timelineIsHdr(project) } && !software
    DisposableEffect(window, hdr) {
        if (hdr) window.colorMode = ActivityInfo.COLOR_MODE_HDR
        onDispose { window.colorMode = ActivityInfo.COLOR_MODE_DEFAULT }
    }
}

private fun timelineIsHdr(project: Project): Boolean = askCore("render", "timelineHdr") {
    put("project", CoreJson.format.encodeToJsonElement(Project.serializer(), project))
}.jsonPrimitive.boolean
