#!/usr/bin/env bash
set -euo pipefail

DDK_VERSION="6.0.1.0"
DDK_PAGE="ddk-download-0000001053590180"
DDK_ZIP_NAME="CANN-Kit-6.0.1.0.zip"
DDK_ZIP_SHA256="a83671d469285b7aa774f17b7b8d6114e9d09b3d93d7bf786b400a633c100526"
TOOLS_VERSION="6.0.1.0"
TOOLS_PAGE="tools-download-0000001060044334"
TOOLS_ZIP_NAME="DDK-tools-6.0.1.0.zip"
TOOLS_ZIP_SHA256="a46c9b345096d06db802c570ab6b98485403e802b49aa691a10077a96e5d44af"
DOC_API="https://svc-drcn.developer.huawei.com/community/servlet/consumer/cn/documentPortal/getDocumentById"
OMG_VMEM_KB=4000000
SELFIE_URL="https://huggingface.co/onnx-community/mediapipe_selfie_segmentation/resolve/be49485c8e027524be38591817fc5cd31bd9d00e/onnx/model.onnx"
SELFIE_SHA256="3241ac4ad8aa35bdaf33946776db29f7c283a413aa0b0dacb9483594b4531aad"
WHISPER_URL="https://huggingface.co/onnx-community/whisper-tiny/resolve/ff4177021cc41f7db950912b73ea4fdf7d01d8e7/onnx/encoder_model.onnx"
WHISPER_SHA256="6642befb640f950d4a8cbbd17834d59e7e75f575b81ccf213e06b050623ab1dd"
RUNTIME_LIBS=(
  "libhiai.so 02ebcbb035412f8c0f69a9c9ee2c8b11b8a1a61b02c81e70f0e1b6bfeb0d6c23"
  "libhiai_ir.so d19722e0863e2e5eabed79531e6d32b3a142528934e055ab42200b08489d2228"
  "libhiai_model_compatible.so b208045dcf5a3d772f8f5ab506d75e165b97ad2f6fcc89bc5bae313c1d99ea12"
)
VENDOR="${HUAWEI_NPU_VENDOR_DIR:-}"
WORK=""
STAGE=""
CONVERT=""
DDK_ROOT=""
TOOLS_ROOT=""

RESOLVE_PY=$(cat <<'PY'
import html, json, re, sys, urllib.parse
name = sys.argv[1]
document = json.load(sys.stdin)
body = ((document.get("value") or {}).get("content") or {}).get("content", "")
links = {html.unescape(href).strip() for href in re.findall(r'href="([^"]+)"', body)}


def file_name(link):
    parts = urllib.parse.urlsplit(link)
    return urllib.parse.unquote(parts.path).rsplit("/", 1)[-1]


matches = sorted(link for link in links if urllib.parse.urlsplit(link).scheme == "https" and file_name(link) == name)
if len(matches) != 1:
    sys.exit(f"expected one download link named {name}, found {len(matches)}")
print(matches[0])
PY
)

fail() {
  printf 'fetch-huawei-npu: %s\n' "$*" >&2
  exit 1
}

verify_sha256() {
  local actual
  actual=$(sha256sum "$1" | cut -d' ' -f1)
  [[ "$actual" == "$2" ]] || fail "checksum mismatch for $1: expected $2, got $actual"
}

resolve_link() {
  local page=$1 file_name=$2
  printf '{"objectId":"%s","language":"en"}' "$page" \
    | curl -fsS --retry 3 -H 'Content-Type: application/json' --data-binary @- "$DOC_API" \
    | python3 -I -c "$RESOLVE_PY" "$file_name"
}

download_verified() {
  local url=$1 sha=$2 dest=$3
  curl -fsSL --retry 3 --proto '=https' --tlsv1.2 -o "$dest" "$url"
  verify_sha256 "$dest" "$sha"
}

download_sdk() {
  local ddk_url tools_url
  ddk_url=$(resolve_link "$DDK_PAGE" "$DDK_ZIP_NAME")
  tools_url=$(resolve_link "$TOOLS_PAGE" "$TOOLS_ZIP_NAME")
  download_verified "$ddk_url" "$DDK_ZIP_SHA256" "$WORK/$DDK_ZIP_NAME"
  download_verified "$tools_url" "$TOOLS_ZIP_SHA256" "$WORK/$TOOLS_ZIP_NAME"
  mkdir -p "$DDK_ROOT" "$TOOLS_ROOT"
  unzip -q "$WORK/$DDK_ZIP_NAME" -d "$DDK_ROOT"
  unzip -q "$WORK/$TOOLS_ZIP_NAME" -d "$TOOLS_ROOT"
}

