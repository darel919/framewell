package app.framewell

import android.app.Application
import app.framewell.device.LogStore

class FramewellApp : Application() {
    val logs by lazy { LogStore(this) }

    override fun onCreate() {
        super.onCreate()
        logs.installCrashReporter()
    }
}
