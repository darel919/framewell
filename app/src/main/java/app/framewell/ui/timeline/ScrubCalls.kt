package app.framewell.ui.timeline

import app.framewell.engine.askCore
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.float
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

internal fun timelineLeadPx(viewportPx: Int): Float =
    askCore("interaction", "timelineLead") {
        put("viewportPx", viewportPx)
    }.jsonPrimitive.float

internal fun clipDragMoves(editable: Boolean, selected: Boolean, longPressed: Boolean): Boolean =
    askCore("interaction", "clipDragMoves") {
        put("editable", editable)
        put("selected", selected)
        put("longPressed", longPressed)
    }.jsonPrimitive.boolean
