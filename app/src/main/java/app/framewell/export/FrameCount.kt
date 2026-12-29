package app.framewell.export

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import app.framewell.model.Rate
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.put

internal fun expectedFrames(durationUs: Long, rate: Rate, startOffsetUs: Long = 0L): Long =
    askCore("export", "expectedFrames") {
        put("durationUs", durationUs)
        put("startOffsetUs", startOffsetUs)
        put("rate", CoreJson.format.encodeToJsonElement(Rate.serializer(), rate))
    }.jsonPrimitive.long
