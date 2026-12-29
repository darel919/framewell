package app.framewell.device.benchmark

import android.content.Context
import android.os.Build
import app.framewell.device.DeviceProfile
import app.framewell.device.deviceCall
import kotlinx.serialization.Serializable

@Serializable
internal data class BuildIdentity(val versionCode: Long, val fingerprint: String) {
    fun matches(profile: DeviceProfile): Boolean =
        deviceCall<ProfileMatchRequest, Boolean>("profileMatches", ProfileMatchRequest(this, profile))

    companion object {
        fun of(context: Context): BuildIdentity = BuildIdentity(
            versionCode = context.packageManager.getPackageInfo(context.packageName, 0).longVersionCode,
            fingerprint = Build.FINGERPRINT,
        )
    }
}

@Serializable
internal class ProfileMatchRequest(val identity: BuildIdentity, val profile: DeviceProfile)
