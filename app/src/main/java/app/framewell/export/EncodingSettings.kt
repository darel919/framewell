package app.framewell.export

import android.content.Context
import android.media.MediaCodecInfo
import androidx.media3.common.MimeTypes
import androidx.media3.common.util.Clock
import androidx.media3.transformer.AudioEncoderSettings
import androidx.media3.transformer.Composition
import androidx.media3.transformer.DefaultAssetLoaderFactory
import androidx.media3.transformer.DefaultDecoderFactory
import androidx.media3.transformer.DefaultEncoderFactory
import androidx.media3.transformer.Effects
import androidx.media3.transformer.Transformer
import androidx.media3.transformer.VideoEncoderSettings
import com.google.common.collect.ImmutableList

private const val DELIVERY_GOP_SECONDS = 1f
private const val DELIVERY_AUDIO_BITRATE = 128_000

internal fun buildTransformer(context: Context, preset: ExportPreset): Transformer = Transformer.Builder(context)
    .setVideoMimeType(preset.videoMime)
    .setAudioMimeType(MimeTypes.AUDIO_AAC)
    .setPortraitEncodingEnabled(true)
    .setEncoderFactory(encoderFactory(context, preset))
    .setAssetLoaderFactory(ClockFirstAssets(rationalStills(assetLoaderFactory(context), preset.frameRate)))
    .build()

internal fun Composition.withExportSettings(preset: ExportPreset): Composition = Composition.Builder(sequences)
    .setEffects(Effects(effects.audioProcessors, effects.videoEffects + ExportPreviewEffect))
    .setVideoCompositorSettings(videoCompositorSettings)
    .setTransmuxAudio(transmuxAudio)
    .setTransmuxVideo(transmuxVideo)
    .experimentalSetRetainHdrFromUltraHdrImage(retainHdrFromUltraHdrImage)
    .setHdrMode(hdrModeFor(preset))
    .build()

private fun hdrModeFor(preset: ExportPreset): Int =
    if (preset.hdr) Composition.HDR_MODE_KEEP_HDR else Composition.HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL

private fun assetLoaderFactory(context: Context): DefaultAssetLoaderFactory {
    val decoders = PacedDecoderFactory(DefaultDecoderFactory.Builder(context).build())
    return DefaultAssetLoaderFactory(context, decoders, Clock.DEFAULT, null)
}

private fun encoderFactory(context: Context, preset: ExportPreset): DefaultEncoderFactory {
    val builder = DefaultEncoderFactory.Builder(context)
        .setVideoEncoderSelector { mime -> ImmutableList.copyOf(EncoderCatalog.hardwareEncodersFor(mime)) }
        .setRequestedVideoEncoderSettings(videoSettings(preset))
    if (preset.delivery != null) {
        val audio = AudioEncoderSettings.Builder().setBitrate(DELIVERY_AUDIO_BITRATE).build()
        builder.setRequestedAudioEncoderSettings(audio)
    }
    return builder.build()
}

private fun videoSettings(preset: ExportPreset): VideoEncoderSettings {
    val video = VideoEncoderSettings.Builder().setBitrate(preset.videoBitrate)
    requestedProfile(preset)?.let { profile -> video.setEncodingProfileLevel(profile, VideoEncoderSettings.NO_VALUE) }
    if (preset.delivery != null) video.setiFrameIntervalSeconds(DELIVERY_GOP_SECONDS)
    return video.build()
}

private fun requestedProfile(preset: ExportPreset): Int? = when {
    preset.hdr -> checkNotNull(EncoderCatalog.tenBitProfile(preset.videoMime)) {
        "No 10-bit profile for ${preset.videoMime}"
    }
    preset.delivery != null -> MediaCodecInfo.CodecProfileLevel.AVCProfileHigh
    else -> null
}
