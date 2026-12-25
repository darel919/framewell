package app.framewell.media.source

import app.framewell.engine.CoreJson
import app.framewell.engine.askCore
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.put

internal fun offlineSources(probes: List<Pair<String, Boolean>>): Set<String> {
    val offline = askCore("media", "offlineSources") {
        put(
            "probes",
            buildJsonArray {
                for ((key, online) in probes) {
                    add(
                        buildJsonObject {
                            put("key", key)
                            put("online", online)
                        },
                    )
                }
            },
        )
    }
    return offline.jsonArray.mapTo(mutableSetOf<String>()) { CoreJson.string(it) }
}
