package app.framewell.export

import android.content.Context
import androidx.media3.common.MimeTypes
import androidx.media3.common.util.Clock
import androidx.media3.effect.FrameDropEffect
import androidx.media3.transformer.Composition
import androidx.media3.transformer.DefaultAssetLoaderFactory
import androidx.media3.transformer.DefaultDecoderFactory
import androidx.media3.transformer.DefaultEncoderFactory
import androidx.media3.transformer.Effects
import androidx.media3.transformer.Transformer
import androidx.media3.transformer.VideoEncoderSettings

internal fun buildTransformer(context: Context, preset: ExportPreset): Transformer = Transformer.Builder(context)
    .setVideoMimeType(preset.videoMime)
    .setAudioMimeType(MimeTypes.AUDIO_AAC)
    .setEncoderFactory(encoderFactory(context, preset))
    .setAssetLoaderFactory(assetLoaderFactory(context))
    .build()

internal fun Composition.withExportSettings(preset: ExportPreset, capFrameRate: Boolean): Composition = Composition.Builder(sequences)
    .setEffects(if (capFrameRate) effectsCappedAt(preset.fps) else effects)
    .setVideoCompositorSettings(videoCompositorSettings)
    .setTransmuxAudio(transmuxAudio)
    .setTransmuxVideo(transmuxVideo)
    .experimentalSetRetainHdrFromUltraHdrImage(retainHdrFromUltraHdrImage)
    .setHdrMode(hdrModeFor(preset))
    .build()

private fun Composition.effectsCappedAt(fps: Int): Effects = Effects(
    effects.audioProcessors,
    effects.videoEffects + FrameDropEffect.createDefaultFrameDropEffect(fps.toFloat()),
)

private fun hdrModeFor(preset: ExportPreset): Int =
    if (preset.hdr) Composition.HDR_MODE_KEEP_HDR else Composition.HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL

private fun assetLoaderFactory(context: Context): DefaultAssetLoaderFactory {
    val decoders = PacedDecoderFactory(DefaultDecoderFactory.Builder(context).build())
    return DefaultAssetLoaderFactory(context, decoders, Clock.DEFAULT, null)
}

private fun encoderFactory(context: Context, preset: ExportPreset): DefaultEncoderFactory {
    val video = VideoEncoderSettings.Builder().setBitrate(preset.videoBitrate)
    if (preset.hdr) {
        val profile = checkNotNull(EncoderCatalog.tenBitProfile(preset.videoMime)) { "No 10-bit profile for ${preset.videoMime}" }
        video.setEncodingProfileLevel(profile, VideoEncoderSettings.NO_VALUE)
    }
    return DefaultEncoderFactory.Builder(context).setRequestedVideoEncoderSettings(video.build()).build()
}
