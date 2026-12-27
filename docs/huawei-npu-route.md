# Huawei NPU route (ML-1, CT-7.1 to CT-7.4)

Status on 2026-12-27: detection and reporting only. Nothing Huawei is in the repository or the APK. No inference binding exists, no runnable model exists, nothing has run on a device, and Gate 7 stays blocked (`docs/device-gates.md`). Captions and matting run on LiteRT GPU or CPU.

Decision on 2026-12-27: the HiAI DDK is not used. Redistribution is not established (see Licence review). The DDK cannot turn the approved TFLite models into a loadable model (see Model conversion). No binding was written, because it could never run.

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

## Licence review (CT-7.2)

Result: not established. No Huawei file goes into the repository or the APK.

Read, and what each one says:

1. **Package licence notice** (`license/Third_Party_Open_Source_Software_Notice.doc`). The file is XML text dated 2021-04-19 and marked "HUAWEI Confidential". It covers five open-source components: OpenCV 4.2.0, google/protobuf 3.9.0, JSON for Modern C++ 3.6.1, MNN 1.0.0 and gradle 6.1.1. It does not name the DDK or any `libhiai*` file. It says: "The open source licenses prevail all other license information with regard to the respective open source software contained in the product, including but not limited to End User Software Licensing Agreement." That agreement is not in the package.
2. **HUAWEI Developers Website Terms of Use**, publish date August 10, 2022 (`https://developer.huawei.com/consumer/en/devservice/use`). Section 2: "Unless otherwise expressly stated herein, you may not use the content of the Website for any commercial purposes in any manners without Huawei's prior written consent." Downloads are allowed "for personal purposes rather than commercial purposes", and you "do not copy or release any such information on any networked computers or disseminate any such information via any form of media." These terms govern the website. They do not say whether they cover the DDK package, and they grant no redistribution right.
3. **HiAI landing page** (`https://developer.huawei.com/consumer/en/hiai`): "Integration and usage are both free-of-charge." This states a price, not a licence.
4. **Sample repository** (`huaweicodelabs/HiAI-Foundation`, repository licence Apache-2.0). It contains DDK libraries, but the repository does not say Huawei licensed them under Apache-2.0. Not sufficient. In the package, 71 of 125 headers carry an "Licensed under the Apache License, Version 2.0" notice. The `.so` files carry none.

Not readable:

- The DDK download page and the HUAWEI Developer Agreement (`doc/start/agreement-0000001052728169`) are client-rendered. curl returns a 4 KB shell with no text. Search found no HiAI-specific licence text.
- Search snippets describe Huawei's Enterprise EULA for commercial CANN packages (acceptance is tied to download and install) and the Huawei Software License Agreement 2.0 for Ascend RAGSDK. Both belong to other products, and neither is shown to cover the HiAI DDK. These were not read in full.

## Model conversion (captions and matting)

Result: the DDK in this package cannot turn either model into a loadable model. The approved models are:

- Whisper tiny: `whisper_tiny_30s_i8.tflite`, int8 TFLite, signatures `encode` and `decode`.
- Matting: MediaPipe selfie segmenter, TFLite.

Verified from the package:

- The framework enum (`ddk/ai_ddk_lib/include/register/register_fmk_types.h`) has CAFFE, MINDSPORE, TENSORFLOW and ONNX. It has no TFLite entry.
- `libhiai.so`, `libhiai_ir.so` and `libhiai_ir_build.so` contain no TFLite, ONNX, Caffe or TensorFlow parser strings or symbols. The package has no converter executable (ATC or OMG).
- The on-device build APIs take compiled or in-memory models, not model files. `hiai::AiModelBuilder::BuildModel` takes an "OM离线模型buffer" (an offline OM model buffer) and recompiles it on the device. `hiai::HiaiIrBuild::BuildIRModel` takes an in-memory `ge::Model`, which the app would have to construct from graph code.

From search snippets only, not read on the page:

- The HiAI OMG page lists Caffe 1.0, TensorFlow 2.x and ONNX opset 7 to 18. TFLite is not in the list. The page is client-rendered, so this is unverified.
- The Ascend ATC and OMG docs target Ascend chips such as the 310, not the Kirin NPU.

Consequence: the only conversion route in Huawei's documented toolchain is an external converter, and the approved TFLite models are not on its list. A route would need both models re-exported to ONNX or TF 2.x, which changes the approved models, followed by an external converter run. The int8 operators of Whisper tiny have not been checked against any of these.

Smallest thing the user must obtain: the HiAI model conversion guide and its converter, from the logged-in DDK download page. Then confirm which input formats it accepts and whether it emits an OM for the Kirin NPU in this DDK. If TFLite is not accepted, the re-export needs the user's approval.

## Sample binary (earlier sample, not the DDK in use)

