package app.framewell

import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.lifecycle.lifecycleScope
import app.framewell.diagnostics.isAppFault
import app.framewell.export.ExportService
import app.framewell.media.ProxyService
import app.framewell.ui.FramewellRoot
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    private val screenAwake by lazy { ScreenAwake(window) }

    override fun onUserInteraction() {
        super.onUserInteraction()
        screenAwake.touch()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screenAwake.attach(this)
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
        )
        if (savedInstanceState == null) {
            resumeExportUnlessItCrashedTheApp()
            ProxyService.resume(this)
            ProxyService.enforceCacheLimit(this)
        }
        setContent { FramewellRoot() }
    }

    private fun resumeExportUnlessItCrashedTheApp() {
        val diagnostics = (application as FramewellApp).diagnostics
        lifecycleScope.launch {
            val crashed = diagnostics.awaitPreviousExit()?.cause?.isAppFault == true
            ExportService.resumeAfterLaunch(this@MainActivity, crashed)
        }
    }
}
