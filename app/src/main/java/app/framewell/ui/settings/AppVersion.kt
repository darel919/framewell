package app.framewell.ui.settings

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

fun isNewerVersion(candidate: String, installed: String): Boolean {
    val wanted = versionParts(candidate)
    val current = versionParts(installed)
    for (index in 0 until maxOf(wanted.size, current.size)) {
        val a = wanted.getOrElse(index) { 0 }
        val b = current.getOrElse(index) { 0 }
        if (a != b) return a > b
    }
    return false
}

private fun versionParts(version: String): List<Int> = version
    .removePrefix("v")
    .split('.')
    .map { part -> part.takeWhile(Char::isDigit).toIntOrNull() ?: 0 }
