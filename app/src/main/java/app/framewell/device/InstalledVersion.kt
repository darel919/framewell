package app.framewell.device

import android.content.Context
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.os.Build

fun installedVersionName(context: Context): String = installedPackageInfo(context).versionName.orEmpty()

fun installedBuildId(context: Context): String {
    val info = installedPackageInfo(context)
    return "${info.versionName.orEmpty()} (${info.longVersionCode})"
}

private fun installedPackageInfo(context: Context): PackageInfo {
    val manager = context.packageManager
    return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        manager.getPackageInfo(context.packageName, PackageManager.PackageInfoFlags.of(0))
    } else {
        manager.getPackageInfo(context.packageName, 0)
    }
}
