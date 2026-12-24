package app.framewell.export

import android.view.Surface
import android.view.SurfaceView
import java.lang.ref.WeakReference

internal class PreviewTarget(val surface: Surface, val width: Int, val height: Int)

internal object ExportPreview {
    @Volatile
    private var target: WeakReference<SurfaceView>? = null

    fun attach(view: SurfaceView) {
        target = WeakReference(view)
    }

    fun detach(view: SurfaceView) {
        if (target?.get() === view) target = null
    }

    fun current(): PreviewTarget? {
        val view = target?.get() ?: return null
        val surface = view.holder.surface.takeIf { it.isValid } ?: return null
        return PreviewTarget(surface, view.width, view.height).takeIf { it.width > 0 && it.height > 0 }
    }
}
