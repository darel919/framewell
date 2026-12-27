package app.framewell.monitor

import android.app.Activity
import android.app.Presentation
import android.content.pm.ActivityInfo
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.drawable.ColorDrawable
import android.os.Bundle
import android.view.Display
import android.view.Gravity
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.view.View
import android.widget.FrameLayout
import android.widget.TextView
import app.framewell.R
import kotlin.math.roundToInt

internal class ProgramPresentation(
    activity: Activity,
    target: Display,
    val generation: Long,
    val hdr: Int,
    sourceMillihz: Int?,
    matching: Boolean,
    private val refreshMillihz: Int?,
    private val ready: (ProgramPresentation, Surface, Int, Int) -> Unit,
    private val lost: (ProgramPresentation) -> Unit,
) : Presentation(activity, target), SurfaceHolder.Callback {
    private var cover: View? = null
    private var heldNotice: View? = null
    private var outputSurface: Surface? = null
    private var sourceMillihz = sourceMillihz
    private var matching = matching

    fun conceal(concealed: Boolean) {
        cover?.visibility = if (concealed) View.VISIBLE else View.INVISIBLE
    }

    fun held(value: Boolean) {
        heldNotice?.visibility = if (value) View.VISIBLE else View.GONE
    }

    fun preferRefresh(targetMillihz: Int?) {
        val attributes = window?.attributes ?: return
        attributes.preferredDisplayModeId = targetMillihz?.let(::modeIdAt) ?: 0
        window?.attributes = attributes
    }

    fun cadence(sourceMillihz: Int?, enabled: Boolean) {
        this.sourceMillihz = sourceMillihz
        matching = enabled
        outputSurface?.let { setFrameRate(it, this.sourceMillihz, matching) }
    }

    private fun setFrameRate(surface: Surface, sourceMillihz: Int?, enabled: Boolean) {
        val rate = sourceMillihz?.takeIf { enabled && it > 0 }?.div(1_000f) ?: 0f
        val compatibility = if (rate > 0f) {
            Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE
        } else {
            Surface.FRAME_RATE_COMPATIBILITY_DEFAULT
        }
        surface.setFrameRate(rate, compatibility)
    }

    private fun modeIdAt(millihz: Int): Int? =
        display.supportedModes.firstOrNull { (it.refreshRate * 1_000).roundToInt() == millihz }?.modeId

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window?.colorMode = if (hdr == 0) ActivityInfo.COLOR_MODE_DEFAULT else ActivityInfo.COLOR_MODE_HDR
        preferRefresh(refreshMillihz)
        window?.setBackgroundDrawable(ColorDrawable(Color.BLACK))
        window?.addFlags(
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE or
                WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON,
        )
        window?.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        window?.setDecorFitsSystemWindows(false)
        setContentView(FrameLayout(context).apply {
            addView(SurfaceView(context).apply {
                holder.setFormat(PixelFormat.OPAQUE)
                holder.addCallback(this@ProgramPresentation)
            })
            addView(View(context).apply {
                setBackgroundColor(Color.BLACK)
                cover = this
            })
            addView(TextView(context).apply {
                setBackgroundColor(Color.BLACK)
                setTextColor(Color.WHITE)
                gravity = Gravity.CENTER
                text = context.getString(R.string.viewer_held_unavailable)
                visibility = View.GONE
                heldNotice = this
            })
        })
    }

    override fun onStart() {
        super.onStart()
        window?.setLayout(WindowManager.LayoutParams.MATCH_PARENT, WindowManager.LayoutParams.MATCH_PARENT)
        window?.insetsController?.apply {
            systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            hide(WindowInsets.Type.systemBars())
        }
    }

    override fun surfaceCreated(holder: SurfaceHolder) = Unit

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        if (holder.surface.isValid) {
            outputSurface = holder.surface
            setFrameRate(holder.surface, this.sourceMillihz, matching)
            ready(this, holder.surface, width, height)
        }
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        outputSurface = null
        lost(this)
    }
}
