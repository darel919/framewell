package app.framewell.device

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build

fun installedVersionName(context: Context): String {
    val manager = context.packageManager
    val info = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        manager.getPackageInfo(context.packageName, PackageManager.PackageInfoFlags.of(0))
    } else {
        manager.getPackageInfo(context.packageName, 0)
    }
    return info.versionName.orEmpty()
}
