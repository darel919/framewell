package app.framewell.ui.sequences

import androidx.annotation.StringRes
import app.framewell.R
import app.framewell.model.Rate

enum class FrameSize(val width: Int, val height: Int, @StringRes val label: Int) {
    Landscape(1920, 1080, R.string.sequence_size_landscape),
    Portrait720(720, 1280, R.string.sequence_size_portrait_720),
    Portrait(1080, 1920, R.string.sequence_size_portrait),
    Portrait1440(1440, 2560, R.string.sequence_size_portrait_1440),
    Portrait2160(2160, 3840, R.string.sequence_size_portrait_2160),
    Social(1080, 1350, R.string.sequence_size_social),
    Square(1080, 1080, R.string.sequence_size_square),
}

enum class FrameRate(val num: Int, val den: Int, @StringRes val label: Int) {
    Fps23976(24000, 1001, R.string.conform_fps_23976),
    Fps24(24, 1, R.string.sequence_fps_24),
    Fps25(25, 1, R.string.sequence_fps_25),
    Fps2997(30000, 1001, R.string.sequence_fps_ntsc),
    Fps30(30, 1, R.string.sequence_fps_30),
    Fps50(50, 1, R.string.conform_fps_50),
    Fps5994(60000, 1001, R.string.conform_fps_5994),
    Fps60(60, 1, R.string.sequence_fps_60),
    ;

    val rate: Rate get() = Rate(num, den)

    companion object {
        fun of(rate: Rate): FrameRate? = FrameRate.entries.firstOrNull { it.rate.sameAs(rate) }
    }
}

const val MIN_SIDE = 16
const val MAX_SIDE = 4096

fun parseSide(text: String): Int? = text.toIntOrNull()?.takeIf { it in MIN_SIDE..MAX_SIDE && it % 2 == 0 }
