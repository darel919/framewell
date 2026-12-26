package app.framewell.media.proxy

import android.util.Log
import app.framewell.device.StorageHousekeeper
import app.framewell.device.storage.CleanupPreferences
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal class ProxyCacheLimit(
    private val housekeeper: StorageHousekeeper,
    private val notifier: ProxyNotifier,
    private val preferences: CleanupPreferences,
) {
    suspend fun enforce() {
        try {
            val report = withContext(Dispatchers.IO) { housekeeper.clean(preferences.unusedDays) }
            if (report.proxyCandidates.isNotEmpty()) notifier.cacheOverLimit(report.proxyCandidates)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            Log.w(TAG, "The proxy cache limit could not be enforced", error)
        }
    }

    private companion object {
        const val TAG = "ProxyCacheLimit"
    }
}
