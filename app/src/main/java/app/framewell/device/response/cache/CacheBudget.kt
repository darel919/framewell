package app.framewell.device.response.cache

internal data class CacheBudget(val bytes: Long) {
    companion object {
        private const val MIB = 1024L * 1024L
        const val FIXED_BYTES = 512L * MIB
        private const val RAM_SHARE_DIVISOR = 8L
        private const val APP_LIMIT_SHARE_DIVISOR = 4L

        fun of(totalRamBytes: Long, appMemoryLimitBytes: Long): CacheBudget {
            val ramCeiling = totalRamBytes / RAM_SHARE_DIVISOR
            val appLimitCeiling = appMemoryLimitBytes / APP_LIMIT_SHARE_DIVISOR
            return CacheBudget(minOf(FIXED_BYTES, ramCeiling, appLimitCeiling).coerceAtLeast(0L))
        }
    }
}
