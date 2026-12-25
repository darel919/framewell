package app.framewell.export

internal object ExportCore {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun firstOutputIssue(request: String, videoUs: LongArray, audioUs: LongArray): String
}
