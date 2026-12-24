package app.framewell.device.benchmark

import android.content.Context
import android.os.Build
import app.framewell.device.DeviceProfile

internal data class BuildIdentity(val versionCode: Long, val fingerprint: String) {
    fun matches(profile: DeviceProfile): Boolean =
        profile.versionCode == versionCode && profile.fingerprint == fingerprint

    companion object {
        fun of(context: Context): BuildIdentity = BuildIdentity(
            versionCode = context.packageManager.getPackageInfo(context.packageName, 0).longVersionCode,
            fingerprint = Build.FINGERPRINT,
        )
    }
}
