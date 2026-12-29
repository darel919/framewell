package app.framewell.ui.timeline

import android.os.Vibrator
import android.util.Log
import android.view.HapticFeedbackConstants
import android.view.View
import app.framewell.ui.settings.SnapFeedbackPreferences

private const val TAG = "SnapFeedback"

class SnapFeedback(private val view: View, private val preferences: SnapFeedbackPreferences) {
    private val vibrates = view.context.getSystemService(Vibrator::class.java)?.hasVibrator() == true

    init {
        Log.i(
            TAG,
            if (vibrates) "Vibrator found: snap ticks follow system touch feedback" else "No vibrator: snap ticks are skipped",
        )
    }

    fun onSnapLock() {
        if (vibrates && preferences.enabled) view.performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK)
    }
}
