package app.framewell.render.timeline

import app.framewell.engine.askCore
import app.framewell.model.Media
import app.framewell.model.TrackKind
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal object SegmentClassifier {
    fun carries(kind: TrackKind, media: Media): Boolean = askCore("reference", "carries") {
        put("trackKind", kind.name)
        put("media", modelJson(Media.serializer(), media))
    }.jsonPrimitive.boolean
}
