# Generators

Scope: native generator clips (`ClipKind.generator`). Pattern geometry and code values live in `app/src/main/java/app/framewell/render/generator/`. The picker is `ui/timeline/GeneratorPicker.kt`. The still image is written by `render/timeline/GapImageFiles.kt`. This page covers F34 (colour bars and test generators).

Status: partial. Colour bars, the grayscale ramp, PLUGE and solid are implemented. The 1 kHz reference tone and the monitor-only bypass are not. Nothing here has been checked on a device or through the encoder.

## Patterns

| Wire name | Picker label | Content |
|---|---|---|
| `colorBars75` | Color bars 75% | RP 219-1 patterns 1 to 4 at 75% level |
| `colorBars100` | Color bars 100% | Same layout, 100% bars and a 100% white chroma reference |
| `grayRamp` | Grayscale ramp | Linear 0% to 100% across the full width |
| `pluge` | Near-black PLUGE | RP 219-1 pattern 4 across the full height |
| `solid` | Solid | Stored colour, alpha ignored |

Default duration is 5 seconds (`GENERATOR_DURATION_US` in `ui/timeline/TimelineActions.kt`). Trim, split and duplicate work as for other clips.

## Reference standard

- SMPTE RP 219-1:2014, colour bar signal. Section 4.1 gives the arrangement. Annex B (normative) gives the 8-bit, 10-bit and 12-bit coding values. Annex C (normative) gives the construction values. Table C.5 gives the row heights and Table C.2 the pattern 4 widths.
- The text of the public copy at `pub.smpte.org/doc/rp219-1/20140714-pub/rp0219-1-2014.pdf` was read for Section 4.1, Annex B, Annex C and Table C.5. Table C.1 and Figure C.1 are not in the text layer, so the bar widths in pattern 1 use the ideal equal split from Annex C.1.
- ITU-R BT.2111-3 was read as a cross-check for narrow-range coding. It is an HDR pattern for HLG and PQ and is not used for the layout. Its 10-bit narrow-range values (75% white 721, 100% white 940, black 64) agree with 180, 235 and 16 at 8 bits.
- Luma and chroma coefficients are Rec. ITU-R BT.709 (Kr 0.2126, Kg 0.7152, Kb 0.0722). With normalised Y′, PB and PR, narrow-range 8-bit codes are Y = 16 + 219 × Y′, Cb = 128 + 224 × PB and Cr = 128 + 224 × PR.

The layout follows RP 219-1 and uses the coding values listed below. The output is not certified or measured against the standard.

## Code values

The app writes full-range R′G′B′ codes (0 to 255) into a PNG. Code = round(255 × level), so 75% is 191 and 15% is 38. The Y′CbCr columns are what the same signal becomes after the BT.709 narrow-range conversion. Rows marked Annex B are listed in RP 219-1. Rows marked derived follow from the same conversion and are not listed in Annex B.

| Signal | Written R′G′B′ | Y′ | Cb | Cr | Source |
|---|---|---|---|---|---|
| 75% white | 191 191 191 | 180 | 128 | 128 | Annex B, Table B.1 |
| 75% yellow | 191 191 0 | 168 | 44 | 136 | Annex B, Table B.1 |
| 75% cyan | 0 191 191 | 145 | 147 | 44 | Annex B, Table B.1 |
| 75% green | 0 191 0 | 133 | 63 | 52 | Annex B, Table B.1 |
| 75% magenta | 191 0 191 | 63 | 193 | 204 | Annex B, Table B.1 |
| 75% red | 191 0 0 | 51 | 109 | 212 | Annex B, Table B.1 |
| 75% blue | 0 0 191 | 28 | 212 | 120 | Annex B, Table B.1 |
| 40% grey (side panels) | 102 102 102 | 104 | 128 | 128 | Annex B, Table B.1 |
| 100% white | 255 255 255 | 235 | 128 | 128 | Annex B, Table B.3 |
| 100% cyan | 0 255 255 | 188 | 154 | 16 | Annex B, Table B.2 |
| 100% blue | 0 0 255 | 32 | 240 | 118 | Annex B, Table B.2 |
| 100% yellow | 255 255 0 | 219 | 16 | 138 | Annex B, Table B.6 |
| 100% red | 255 0 0 | 63 | 102 | 240 | Annex B, Table B.6 |
| 100% green | 0 255 0 | 173 | 42 | 26 | derived |
| 100% magenta | 255 0 255 | 78 | 214 | 230 | derived |
| 0% black | 0 0 0 | 16 | 128 | 128 | Annex B, Table B.6 and B.8 |
| 15% grey (pattern 4 side panels) | 38 38 38 | 49 | 128 | 128 | Annex B, Table B.8 |
| +2% black | 5 5 5 | 20 | 128 | 128 | Annex B, Table B.8 |
| +4% black | 10 10 10 | 25 | 128 | 128 | Annex B, Table B.8 |
| −2% black | 0 0 0 (clipped) | 12 in Annex B | 128 | 128 | Annex B, Table B.8; not representable in R′G′B′ |
| Ramp | 0 to 255, linear | 16 to 235 | 128 | 128 | Annex B, Table B.6 |

