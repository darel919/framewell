# Huawei NPU route (ML-1, CT-7.1 to CT-7.4)

Status on 2026-12-27: detection and reporting only. No Huawei inference binding exists, no offline model exists, nothing has run on a device, and Gate 7 stays blocked (`docs/device-gates.md`). Captions and matting run on LiteRT GPU or CPU.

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

## Sources and terms

| Item | Source | Terms | Checked |
|---|---|---|---|
| HiAI landing page | https://developer.huawei.com/consumer/en/hiai | States integration and use are free of charge. No redistribution terms. | Read |
| DDK download page | https://developer.huawei.com/consumer/en/doc/development/hiai-Library/ddk-download-0000001053590180 | Unknown. The page is client-rendered, so curl returns an empty shell. The account and licence gate could not be read. | Not readable |
| HiAI sample repository | https://github.com/huaweicodelabs/HiAI-Foundation | Repository licence Apache-2.0 (GitHub API). Last push 2022-07-06. Contains DDK binaries in `app/libs` and `IRBuild/ddk`. No separate licence for those binaries in the tree. | Read |
| Huawei Maven repository | https://developer.huawei.com/repo/ | HMS ML artifacts are present. No HiAI artifact was found. Probed `com/huawei/hiai/hiai-api`, `hiai-engine`, `hiai-foundation` and `hiai-hdl`; all returned 404. The probe is not exhaustive. | Probed |
| LiteRT NPU overview | https://ai.google.dev/edge/litert/android/npu/overview | Vendor list as above. | Read |
| NNAPI migration guide | https://developer.android.com/ndk/guides/neuralnetworks/migration-guide | NNAPI deprecated in Android 15. | Read |
| MindSpore Lite Kirin NPU guide | Found in search results only. The master page I tried returned 404. | Search summary says the DDK is a separate download that supplies `libhiai*.so`. | Not read |

Huawei's terms for the DDK have not been read. CT-7.2 requires a written licence review before any Huawei library ships in the APK. None exists.

## What the sample binary shows

I inspected `app/libs/arm64-v8a/libhiai.so` from the sample repository in a scratch directory. It is not in this project. Its SHA-256 is `9a68a469683d6439917bfed065ece71f23be02771ca911ae109de74baa274dd0`. The companion `libhiai_ir.so` is `6226d8b36e8c8640d9237bd455bb5d377e0a48369d397280434e3786d082548d`.

- Its exported inference API is C++: `hiai::AiModelMngerClient` (`Init`, `Load`, `Process`, `CheckModelCompatibility`, `UnLoadModel`), `hiai::AiModelBuilder`, `hiai::AiTensor`, and `hiai::AiModelDescription`.
- Its signatures use libc++ `std::__ndk1` types.
- It also exports C functions `HIAI_OM_*` (config and events). Their use is unknown.
- Its dynamic dependencies are `libhiai_ir.so`, `libc++_shared.so`, `liblog.so`, `libc.so`, `libm.so` and `libdl.so`.
- Its headers say dynamic AIPP is supported since DDK 100.320.010.010, and their copyright lines read 2018–2019. The sample DDK is therefore an old generation.

Consequence: a binding needs a C++ shim built against the same libc++ and the DDK headers. The sample DDK is too old to rely on. The real version must come from the download page.

## Blockers

1. **DDK package.** The user must download it from the DDK page above, in a browser, and keep it outside the repository. Record the package name, version, SHA-256 and licence text here before any use.
2. **Licence review (CT-7.2).** Read the DDK terms and the developer agreement. Until then, no Huawei binary goes into the APK.
3. **Reachability.** Check whether an app on HarmonyOS 4.3 can load `libhiai.so`. The linker may block non-public libraries. `System.loadLibrary("hiai")` in `ml/VendorRuntime.kt` is the probe.
4. **Offline model.** Neither Whisper tiny (`litert-community/whisper-tiny`) nor the MediaPipe selfie segmenter has a `.om` build. Conversion needs CANN or ATC tooling. Whether that tooling accepts the TFLite files is not verified. Operator coverage (CT-7.4) is unknown.
5. **Binding.** The C++ shim cannot be compiled or run in this environment. CI does not build it. This is the main reason no inference code was written.
6. **Device run.** Gate 7 steps in `docs/device-gates.md`.

## Spike inputs (CT-7.1)

- Chip: `Build.SOC_MANUFACTURER` and `Build.SOC_MODEL`, shown in the NPU reason. Record both.
- HarmonyOS build: Settings. The PRD names 4.3.0.118.
- Runtime: result of the `libhiai.so` probe, with the exact error text.
- Model run, latency and fallback: not possible until blockers 1 to 5 are cleared.

## Current code path

- `ml/VendorRuntime.kt` probes `libhiai.so` and passes the error and SoC identity to Rust.
- `core/src/diagnostics/ml/vendor.rs` writes the reason. The SoC appears first, and only when measured.
- Routing and fallback are unchanged: NPU, then GPU, then CPU (`core/src/diagnostics/ml/route.rs`). A route is reported only when its session opened on it. The Huawei NPU never reports as used.