I inspected `app/libs/arm64-v8a/libhiai.so` from the sample repository in a scratch directory. It is not in this project. Its SHA-256 is `9a68a469683d6439917bfed065ece71f23be02771ca911ae109de74baa274dd0`. The companion `libhiai_ir.so` is `6226d8b36e8c8640d9237bd455bb5d377e0a48369d397280434e3786d082548d`.

- Its exported inference API is C++: `hiai::AiModelMngerClient` (`Init`, `Load`, `Process`, `CheckModelCompatibility`, `UnLoadModel`), `hiai::AiModelBuilder`, `hiai::AiTensor`, and `hiai::AiModelDescription`.
- Its signatures use libc++ `std::__ndk1` types.
- It also exports C functions `HIAI_OM_*` (config and events). Their use is unknown.
- Its dynamic dependencies are `libhiai_ir.so`, `libc++_shared.so`, `liblog.so`, `libc.so`, `libm.so` and `libdl.so`.
- Its headers say dynamic AIPP is supported since DDK 100.320.010.010, and their copyright lines read 2018–2019. The sample DDK is therefore an older generation than 6.0.1.0.

## Other sources

| Item | Source | Terms | Checked |
|---|---|---|---|
| HiAI landing page | https://developer.huawei.com/consumer/en/hiai | Integration and usage free of charge. No redistribution terms. | Read |
| DDK download page | https://developer.huawei.com/consumer/en/doc/development/hiai-Library/ddk-download-0000001053590180 | Client-rendered. The package was obtained, but this page's licence gate was not read. | Not readable |
| DDK package notice | `license/Third_Party_Open_Source_Software_Notice.doc` | Open-source notice only. No DDK licence. | Read |
| Website Terms of Use | https://developer.huawei.com/consumer/en/devservice/use | Website content, not a DDK licence. | Read |
| HUAWEI Developer Agreement | https://developer.huawei.com/consumer/en/doc/start/agreement-0000001052728169 | Client-rendered shell. | Not readable |
| HiAI sample repository | https://github.com/huaweicodelabs/HiAI-Foundation | Repository licence Apache-2.0. Ships DDK binaries under the repository licence. | Read |
| Huawei Maven repository | https://developer.huawei.com/repo/ | HMS ML artifacts present. No HiAI artifact found. Probed `com/huawei/hiai/hiai-api`, `hiai-engine`, `hiai-foundation` and `hiai-hdl`; all returned 404. The probe is not exhaustive. | Probed |
| HiAI model conversion guide | https://developer.huawei.com/consumer/en/doc/hiai-Guides/model-conversion-example-0000001053125647 | Client-rendered shell. | Not readable |
| LiteRT NPU overview | https://ai.google.dev/edge/litert/android/npu/overview | Vendor list as above. | Read |
| NNAPI migration guide | https://developer.android.com/ndk/guides/neuralnetworks/migration-guide | NNAPI deprecated in Android 15. | Read |
| MindSpore Lite Kirin NPU guide | Found in search results only. The master page I tried returned 404. | Search summary says the DDK is a separate download that supplies `libhiai*.so`. | Not read |

## Blockers

1. **DDK package.** Done. Downloaded and checksum-verified (see DDK package). Kept outside the repository.
2. **Licence review (CT-7.2).** Open. Needed: the DDK licence text from the download page, or written permission from Huawei to bundle `libhiai*.so` in an APK. Until then no Huawei file goes into the repository or the APK.
3. **Reachability.** Open. Check whether an app on HarmonyOS 4.3 can load `libhiai.so`. The linker may block non-public libraries. `System.loadLibrary("hiai")` in `ml/VendorRuntime.kt` is the probe. Not run.
4. **Model conversion.** Open. No route from this package (see Model conversion). The smallest step is the converter and its input-format list from the logged-in download page.
5. **Binding.** Not written. A binding has no model to run until blocker 4 is cleared. The C++ shim cannot be compiled or run in this environment, and CI does not build it.
6. **Device run.** Gate 7 steps in `docs/device-gates.md`.

## Spike inputs (CT-7.1)

- Chip: `Build.SOC_MANUFACTURER` and `Build.SOC_MODEL`, shown in the NPU reason. Record both.
- HarmonyOS build: Settings. The PRD names 4.3.0.118.
- Runtime: result of the `libhiai.so` probe, with the exact error text.
- Model run, latency and fallback: not possible until blockers 2 to 5 are cleared.

## Current code path

- `ml/VendorRuntime.kt` probes `libhiai.so` and passes the error and SoC identity to Rust.
- `core/src/diagnostics/ml/vendor.rs` writes the reason. The SoC appears first, and only when measured.
- Routing and fallback are unchanged: NPU, then GPU, then CPU (`core/src/diagnostics/ml/route.rs`). A route is reported only when its session opened on it. The Huawei NPU never reports as used.
