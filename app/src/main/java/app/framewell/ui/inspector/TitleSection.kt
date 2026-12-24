package app.framewell.ui.inspector

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.framewell.R
import app.framewell.model.Clip
import app.framewell.model.TextStyle
import app.framewell.ui.controls.DeferredTextField
import app.framewell.ui.titles.TextStyleControls

@Composable
fun TitleSection(clip: Clip, edit: ClipEdit) {
    val style = clip.text ?: TextStyle()
    InspectorSection(R.string.inspector_title) {
        DeferredTextField(value = style.content, label = stringResource(R.string.title_text_label)) { text ->
            edit { c -> c.copy(text = (c.text ?: TextStyle()).copy(content = text)) }
        }
        TextStyleControls(style) { next -> edit { c -> c.copy(text = next) } }
    }
}
