package app.framewell.ui.captions

import app.framewell.model.Clip

internal fun matchesCaptionQuery(clip: Clip, query: String): Boolean {
    val needle = query.trim()
    return needle.isEmpty() || clip.text?.content.orEmpty().contains(needle, ignoreCase = true)
}
