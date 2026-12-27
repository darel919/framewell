#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

declare -A EXPECT=()
declare -A STREAM=()
declare -A FRAME=()
SAMPLES=()
FILE=""
TIME=0
TOLERANCE=0
FAILURES=0
WORK=""
MANIFEST=""
TOOL=""
RESULTS=()

usage() {
  cat >&2 <<'USAGE'
usage: check-export-decode.sh FILE [options]
  --manifest FILE           write a JSON evidence manifest for this run
  --time SECONDS            frame to decode (default 0)
  --expect-primaries NAME   ffprobe color_primaries, for example bt709 or bt2020
  --expect-transfer NAME    ffprobe color_transfer, for example bt709, smpte2084 or arib-std-b67
  --expect-matrix NAME      ffprobe color_space, for example bt709 or bt2020nc
  --expect-range NAME       ffprobe color_range, tv or pc
  --expect-pix-fmt NAME     yuv420p or yuv420p10le
  --sample X,Y:Y,CB,CR      coded codes at luma X,Y and chroma X/2,Y/2 (repeatable)
  --tolerance CODES         allowed code difference for samples (default 0)
exit status: 0 all checks pass, 1 a check failed, 2 usage or tool error
USAGE
  exit 2
}

die() {
  echo "check-export-decode: $*" >&2
  exit 2
}

note() {
  echo "$*"
  RESULTS+=("$*")
}

pass() {
  note "PASS $*"
}

fail() {
  note "FAIL $*"
  FAILURES=$((FAILURES + 1))
}

parse_args() {
  while (($# > 0)); do
    case "$1" in
      --manifest) MANIFEST="${2:?missing value for --manifest}"; shift 2 ;;
      --time) TIME="${2:?missing value for --time}"; shift 2 ;;
      --expect-primaries) EXPECT[color_primaries]="${2:?}"; shift 2 ;;
      --expect-transfer) EXPECT[color_transfer]="${2:?}"; shift 2 ;;
      --expect-matrix) EXPECT[color_space]="${2:?}"; shift 2 ;;
      --expect-range) EXPECT[color_range]="${2:?}"; shift 2 ;;
      --expect-pix-fmt) EXPECT[pix_fmt]="${2:?}"; shift 2 ;;
      --sample) SAMPLES+=("${2:?missing value for --sample}"); shift 2 ;;
      --tolerance) TOLERANCE="${2:?missing value for --tolerance}"; shift 2 ;;
      *) usage ;;
    esac
  done
}

parse_into() {
  local -n target=$1
  local key value
  while IFS='=' read -r key value; do
    case "$value" in
      N/A | unknown) value="" ;;
    esac
    target[$key]="$value"
  done <<<"$2"
}

bytes_per_sample() {
  case "$1" in
    yuv420p) echo 1 ;;
    yuv420p10le) echo 2 ;;
    *) die "unsupported pixel format '$1' (yuv420p and yuv420p10le are supported)" ;;
  esac
}

check_expectations() {
  local key
  for key in color_primaries color_transfer color_space color_range pix_fmt; do
    [[ -n "${EXPECT[$key]:-}" ]] || continue
    if [[ "${STREAM[$key]:-}" == "${EXPECT[$key]}" ]]; then
      pass "$key=${STREAM[$key]}"
    else
      fail "$key expected ${EXPECT[$key]}, stream reports ${STREAM[$key]:-nothing}"
    fi
  done
}

check_frame_agreement() {
  local key frame_value
  for key in color_primaries color_transfer color_space color_range; do
    frame_value="${FRAME[$key]:-}"
    if [[ -z "$frame_value" ]]; then
      note "UNAVAILABLE frame $key at ${TIME}s"
    elif [[ "$frame_value" == "${STREAM[$key]:-}" ]]; then
      pass "frame $key=$frame_value agrees with stream"
    else
      fail "frame $key=$frame_value disagrees with stream ${STREAM[$key]:-nothing}"
    fi
  done
}

sample_code() {
  local raw="$1" offset="$2" bytes="$3" value=0 index byte
  for ((index = bytes - 1; index >= 0; index--)); do
    byte="$(od -An -v -tu1 -j $((offset + index)) -N 1 "$raw" | tr -d ' ')"
    value=$((value * 256 + byte))
  done
  echo "$value"
}

compare_code() {
  local label="$1" expected="$2" actual="$3" difference
  difference=$((actual - expected))
  ((difference < 0)) && difference=$((-difference))
  if ((difference <= TOLERANCE)); then
    pass "$label code $actual (expected $expected)"
  else
    fail "$label code $actual (expected $expected, tolerance $TOLERANCE)"
  fi
}

check_sample() {
  local spec="$1" raw="$2" width="$3" height="$4" bytes="$5"
  local x y expected_y expected_cb expected_cr
  IFS=',:' read -r x y expected_y expected_cb expected_cr <<<"$spec"
  [[ "$x" =~ ^[0-9]+$ && "$y" =~ ^[0-9]+$ && "$expected_y" =~ ^[0-9]+$ &&
    "$expected_cb" =~ ^[0-9]+$ && "$expected_cr" =~ ^[0-9]+$ ]] || die "bad sample '$spec'"
  ((x < width && y < height)) || die "sample '$spec' lies outside ${width}x${height}"
  local chroma_width=$(((width + 1) / 2)) chroma_height=$(((height + 1) / 2))
  local chroma=$(((y / 2) * chroma_width + x / 2))
  local luma_offset=$(((y * width + x) * bytes))
  local cb_offset=$((width * height * bytes + chroma * bytes))
  local cr_offset=$((width * height * bytes + chroma_width * chroma_height * bytes + chroma * bytes))
  local chroma_label="chroma $((x / 2)),$((y / 2))"
  compare_code "Y at $x,$y" "$expected_y" "$(sample_code "$raw" "$luma_offset" "$bytes")"
  compare_code "Cb at $chroma_label" "$expected_cb" "$(sample_code "$raw" "$cb_offset" "$bytes")"
  compare_code "Cr at $chroma_label" "$expected_cr" "$(sample_code "$raw" "$cr_offset" "$bytes")"
}

