package app.framewell.ui.viewer.guides

import androidx.compose.ui.geometry.Rect

internal fun insetRect(picture: Rect, insets: GuideInsets): Rect = Rect(
    left = picture.left + picture.width * insets.left,
    top = picture.top + picture.height * insets.top,
    right = picture.right - picture.width * insets.right,
    bottom = picture.bottom - picture.height * insets.bottom,
)

internal fun coverCropRect(picture: Rect, aspect: Float): Rect =
    if (picture.width / picture.height > aspect) {
        val width = picture.height * aspect
        val left = picture.center.x - width / 2f
        Rect(left, picture.top, left + width, picture.bottom)
    } else {
        val height = picture.width / aspect
        val top = picture.center.y - height / 2f
        Rect(picture.left, top, picture.right, top + height)
    }
