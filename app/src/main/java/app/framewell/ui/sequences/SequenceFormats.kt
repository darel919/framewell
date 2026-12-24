package app.framewell.ui.sequences

import androidx.annotation.StringRes
import app.framewell.R

enum class FrameSize(val width: Int, val height: Int, @StringRes val label: Int) {
    Landscape(1920, 1080, R.string.sequence_size_landscape),
    Portrait(1080, 1920, R.string.sequence_size_portrait),
    Social(1080, 1350, R.string.sequence_size_social),
    Square(1080, 1080, R.string.sequence_size_square),
}

enum class FrameRate(val num: Int, val den: Int, @StringRes val label: Int) {
    Fps24(24, 1, R.string.sequence_fps_24),
    Fps25(25, 1, R.string.sequence_fps_25),
    Fps30(30, 1, R.string.sequence_fps_30),
    Fps60(60, 1, R.string.sequence_fps_60),
    Ntsc(30000, 1001, R.string.sequence_fps_ntsc),
}

const val MIN_SIDE = 16
const val MAX_SIDE = 4096

fun parseSide(text: String): Int? = text.toIntOrNull()?.takeIf { it in MIN_SIDE..MAX_SIDE && it % 2 == 0 }
