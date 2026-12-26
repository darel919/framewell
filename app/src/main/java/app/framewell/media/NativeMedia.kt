package app.framewell.media

import app.framewell.engine.NativeCore

internal object NativeMedia {
    private val core = NativeCore

    external fun probe(fd: Int, offset: Long, length: Long): String
    external fun open(fd: Int, offset: Long, length: Long, request: String): Long
    external fun origin(job: Long): Long
    external fun step(job: Long): Boolean
    external fun take(job: Long): FloatArray
    external fun finish(job: Long): FloatArray
    external fun close(job: Long)
}
