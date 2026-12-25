package app.framewell.export

private const val WHOLE_TO_END = "end"

internal fun exportKey(
    snapshotSha256: String,
    preset: ExportPreset,
    audioOnly: Boolean,
    startUs: Long,
    endUs: Long?,
): String {
    val identity = listOf(
        snapshotSha256,
        preset.encoderIdentity(),
        audioOnly,
        startUs,
        endUs ?: WHOLE_TO_END,
    ).joinToString("|")
    return sha256Of(identity.toByteArray(Charsets.UTF_8))
}

private fun ExportPreset.encoderIdentity(): String = listOf(
    id,
    videoMime,
    videoBitrate,
    frameRate,
    hdr,
    shortEdge,
    delivery?.id,
).joinToString(",")
