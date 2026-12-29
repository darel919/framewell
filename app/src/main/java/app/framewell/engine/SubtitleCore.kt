package app.framewell.engine

object SubtitleCore {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun parseDocument(format: String, bytes: ByteArray): String
    external fun planImport(request: String): String
    external fun writeSidecar(request: String): String
}

fun parseSubtitles(format: SubtitleFormat, bytes: ByteArray): SubtitleParse {
    val data = CoreJson.unwrap(SubtitleCore.parseDocument(format.name, bytes))
    return CoreJson.format.decodeFromJsonElement(SubtitleParse.serializer(), data)
}

fun planCaptions(request: CaptionPlanRequest): CaptionPlan {
    val json = CoreJson.format.encodeToString(CaptionPlanRequest.serializer(), request)
    val data = CoreJson.unwrap(SubtitleCore.planImport(json))
    return CoreJson.format.decodeFromJsonElement(CaptionPlan.serializer(), data)
}

fun renderSidecar(format: SidecarFormat, cues: List<SubtitleCue>): String {
    val json = CoreJson.format.encodeToString(SidecarRequest.serializer(), SidecarRequest(format, cues))
    return CoreJson.string(CoreJson.unwrap(SubtitleCore.writeSidecar(json)))
}
