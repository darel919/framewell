package app.framewell.device.response.cache

import app.framewell.device.deviceCall
import kotlinx.serialization.Serializable

internal data class CacheBudget(val bytes: Long) {
    companion object {
        fun of(totalRamBytes: Long, appMemoryLimitBytes: Long): CacheBudget = CacheBudget(
            deviceCall<BudgetRequest, Long>("cacheBudget", BudgetRequest(totalRamBytes, appMemoryLimitBytes)),
        )
    }
}

@Serializable
internal class BudgetRequest(val totalRamBytes: Long, val appMemoryLimitBytes: Long)
