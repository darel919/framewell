# Huawei NPU route (ML-1, CT-7.1 to CT-7.4)

Status on 2026-12-27: built for matting and the caption encoder, never run on a device, and left out of public releases (see Licence basis). Gate 7 stays blocked (`docs/device-gates.md`). Where the route is unavailable, captions and matting run on LiteRT GPU or CPU.

The sections below on model conversion record the earlier finding that the DDK cannot convert the TFLite models; the build converts ONNX models instead.

## Route choice

| Route | Reaches the Kirin NPU? | Result |
|---|---|---|
| LiteRT NPU delegate | No. Google's NPU overview lists Qualcomm, MediaTek, Google Tensor, Intel and Apple. Huawei is not listed. | Not available |
| NNAPI | Excluded by PRD ML-1. Google deprecated it in Android 15. | Not used |
| HiAI DDK (`libhiai.so`, loaded from the device at run time) | Designed for it. Reachability from an Android app on HarmonyOS 4.3 is unverified. | Chosen. Blocked, see below |
| MindSpore Lite with the HiAI DDK | Also needs the DDK. | Alternative for CT-7.3. Not evaluated |

The chosen route is the HiAI DDK. The app does not bundle it (CT-7.2). The app loads `libhiai.so` from the device when present (`ml/VendorRuntime.kt`).

## Target device

Huawei's Kuwait English spec page for MatePad Mini lists `PROCESSOR Kirin 9010B, Hexa-core` and `OPERATING SYSTEM HarmonyOS 4.3.0` ([spec page](https://consumer.huawei.com/kw-en/tablets/matepad-mini/specs/)). The page does not name MLR-W09. Linking that model to this page is an inference. Some unofficial sites list the chip as Kirin 9010 with eight cores. Treat the chip as unconfirmed until the device reports it.

The app reads `Build.SOC_MANUFACTURER` and `Build.SOC_MODEL`, both added in API 31 ([Build reference](https://developer.android.com/reference/android/os/Build)). It reports them in the NPU reason only when the device gives a value other than `unknown` or empty.

## DDK package

| Item | Value |
|---|---|
| Name | Huawei CANN Kit (HiAI DDK) 6.0.1.0, HarmonyOS build (`README.txt`) |
| Version in `ddk_info` | `HiAI_DDK_100.600.020.010` |
| Source | https://developer.huawei.com/consumer/en/doc/development/hiai-Library/ddk-download-0000001053590180, downloaded 2026-12-27 |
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

Public releases therefore leave the libraries out. `release.yml` fetches them only when the repository variable `FRAMEWELL_SHIP_HUAWEI_NPU` is `true`. Set it after Huawei confirms in writing. Pull request builds still include them for device testing, and their artifacts are visible to others while the repository is public.

## Model conversion

An earlier version of this document said no conversion route existed. That was wrong. The converter is a separate public download:

| Item | Value |
|---|---|
| Tools package | `DDK-tools-6.0.1.0.zip`, page `tools-download-0000001060044334` |
| SHA-256 | `a46c9b345096d06db802c570ab6b98485403e802b49aa691a10077a96e5d44af` |
| Converter | `tools/tools_omg/omg`, x86_64 Linux, reads Caffe, TensorFlow, ONNX and MindSpore |
| Selfie segmenter | `onnx-community/mediapipe_selfie_segmentation` rev `be49485c8e027524be38591817fc5cd31bd9d00e`, Apache-2.0 |
| Whisper tiny encoder | `onnx-community/whisper-tiny` rev `ff4177021cc41f7db950912b73ea4fdf7d01d8e7`, derived from OpenAI Whisper (MIT); the conversion repository states no licence |

Both converted successfully. TFLite files are not accepted, so the ONNX exports are used.

## How the app uses it

- `core/src/diagnostics/ml/vendor.rs` allows the route on a Kirin or unidentified SoC.
- `ml/npu/` loads `libframewell_npu.so` (`app/src/main/cpp/huawei_npu/npu_jni.cpp`).
- Matting runs the whole segmenter on the NPU. Captions run only the encoder; the decoder stays on LiteRT.
- On the first frame or audio window the NPU output is compared with the current route (`core/src/diagnostics/ml/agreement.rs`). A mismatch or any error falls back.
- A build without the downloaded files still works and never uses the NPU.

## Unverified

No device run. Whether HarmonyOS 4.3 on the MatePad Mini loads the libraries, whether the models load on its NPU, speed, power use and the agreement thresholds are all unmeasured. Follow Gate 7 in `docs/device-gates.md`.
