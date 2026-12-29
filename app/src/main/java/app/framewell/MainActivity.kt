package app.framewell

import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.lifecycleScope
import app.framewell.diagnostics.isAppFault
import app.framewell.export.ExportService
import app.framewell.media.ProxyService
import app.framewell.ui.FramewellRoot
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    private val screenAwake by lazy { ScreenAwake(window) }

    private var incomingProjectFile by mutableStateOf<Uri?>(null)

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
            accept(intent)
        }
        setContent { FramewellRoot(incomingProjectFile, onProjectFileAccepted = { incomingProjectFile = null }) }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        accept(intent)
    }

    private fun accept(intent: Intent) {
        val replayed = intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
        if (intent.action == Intent.ACTION_VIEW && !replayed) incomingProjectFile = intent.data
    }

    private fun resumeExportUnlessItCrashedTheApp() {
        val diagnostics = (application as FramewellApp).diagnostics
        lifecycleScope.launch {
            val crashed = diagnostics.awaitPreviousExit()?.cause?.isAppFault == true
            ExportService.resumeAfterLaunch(this@MainActivity, crashed)
        }
    }
}
