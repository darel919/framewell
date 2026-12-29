#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

usage() {
  echo "usage: export-decode-suite.sh OUTPUT_DIR" >&2
  echo "       export-decode-suite.sh --device-export FILE OUTPUT_DIR [check-export-decode options]" >&2
  exit 2
}

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CHECK="$HERE/check-export-decode.sh"

run_device_export() {
  (($# >= 2)) || usage
  local file="$1" out="$2" manifest report run_manifest status=0 escaped reproduction
  shift 2
  local manifests="$out/manifests" reports="$out/reports"
  manifest="$manifests/device-export.json"
  report="$reports/device-export.txt"
  run_manifest="$out/run-manifest.json"
  mkdir -p "$manifests" "$reports"

  printf -v escaped '%q' "$file"
  reproduction="scripts/export-decode-suite.sh --device-export $escaped"
  for escaped in "$out" "$@"; do
    printf -v escaped '%q' "$escaped"
    reproduction+=" $escaped"
  done

  bash "$CHECK" "$file" "$@" --device-export --manifest "$manifest" | tee "$report" || status=$?
  if [[ -f "$manifest" ]]; then
    jq -n --arg reproduction "$reproduction" --slurpfile evidence "$manifest" \
      '{version: 1, kind: "device-export", artifact: $evidence[0].input,
        device: $evidence[0].device, build: $evidence[0].build, route: $evidence[0].route,
        independentDecoder: $evidence[0].independentDecoder, target: $evidence[0].target,
        observed: $evidence[0].observed, patches: $evidence[0].patches,
        numericSummary: $evidence[0].numericSummary, checks: $evidence[0].checks,
        reproduction: $reproduction, result: $evidence[0].result}' >"$run_manifest"
  fi

  ((status == 0)) || exit "$status"
  echo "device export decode: PASS"
}

if [[ "${1:-}" == "--device-export" ]]; then
  shift
  run_device_export "$@"
  exit 0
fi

(($# == 1)) || usage
OUT="$1"
FIXTURES="$OUT/fixtures"
MANIFESTS="$OUT/manifests"
REPORTS="$OUT/reports"
RUN_MANIFEST="$OUT/run-manifest.json"
FIXTURE_NAMES=(pq10 hlg10 sdr8)
REPRODUCTION=("scripts/export-decode-suite.sh OUTPUT_DIR")
mkdir -p "$FIXTURES" "$MANIFESTS" "$REPORTS"

BLACK_SOURCE=(-f lavfi -i color=c=black:s=256x256:r=30:d=0.2)
PQ_TAGS=(--expect-primaries bt2020 --expect-transfer smpte2084 --expect-matrix bt2020nc --expect-range tv --expect-pix-fmt yuv420p10le)
HLG_TAGS=(--expect-primaries bt2020 --expect-transfer arib-std-b67 --expect-matrix bt2020nc --expect-range tv --expect-pix-fmt yuv420p10le)
SDR_TAGS=(--expect-primaries bt709 --expect-transfer bt709 --expect-matrix bt709 --expect-range tv --expect-pix-fmt yuv420p)
BLACK_10BIT=(--sample 0,0:64,512,512 --sample 255,255:64,512,512)
BLACK_8BIT=(--sample 0,0:16,128,128 --sample 255,255:16,128,128)

make_pq() {
  ffmpeg -v error -y "${BLACK_SOURCE[@]}" \
    -vf "format=yuv420p10le,setparams=color_primaries=bt2020:color_trc=smpte2084:colorspace=bt2020nc:range=tv" \
    -c:v libx265 -preset ultrafast -x265-params lossless=1:log-level=error \
    -color_primaries bt2020 -color_trc smpte2084 -colorspace bt2020nc -color_range tv "$1"
}

make_hlg() {
  ffmpeg -v error -y "${BLACK_SOURCE[@]}" \
    -vf "format=yuv420p10le,setparams=color_primaries=bt2020:color_trc=arib-std-b67:colorspace=bt2020nc:range=tv" \
    -c:v libx265 -preset ultrafast -x265-params lossless=1:log-level=error \
    -color_primaries bt2020 -color_trc arib-std-b67 -colorspace bt2020nc -color_range tv "$1"
}

make_sdr() {
  ffmpeg -v error -y "${BLACK_SOURCE[@]}" \
    -vf "format=yuv420p,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709:range=tv" \
    -c:v libx264 -preset ultrafast -qp 0 \
    -color_primaries bt709 -color_trc bt709 -colorspace bt709 -color_range tv "$1"
}

run_check() {
  local name="$1" file="$2" args
  shift 2
  bash "$CHECK" "$file" --manifest "$MANIFESTS/$name.json" "$@" | tee "$REPORTS/$name.txt"
  printf -v args '%q ' "$@"
  REPRODUCTION+=("scripts/check-export-decode.sh OUTPUT_DIR/fixtures/$name.mp4 --manifest OUTPUT_DIR/manifests/$name.json ${args% }")
}

fixture_entry() {
  local name="$1" file="$FIXTURES/$1.mp4"
  jq -n \
    --arg id "$name" \
    --arg file "$name.mp4" \
    --arg sha256 "$(sha256sum "$file" | cut -d' ' -f1)" \
    --argjson bytes "$(stat -c %s "$file")" \
    --arg manifest "manifests/$name.json" \
    --arg report "reports/$name.txt" \
    --slurpfile check "$MANIFESTS/$name.json" \
    '{id: $id, file: $file, sha256: $sha256, bytes: $bytes, manifest: $manifest, report: $report, target: $check[0].target, result: $check[0].result}'
}

write_run_manifest() {
  local fixtures reproduction
  fixtures="$(for name in "${FIXTURE_NAMES[@]}"; do fixture_entry "$name"; done | jq -s '.')"
  reproduction="$(printf '%s\n' "${REPRODUCTION[@]}" | jq -R . | jq -s .)"
  jq -n \
    --arg revision "${FRAMEWELL_REVISION:-${GITHUB_SHA:-unavailable}}" \
    --arg decoderVersion "$(ffmpeg -version | sed -n 1p)" \
    --arg backend "${FRAMEWELL_BACKEND:-unavailable}" \
    --arg surfaceFormat "${FRAMEWELL_SURFACE_FORMAT:-unavailable}" \
    --argjson fixtures "$fixtures" \
    --argjson reproduction "$reproduction" \
    '{version: 1, revision: $revision, decoder: {name: "ffmpeg", version: $decoderVersion},
      backend: $backend, surfaceFormat: $surfaceFormat, fixtures: $fixtures, reproduction: $reproduction,
      result: (if all($fixtures[]; .result == "PASS") then "PASS" else "FAIL" end)}' >"$RUN_MANIFEST"
}

expect_rejected() {
  local label="$1" file="$2"
  shift 2
  local status=0
  bash "$CHECK" "$file" "$@" >/dev/null 2>&1 || status=$?
  if ((status == 1)); then
    echo "PASS negative control rejected: $label"
  else
    echo "FAIL negative control '$label' exited $status, expected 1"
    exit 1
  fi
}

PQ="$FIXTURES/pq10.mp4"
HLG="$FIXTURES/hlg10.mp4"
SDR="$FIXTURES/sdr8.mp4"
make_pq "$PQ"
make_hlg "$HLG"
make_sdr "$SDR"

run_check pq10 "$PQ" "${PQ_TAGS[@]}" "${BLACK_10BIT[@]}"
run_check hlg10 "$HLG" "${HLG_TAGS[@]}" "${BLACK_10BIT[@]}"
run_check sdr8 "$SDR" "${SDR_TAGS[@]}" "${BLACK_8BIT[@]}"

expect_rejected "PQ file read as HLG" "$PQ" "${HLG_TAGS[@]}"
expect_rejected "HLG file read as PQ" "$HLG" "${PQ_TAGS[@]}"
expect_rejected "PQ file read with BT.709 matrix" "$PQ" "${PQ_TAGS[@]}" --expect-matrix bt709
expect_rejected "PQ 10-bit file read as 8-bit" "$PQ" "${PQ_TAGS[@]}" --expect-pix-fmt yuv420p
expect_rejected "PQ black sample one code high" "$PQ" "${PQ_TAGS[@]}" --sample 0,0:65,512,512
expect_rejected "SDR file read as full range" "$SDR" "${SDR_TAGS[@]}" --expect-range pc
expect_rejected "SDR file read as BT.2020 primaries" "$SDR" "${SDR_TAGS[@]}" --expect-primaries bt2020
expect_rejected "SDR file read as BT.2020 matrix" "$SDR" "${SDR_TAGS[@]}" --expect-matrix bt2020nc

for manifest in "$MANIFESTS"/*.json; do
  jq -e '.result == "PASS" and (.input.sha256 | length == 64)' "$manifest" >/dev/null
  echo "manifest ok: $(basename "$manifest")"
done
write_run_manifest
echo "export decode suite: PASS"
