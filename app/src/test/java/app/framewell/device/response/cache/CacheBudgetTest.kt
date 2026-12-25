package app.framewell.device.response.cache

import org.junit.Assert.assertEquals
import org.junit.Test

class CacheBudgetTest {
    @Test
    fun budgetIsTheFixedCapWhenMemoryAllowsAndScalesDownUnderTheAppLimit() {
        assertEquals(512 * MIB, CacheBudget.of(totalRamBytes = 12 * GIB, appMemoryLimitBytes = 2 * GIB).bytes)
        assertEquals(128 * MIB, CacheBudget.of(totalRamBytes = 12 * GIB, appMemoryLimitBytes = 512 * MIB).bytes)
        assertEquals(256 * MIB, CacheBudget.of(totalRamBytes = 2 * GIB, appMemoryLimitBytes = 4 * GIB).bytes)
    }

    @Test
    fun unknownMemoryFiguresGiveNoCacheAtAll() {
        assertEquals(0L, CacheBudget.of(totalRamBytes = 0L, appMemoryLimitBytes = 4 * GIB).bytes)
        assertEquals(0L, CacheBudget.of(totalRamBytes = -1L, appMemoryLimitBytes = 4 * GIB).bytes)
    }

    private companion object {
        const val MIB = 1024L * 1024L
        const val GIB = 1024L * MIB
    }
}