## Geometry

Coordinates use a 1920 × 1080 reference raster. Each pixel maps to the reference by its fraction of the width and height, so other rasters keep the same proportions.

| Row | Reference height | Content |
|---|---|---|
| Pattern 1 | 630 (7/12) | 40% grey panel, seven bars, 40% grey panel |
| Pattern 2 | 90 (1/12) | 100% cyan, 75% white (100% in the 100% variant), 100% blue |
| Pattern 3 | 90 (1/12) | 100% yellow, ramp, 100% red |
| Pattern 4 | 270 (3/12) | 15% grey, then the widths listed below, then 15% grey |

Side panels are 240 px wide, which is 1/8 of the width each. The picture area between them is 1440 px, which is 4:3 at 1080 lines.

Pattern 1 bars are 205, 206, 206, 205, 206, 206 and 206 px wide. Pattern 4 across the picture area is 0% 309 px, 100% white 411 px, 0% 171 px, −2% 69 px, 0% 68 px, +2% 69 px, 0% 68 px, +4% 69 px and 0% 206 px. These widths come from Table C.2.

Portrait rasters use the same fractions. The picture area is 3/4 of the width, so the bars are narrower and taller than on 16:9. This is a layout choice, not an RP 219-1 portrait pattern.

## Known gaps

1. Pattern 3 has no 0% black patch to the left of the ramp and no 100% white patch to the right. The ramp fills the whole picture area. RP 219-1 Section 4.1 specifies those patches, and their widths are in Table C.1, which was not readable in the copy consulted. Pattern 3 is therefore not built to the standard.
2. The −2% step and the sub-black valley cannot be represented in full-range R′G′B′. The −2% bar is coded 0 and looks the same as 0%. The sub-black valley and super-white peak (sub-patterns *5 and *6) are not drawn, and the default 0% and 100% selections are used.
3. The PNG has no colour profile. It goes through Media3's image input and the encoder's YUV conversion. The range, matrix and preview path have not been checked on a device or through an encoder.
4. SDR only. No HDR code values or output transform are implemented.
5. The 1 kHz −20 dBFS reference tone is not implemented. Generator clips sit on video tracks, and the audio sequence builder reads only audio tracks. A tone needs a synthesised audio source added to both the preview and export sequences. That cannot be built or verified without a device run.
6. The monitor-only route that bypasses creative effects is not implemented. Generators follow ordinary rendering.

## Verification

- Annex B cross-check: an offline script converted the R′G′B′ codes with the BT.709 narrow-range formula. All 17 rows marked Annex B that the codes can represent matched exactly. The −2% row is the exception, since R′G′B′ cannot go below 0.
- Unit tests: `app/src/test/java/app/framewell/render/generator/TestPatternTest.kt` (nine tests) and `app/src/test/java/app/framewell/model/GeneratorWireTest.kt` (two tests). They were compiled with the cached Kotlin 2.5.0 compiler and run with JUnit 4.13.2 outside Gradle. All 11 passed.
- Wire format: the `Generator` schema did not change, so the core fixtures are unchanged. The generator round-trip tests in `core/tests/generator.rs` still cover the wire names.
- Not run: the Gradle build, instrumented tests, device playback, export and encoder round trips.