check_samples() {
  ((${#SAMPLES[@]} > 0)) || return 0
  local pix_fmt="${STREAM[pix_fmt]:-}" width="${STREAM[width]:-0}" height="${STREAM[height]:-0}"
  local bytes raw spec
  bytes="$(bytes_per_sample "$pix_fmt")"
  raw="$WORK/frame.raw"
  ffmpeg -v error -ss "$TIME" -i "$FILE" -frames:v 1 -f rawvideo -pix_fmt "$pix_fmt" -y "$raw" ||
    die "ffmpeg could not decode the frame at ${TIME}s"
  local chroma_size=$((((width + 1) / 2) * ((height + 1) / 2) * bytes * 2))
  local expected_size=$((width * height * bytes + chroma_size))
  [[ "$(stat -c %s "$raw")" == "$expected_size" ]] || die "decoded frame is not ${width}x${height} $pix_fmt"
  for spec in "${SAMPLES[@]}"; do
    check_sample "$spec" "$raw" "$width" "$height" "$bytes"
  done
}

require_tools() {
  command -v ffmpeg >/dev/null 2>&1 || die "ffmpeg is not installed"
  command -v ffprobe >/dev/null 2>&1 || die "ffprobe is not installed"
}

json_string() {
  local text="$1"
  text="${text//\\/\\\\}"
  text="${text//\"/\\\"}"
  printf '"%s"' "$text"
}

expected_json() {
  local key first=1
  for key in color_primaries color_transfer color_space color_range pix_fmt; do
    [[ -n "${EXPECT[$key]:-}" ]] || continue
    ((first)) || printf ', '
    first=0
    printf '%s: %s' "$(json_string "$key")" "$(json_string "${EXPECT[$key]}")"
  done
}

checks_json() {
  local line first=1
  for line in "${RESULTS[@]+"${RESULTS[@]}"}"; do
    ((first)) || printf ', '
    first=0
    json_string "$line"
  done
}

write_manifest() {
  [[ -n "$MANIFEST" ]] || return 0
  local digest result="PASS"
  ((FAILURES == 0)) || result="FAIL"
  digest="$(sha256sum "$FILE" | cut -d' ' -f1)"
  mkdir -p "$(dirname "$MANIFEST")"
  {
    printf '{\n'
    printf '  "version": 1,\n'
    printf '  "fixture": {"name": %s, "sha256": "%s", "bytes": %s},\n' \
      "$(json_string "$(basename "$FILE")")" "$digest" "$(stat -c %s "$FILE")"
    printf '  "revision": %s,\n' "$(json_string "${GITHUB_SHA:-unavailable}")"
    printf '  "decoder": {"tool": %s, "codec": %s},\n' \
      "$(json_string "$TOOL")" "$(json_string "${STREAM[codec_name]:-unavailable}")"
    printf '  "backend": "host ffmpeg software decode",\n'
    printf '  "surfaceFormats": {"decoded": %s, "device": "unavailable"},\n' \
      "$(json_string "${STREAM[pix_fmt]:-unavailable}")"
    printf '  "transformOrder": "unavailable",\n'
    printf '  "target": {%s},\n' "$(expected_json)"
    printf '  "numericSummary": {"samples": %s, "tolerance": %s},\n' "${#SAMPLES[@]}" "$TOLERANCE"
    printf '  "measurement": "host decode of one frame; no display measurement",\n'
    printf '  "checks": [%s],\n' "$(checks_json)"
    printf '  "result": "%s"\n' "$result"
    printf '}\n'
  } >"$MANIFEST"
}

main() {
  (($# >= 1)) || usage
  FILE="$1"
  shift
  parse_args "$@"
  require_tools
  [[ -f "$FILE" ]] || die "no such file: $FILE"
  [[ "$TIME" =~ ^[0-9]+(\.[0-9]+)?$ ]] || die "--time must be a number of seconds"
  [[ "$TOLERANCE" =~ ^[0-9]+$ ]] || die "--tolerance must be a whole number of codes"
  WORK="$(mktemp -d)"
  trap 'rm -rf "$WORK"' EXIT
  TOOL="$(ffprobe -version 2>&1 | sed -n 1p)"
  echo "tool: $TOOL"
  local stream_text frame_text
  stream_text="$(ffprobe -v error -select_streams v:0 \
    -show_entries stream=codec_name,width,height,pix_fmt,color_primaries,color_transfer,color_space,color_range \
    -of default=noprint_wrappers=1 "$FILE")" || die "ffprobe could not read $FILE"
  frame_text="$(ffprobe -v error -select_streams v:0 -read_intervals "${TIME}%+#1" -show_frames \
    -show_entries frame=color_primaries,color_transfer,color_space,color_range \
    -of default=noprint_wrappers=1 "$FILE")" || die "ffprobe could not read the frame at ${TIME}s"
  parse_into STREAM "$stream_text"
  parse_into FRAME "$frame_text"
  check_expectations
  check_frame_agreement
  check_samples
  write_manifest
  if ((FAILURES > 0)); then
    echo "result: FAIL ($FAILURES checks)"
    exit 1
  fi
  echo "result: PASS"
}

main "$@"
