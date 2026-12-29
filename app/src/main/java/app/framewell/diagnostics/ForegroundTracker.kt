package app.framewell.diagnostics

import android.app.Activity
import android.app.Application
import android.os.Bundle

internal class ForegroundTracker(
    private val onForegroundChanged: (Boolean) -> Unit,
    private val onActivityOpened: () -> Unit,
    private val onAllActivitiesClosed: () -> Unit,
) : Application.ActivityLifecycleCallbacks {
    private var started = 0
    private var alive = 0

    override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) {
        if (alive++ == 0) onActivityOpened()
    }

    override fun onActivityStarted(activity: Activity) {
        if (started++ == 0) onForegroundChanged(true)
    }

    override fun onActivityResumed(activity: Activity) = Unit

    override fun onActivityPaused(activity: Activity) = Unit

    override fun onActivityStopped(activity: Activity) {
        if (--started == 0) onForegroundChanged(false)
    }

    override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit

    override fun onActivityDestroyed(activity: Activity) {
        if (--alive == 0 && activity.isFinishing) onAllActivitiesClosed()
    }
}
