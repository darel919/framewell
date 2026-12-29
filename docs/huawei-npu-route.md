# Huawei NPU route (ML-1, CT-7.1 to CT-7.4)

Status on 2026-12-27: built for matting and the caption encoder, never run on a device, and included in builds (see Licence basis). Gate 7 stays blocked (`docs/device-gates.md`). Where the route is unavailable, captions and matting run on LiteRT GPU or CPU.

The sections below on model conversion record the earlier finding that the DDK cannot convert the TFLite models; the build converts ONNX models instead.

## Route choice

| Route | Reaches the Kirin NPU? | Result |
|---|---|---|
| LiteRT NPU delegate | Google lists its supported chip families. Kirin is absent. | LiteRT remains the GPU/CPU fallback on the MatePad. [Google AI Edge](https://developers.google.com/edge/litert/android/npu/overview) |
| NNAPI | Hardware acceleration requires an accessible vendor driver. Reachability on this tablet is unverified. | ML-1 excludes NNAPI. Android deprecated it in Android 15. [Android NDK](https://developer.android.com/ndk/guides/neuralnetworks) |
| Android CANN DDK, formerly HiAI Foundation | Huawei documents Android APK integration using a DDK client. The Kirin 9010B and HarmonyOS 4.3 combination still needs a device run. | Chosen. [Huawei JNI integration](https://developer.huawei.com/consumer/en/doc/hiai-guides/compiling-the-jni-0000001052751847/) |
| HarmonyOS CANN Kit APIs | Huawei documents native HarmonyOS APIs that bind the model to `HIAI_F`. | The documented example targets a HarmonyOS app. [Huawei model integration](https://developer.huawei.com/consumer/en/doc/HarmonyOS-Guides/cannkit-integration-model/) |
| MindSpore Lite with the HiAI DDK | MindSpore Lite 2.8.0 requires DDK 100.510.010.010 for Kirin. | It still needs Huawei binaries and adds another runtime. [MindSpore integration](https://www.mindspore.cn/lite/docs/en/r2.8.0/advanced/third_party/npu_info.html) |

The optional APK bridge loads the packaged DDK client at runtime. Whether the tablet exposes a device copy of `libhiai.so` to this APK is unverified. Android 12 and later restrict vendor libraries to those the system exposes and the app requests. [Android manifest documentation](https://developer.android.com/guide/topics/manifest/uses-native-library-element)

Huawei's Maven documentation lists `huawei-hiai-pdk:1.0.0` and `huawei-hiai-vision-ove:10.0.4.307` for HiAI Engine. We retrieved the POM for `huawei-hiai-computecapability:11.0.2.300` anonymously. Huawei documents it as an optional update to the NPU operator library that still requires the native DDK for model inference. Framewell uses the standalone CANN DDK archive. [HiAI Engine Maven guide](https://developer.huawei.com/consumer/en/doc/hiai-Guides/android-studio-access-0000001054356828/) · [Compute-capability integration](https://developer.huawei.com/consumer/en/doc/hiai-guides/integration-0000001105764366)

## Target device

Huawei's Kuwait English spec page for MatePad Mini lists `PROCESSOR Kirin 9010B, Hexa-core` and `OPERATING SYSTEM HarmonyOS 4.3.0` ([spec page](https://consumer.huawei.com/kw-en/tablets/matepad-mini/specs/)). The page does not name MLR-W09. Linking that model to this page is an inference. Some unofficial sites list the chip as Kirin 9010 with eight cores. Treat the chip as unconfirmed until the device reports it.

The app reads `Build.SOC_MANUFACTURER` and `Build.SOC_MODEL`, both added in API 31 ([Build reference](https://developer.android.com/reference/android/os/Build)). It reports them in the NPU reason only when the device gives a value other than `unknown` or empty.

## DDK package

| Item | Value |
|---|---|
| Name | Huawei CANN Kit (HiAI DDK) 6.0.1.0, HarmonyOS build (`README.txt`) |
| Version in `ddk_info` | `HiAI_DDK_100.600.020.010` |
| Source | [Huawei DDK downloads](https://developer.huawei.com.cn/consumer/cn/doc/hiai-Library/ddk-download-0000001053590180), `CANN-Kit-6.0.1.0.zip`, downloaded anonymously on 2026-12-27 |
| Archive SHA-256 | `a83671d469285b7aa774f17b7b8d6114e9d09b3d93d7bf786b400a633c100526`. Checked with `sha256sum`; it matches the value in `README.txt`. |
| Location | `/workspace/.vendor/huawei-hiai/CANN-Kit-6.0.1.0.zip`, and the extracted tree `/workspace/.vendor/huawei-hiai/6.0.1.0/`. Both are outside the repository. |
| Contents | 154 files, 8.8 MB. Runtime libraries in `ai_ddk_lib/lib` and `lib64`, an LLM engine library in `hiai_lm_engine/lib64`, headers under `ai_ddk_lib/include`, and one licence notice. No executables. |

Key files, SHA-256 from the extracted tree:

| File | SHA-256 |
|---|---|
| `ddk/ai_ddk_lib/lib64/libhiai.so` | `02ebcbb035412f8c0f69a9c9ee2c8b11b8a1a61b02c81e70f0e1b6bfeb0d6c23` |
| `ddk/ai_ddk_lib/lib64/libhiai_ir.so` | `d19722e0863e2e5eabed79531e6d32b3a142528934e055ab42200b08489d2228` |
| `ddk/ai_ddk_lib/lib64/libhiai_ir_build.so` | `8c78ef4e4ca4be1c064b47b8466986bdf0a924168db494e6e566aba95f8534c9` |
| `ddk/hiai_lm_engine/lib64/libhiai_llm_engine.so` | `7ba643bbe617f73728b9de6490377d400c63fbb22dd543bbb4ec524e48853a84` |
| `license/Third_Party_Open_Source_Software_Notice.doc` | `9a3408f3aeca8976081af0662672f71fc46da3feaab4f6e6ee0ea54ae86d8cee` |

Checks run on the package: `sha256sum`, `strings`, `readelf --dyn-syms`, `find -perm -u+x`, and reading the headers. No build, test or device run.

## Licence basis (CT-7.2)

Reviewed on 2026-12-27. No written right to redistribute the Huawei libraries was found.

- The DDK is covered by the [HiAI service agreement](https://terms-drcn.platform.hicloud.com/agreementservice/developer/getAgreementTemplate?agrType=1008&country=cn&language=zh_cn&version=2019122401) (Chinese, dated 2019-12-24; no later or English text was found). Clause 2.1(3) limits use of the binaries to the agreed scope, 2.1(5) forbids modification and reverse engineering, and 9.2 forbids sublicensing. It grants no redistribution right.
- It supplements the [HUAWEI Developers Service Agreement](https://terms-drcn.platform.dbankcloud.cn/agreementservice/developer/getAgreementTemplate?agrType=1000&country=ove&language=en_us&version=2026011301) (2026-01-13). Clause 4.3 forbids distributing Huawei software, including SDKs, without prior express written consent.
- Huawei's "Compiling JNI" guide tells developers to package `libhiai.so`, `libhiai_ir.so` and `libhiai_model_compatible.so` in their app. A guide is not the written consent that clause 4.3 names.
- The package's only licence file is an open-source notice.

Decision by the project owner on 2026-12-27: ship the libraries in releases and pull request builds, following the integration guide. The risk that Huawei objects under clause 4.3 is accepted.

## Model conversion

An earlier version of this document said no conversion route existed. That was wrong. The converter is a separate public download:

| Item | Value |
|---|---|
| Tools package | [Huawei tools downloads](https://developer.huawei.com/consumer/en/doc/hiai-Library/tools-download-0000001060044334), `DDK-tools-6.0.1.0.zip` |
| SHA-256 | `a46c9b345096d06db802c570ab6b98485403e802b49aa691a10077a96e5d44af` |
| Converter | `tools/tools_omg/omg`, x86_64 Linux, reads Caffe, TensorFlow, ONNX and MindSpore |
| Selfie segmenter | `onnx-community/mediapipe_selfie_segmentation` rev `be49485c8e027524be38591817fc5cd31bd9d00e`, Apache-2.0 |
| Whisper tiny encoder | `onnx-community/whisper-tiny` rev `ff4177021cc41f7db950912b73ea4fdf7d01d8e7`, derived from OpenAI Whisper (MIT); the conversion repository states no licence |

Both ONNX files converted successfully. Their verified SHA-256 digests are `3241ac4ad8aa35bdaf33946776db29f7c283a413aa0b0dacb9483594b4531aad` for the segmenter and `6642befb640f950d4a8cbbd17834d59e7e75f575b81ccf213e06b050623ab1dd` for the encoder. See [Huawei's documented model formats](https://developer.huawei.com/consumer/en/doc/hiai-Guides/model-conversion-example-0000001053125647/).

## How the app uses it

- `core/src/diagnostics/ml/vendor.rs` allows the route on a Kirin or unidentified SoC.
- `ml/npu/` loads `libframewell_npu.so` (`app/src/main/cpp/huawei_npu/npu_jni.cpp`).
- Matting runs the whole segmenter on the NPU. Captions run only the encoder; the decoder stays on LiteRT.
- On the first frame or audio window Rust compares the NPU output with the LiteRT reference (`core/src/diagnostics/ml/agreement.rs`). On a recoverable runtime error, matting restarts with a fresh writer on LiteRT. Captions switch the encoder to LiteRT for the rest of the clip and report the routes that supplied outputs.
- The segmenter bridge reads planar 32-bit float sRGB code values transformed from a Rec.709 SDR source. It writes 32-bit float mask confidence values. The speech encoder reads 32-bit float log-mel features and writes 32-bit float hidden states.
- A build without the downloaded files still works and never uses the NPU.

## Unverified

No device run. APK runtime reachability, model execution, latency, power use and the agreement thresholds all need measurement. CT-7.4 needs on-device operator placement data for both converted models. Follow Gate 7 in `docs/device-gates.md`.