locate_sdk() {
  if [[ -n "$VENDOR" ]]; then
    DDK_ROOT="$VENDOR/$DDK_VERSION"
    TOOLS_ROOT="$VENDOR/tools-$TOOLS_VERSION"
  else
    DDK_ROOT="$WORK/ddk"
    TOOLS_ROOT="$WORK/tools"
    download_sdk
  fi
  [[ -d "$DDK_ROOT/ddk/ai_ddk_lib/lib64" && -d "$TOOLS_ROOT/tools/tools_omg/master/lib64" ]] \
    || fail "SDK files not found under $DDK_ROOT and $TOOLS_ROOT"
  chmod +x "$TOOLS_ROOT/tools/tools_omg/master/omg"
}

verify_runtime_libs() {
  local pin name sha
  for pin in "${RUNTIME_LIBS[@]}"; do
    read -r name sha <<<"$pin"
    verify_sha256 "$DDK_ROOT/ddk/ai_ddk_lib/lib64/$name" "$sha"
  done
}

source_model() {
  local name=$1 url=$2 sha=$3 dest="$CONVERT/$1"
  if [[ -n "$VENDOR" && -f "$VENDOR/models/$name" ]]; then
    cp "$VENDOR/models/$name" "$dest"
    verify_sha256 "$dest" "$sha"
  else
    download_verified "$url" "$sha" "$dest"
  fi
}

convert_model() {
  local name=$1 shape=$2 omg_dir="$TOOLS_ROOT/tools/tools_omg/master" log="$CONVERT/$1.log"
  if ! (
    cd "$CONVERT" \
      && ulimit -v "$OMG_VMEM_KB" \
      && LD_LIBRARY_PATH="$omg_dir/lib64" "$omg_dir/omg" --model="$name.onnx" --framework=5 \
        --output="$name" --input_shape="$shape" > "$log" 2>&1
  ); then
    if [[ -f "$log" ]]; then
      tail -n 40 "$log" >&2
    fi
    fail "omg conversion failed for $name.onnx"
  fi
  grep -q 'OMG generate offline model success' "$log" || fail "omg did not report success for $name.onnx"
  [[ -s "$CONVERT/$name.om" ]] || fail "omg produced no $name.om"
}

stage_outputs() {
  local pin name
  mkdir -p "$STAGE/jniLibs/arm64-v8a" "$STAGE/assets/npu"
  for pin in "${RUNTIME_LIBS[@]}"; do
    read -r name _ <<<"$pin"
    cp "$DDK_ROOT/ddk/ai_ddk_lib/lib64/$name" "$STAGE/jniLibs/arm64-v8a/$name"
  done
  cp -r "$DDK_ROOT/ddk/ai_ddk_lib/include" "$STAGE/include"
  cp "$CONVERT/selfie.om" "$CONVERT/whisper-encoder.om" "$STAGE/assets/npu/"
  write_manifest
}

write_manifest() {
  {
    printf 'ddk_version=%s\n' "$DDK_VERSION"
    printf 'tools_version=%s\n' "$TOOLS_VERSION"
    printf 'ddk_zip_sha256=%s\n' "$DDK_ZIP_SHA256"
    printf 'tools_zip_sha256=%s\n' "$TOOLS_ZIP_SHA256"
    printf 'selfie_onnx_url=%s\n' "$SELFIE_URL"
    printf 'selfie_onnx_sha256=%s\n' "$SELFIE_SHA256"
    printf 'whisper_encoder_onnx_url=%s\n' "$WHISPER_URL"
    printf 'whisper_encoder_onnx_sha256=%s\n' "$WHISPER_SHA256"
    (cd "$STAGE" && find jniLibs assets include -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum)
  } > "$STAGE/manifest.txt"
}

main() {
  [[ $# -eq 1 && -n "$1" ]] || fail "usage: fetch-huawei-npu.sh <output-dir named huawei-npu>"
  local out parent tool
  out=$(realpath -m "$1")
  [[ "$(basename "$out")" == "huawei-npu" ]] || fail "output directory must be named huawei-npu: $out"
  for tool in curl python3 sha256sum unzip realpath; do
    command -v "$tool" > /dev/null || fail "missing required tool: $tool"
  done
  parent=$(dirname "$out")
  mkdir -p "$parent"
  rm -rf "$out"
  WORK=$(mktemp -d)
  STAGE=$(mktemp -d "$parent/.huawei-npu.XXXXXX")
  trap 'rm -rf "$WORK" "$STAGE"' EXIT
  CONVERT="$WORK/convert"
  mkdir -p "$CONVERT"
  locate_sdk
  verify_runtime_libs
  source_model selfie.onnx "$SELFIE_URL" "$SELFIE_SHA256"
  source_model whisper-encoder.onnx "$WHISPER_URL" "$WHISPER_SHA256"
  convert_model selfie "pixel_values:1,3,256,256"
  convert_model whisper-encoder "input_features:1,80,3000"
  stage_outputs
  mv "$STAGE" "$out"
  printf 'fetch-huawei-npu: staged %s\n' "$out"
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  main "$@"
fi
