package app.framewell.media.proxy

import androidx.annotation.Keep
import app.framewell.media.writeAtomically
import java.io.File
import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

internal object NativeProxy {
    init {
        System.loadLibrary("framewell_core")
    }

    external fun encodeSegment(request: String, host: ProxyHost): String

    external fun concat(request: String)
}

@Keep
internal class ProxyHost {
    @Volatile
    var percent: Int = 0
        private set

    @Volatile
    private var cancelled = false

    fun progress(fraction: Float): Boolean {
        percent = (fraction * PERCENT_SCALE).toInt().coerceIn(0, PERCENT_SCALE)
        return !cancelled
    }

    fun cancel() {
        cancelled = true
    }

    private companion object {
        const val PERCENT_SCALE = 100
    }
}

internal fun concatSegments(segments: List<SegmentFile>, output: File) {
    output.writeAtomically { temp -> NativeProxy.concat(concatRequest(temp, segments)) }
}

private fun concatRequest(output: File, segments: List<SegmentFile>): String =
    buildJsonObject {
        put("output", output.path)
        putJsonArray("segments") {
            segments.forEach { segment ->
                addJsonObject {
                    put("path", segment.file.path)
                    put("lengthUs", segment.lengthUs)
                }
            }
        }
    }.toString()
