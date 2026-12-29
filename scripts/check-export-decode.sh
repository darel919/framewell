#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

declare -A EXPECT=()
declare -A STREAM=()
declare -A FRAME=()
SAMPLES=()
SAMPLE_RESULTS=()
FILE=""
TIME=0
FRAME_PTS=""
FRAME_PTS_TIME=""
FRAME_TIME_BASE=""
FRAME_MATCH_COUNT=0
TOLERANCE=0
FAILURES=0
WORK=""
MANIFEST=""
DEVICE_EXPORT=0
DEVICE_MODEL=""
ANDROID_BUILD=""
APP_BUILD=""
APP_REVISION=""
ROUTE=""
BACKEND=""
SURFACE_FORMAT=""
FFMPEG_VERSION=""
FFPROBE_VERSION=""
RESULTS=()

usage() {
  cat >&2 <<'USAGE'
usage: check-export-decode.sh FILE [options]
  --manifest FILE           write a JSON evidence manifest for this run
  --device-export           require device, build, route, target and patch inputs
  --device-model NAME       device model reported for this export
  --android-build NAME      Android build reported for this export
  --app-build NAME          Framewell build/version reported for this export
  --app-revision REVISION   Framewell source revision reported for this export
  --route NAME              actual export route reported by Framewell
  --backend NAME            actual rendering backend, if separately known
  --surface-format NAME     encoder input surface format, if known
  --time SECONDS            first decoded frame at or after this time (default 0)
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
      --device-export) DEVICE_EXPORT=1; shift ;;
      --device-model) DEVICE_MODEL="${2:?missing value for --device-model}"; shift 2 ;;
      --android-build) ANDROID_BUILD="${2:?missing value for --android-build}"; shift 2 ;;
      --app-build) APP_BUILD="${2:?missing value for --app-build}"; shift 2 ;;
      --app-revision) APP_REVISION="${2:?missing value for --app-revision}"; shift 2 ;;
      --route) ROUTE="${2:?missing value for --route}"; shift 2 ;;
      --backend) BACKEND="${2:?missing value for --backend}"; shift 2 ;;
      --surface-format) SURFACE_FORMAT="${2:?missing value for --surface-format}"; shift 2 ;;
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

validate_device_export_inputs() {
  ((DEVICE_EXPORT)) || return 0
  [[ -n "$MANIFEST" ]] || die "--device-export requires --manifest"
  [[ -n "$DEVICE_MODEL" ]] || die "--device-export requires --device-model"
  [[ -n "$ANDROID_BUILD" ]] || die "--device-export requires --android-build"
  [[ -n "$APP_BUILD" ]] || die "--device-export requires --app-build"
  [[ -n "$APP_REVISION" ]] || die "--device-export requires --app-revision"
  [[ -n "$ROUTE" ]] || die "--device-export requires --route"
  local key option
  for key in color_primaries color_transfer color_space color_range pix_fmt; do
    case "$key" in
      color_primaries) option="--expect-primaries" ;;
      color_transfer) option="--expect-transfer" ;;
      color_space) option="--expect-matrix" ;;
      color_range) option="--expect-range" ;;
      pix_fmt) option="--expect-pix-fmt" ;;
    esac
    [[ -n "${EXPECT[$key]:-}" ]] || die "--device-export requires $option"
  done
  ((${#SAMPLES[@]} > 0)) || die "--device-export requires at least one --sample"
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
    *) return 1 ;;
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
      note "UNAVAILABLE frame $key at PTS $FRAME_PTS (${FRAME_PTS_TIME}s)"
    elif [[ "$frame_value" == "${STREAM[$key]:-}" ]]; then
      pass "frame $key=$frame_value at PTS $FRAME_PTS agrees with stream"
    else
      fail "frame $key=$frame_value at PTS $FRAME_PTS disagrees with stream ${STREAM[$key]:-nothing}"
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
  local x y expected_y expected_cb expected_cr actual_y actual_cb actual_cr result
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
  actual_y="$(sample_code "$raw" "$luma_offset" "$bytes")"
  actual_cb="$(sample_code "$raw" "$cb_offset" "$bytes")"
  actual_cr="$(sample_code "$raw" "$cr_offset" "$bytes")"
  local failures_before="$FAILURES"
  compare_code "Y at $x,$y" "$expected_y" "$actual_y"
  compare_code "Cb at $chroma_label" "$expected_cb" "$actual_cb"
  compare_code "Cr at $chroma_label" "$expected_cr" "$actual_cr"
  result="PASS"
  ((FAILURES == failures_before)) || result="FAIL"
  SAMPLE_RESULTS+=("{\"x\": $x, \"y\": $y, \"expected\": {\"Y\": $expected_y, \"Cb\": $expected_cb, \"Cr\": $expected_cr}, \"observed\": {\"Y\": $actual_y, \"Cb\": $actual_cb, \"Cr\": $actual_cr}, \"tolerance\": $TOLERANCE, \"result\": \"$result\"}")
}

check_samples() {
  ((${#SAMPLES[@]} > 0)) || return 0
  local pix_fmt="${STREAM[pix_fmt]:-}" width="${STREAM[width]:-0}" height="${STREAM[height]:-0}"
  local bytes raw spec
  if ! bytes="$(bytes_per_sample "$pix_fmt")"; then
    fail "unsupported pixel format '$pix_fmt' (yuv420p and yuv420p10le are supported)"
    return 0
  fi
  raw="$WORK/frame.raw"
  local chroma_size=$((((width + 1) / 2) * ((height + 1) / 2) * bytes * 2))
  local expected_size=$((width * height * bytes + chroma_size))
  if [[ "$(stat -c %s "$raw")" != "$expected_size" ]]; then
    fail "decoded frame at PTS $FRAME_PTS is not ${width}x${height} $pix_fmt"
    return 0
  fi
  for spec in "${SAMPLES[@]}"; do
    check_sample "$spec" "$raw" "$width" "$height" "$bytes"
  done
}

parse_frame_at_pts() {
  local text="$1" target_pts="$2" line key value in_frame=0
  local -A candidate=()
  FRAME=()
  FRAME_MATCH_COUNT=0
  while IFS= read -r line; do
    if [[ "$line" == "[FRAME]" ]]; then
      in_frame=1
      candidate=()
    elif [[ "$line" == "[/FRAME]" ]]; then
      if ((in_frame)) && [[ "${candidate[pts]:-}" == "$target_pts" ]]; then
        FRAME_MATCH_COUNT=$((FRAME_MATCH_COUNT + 1))
        if ((FRAME_MATCH_COUNT == 1)); then
          for key in pts pts_time color_primaries color_transfer color_space color_range; do
            FRAME[$key]="${candidate[$key]:-}"
          done
        fi
      fi
      in_frame=0
    elif ((in_frame)) && [[ "$line" == *=* ]]; then
      key="${line%%=*}"
      value="${line#*=}"
      case "$value" in
        N/A | unknown) value="" ;;
      esac
      candidate[$key]="$value"
    fi
  done <<<"$text"
  ((FRAME_MATCH_COUNT == 1))
}

decode_requested_frame() {
  local pix_fmt="${STREAM[pix_fmt]:-}" raw_output=0
  local -a command=(ffmpeg -hide_banner -loglevel info -copyts -ss "$TIME" -i "$FILE" \
    -map 0:v:0 -vf trim=end_frame=1,showinfo -frames:v 1 -fps_mode passthrough)
  if ((${#SAMPLES[@]} > 0)) && bytes_per_sample "$pix_fmt" >/dev/null 2>&1; then
    raw_output=1
  fi
  if ((raw_output)); then
    command+=(-pix_fmt "$pix_fmt" -f rawvideo -y "$WORK/frame.raw")
  else
    command+=(-f null -)
  fi
  if ! "${command[@]}" >/dev/null 2>"$WORK/ffmpeg.log"; then
    fail "ffmpeg could not decode a frame at or after ${TIME}s"
    return 1
  fi
  return 0
}

read_frame_timing() {
  local -a timing=()
  mapfile -t timing < <(sed -n \
    's/.*showinfo.* n: *[0-9][0-9]* pts: *\(-\{0,1\}[0-9][0-9]*\) pts_time: *\(-\{0,1\}[0-9][0-9.]*\).*/\1 \2/p' \
    "$WORK/ffmpeg.log")
  if ((${#timing[@]} != 1)); then
    fail "ffmpeg did not report exactly one selected frame PTS at or after ${TIME}s"
    return 1
  fi
  read -r FRAME_PTS FRAME_PTS_TIME <<<"${timing[0]}"
  FRAME_TIME_BASE="$(sed -n \
    's/.*showinfo.*config in time_base: \([0-9][0-9]*\/[0-9][0-9]*\).*/\1/p' \
    "$WORK/ffmpeg.log" | sed -n '1p')"
  if [[ -z "$FRAME_TIME_BASE" ]]; then
    fail "ffmpeg did not report the selected frame time base"
    return 1
  fi
  return 0
}

validate_frame_timing() {
  if [[ -z "${STREAM[time_base]:-}" ]]; then
    fail "ffprobe did not report the video stream time base"
    return 1
  fi
  if [[ "$FRAME_TIME_BASE" != "${STREAM[time_base]}" ]]; then
    fail "ffmpeg frame time base $FRAME_TIME_BASE disagrees with ffprobe stream time base ${STREAM[time_base]}"
    return 1
  fi
  if awk -v requested="$TIME" -v selected="$FRAME_PTS_TIME" 'BEGIN { exit !(selected < requested) }'; then
    fail "ffmpeg selected frame PTS $FRAME_PTS at ${FRAME_PTS_TIME}s before requested ${TIME}s"
    return 1
  fi
  return 0
}

select_frame() {
  decode_requested_frame || return 1
  read_frame_timing || return 1
  validate_frame_timing || return 1
  pass "selected frame for requested ${TIME}s: PTS $FRAME_PTS at ${FRAME_PTS_TIME}s (time base $FRAME_TIME_BASE)"
  return 0
}

probe_selected_frame() {
  local end_time frame_text match=0
  end_time="$(awk -v selected="$FRAME_PTS_TIME" 'BEGIN { printf "%.9f", selected + 1.0 }')"
  frame_text="$(ffprobe -v error -select_streams v:0 \
    -read_intervals "${FRAME_PTS_TIME}%${end_time}" -show_frames \
    -show_entries frame=pts,pts_time,color_primaries,color_transfer,color_space,color_range \
    -of default=noprint_wrappers=0 "$FILE")" || die "ffprobe could not read the selected frame at PTS $FRAME_PTS"
  if ! parse_frame_at_pts "$frame_text" "$FRAME_PTS"; then
    match=1
  fi
  FRAME[requested_time_seconds]="$TIME"
  FRAME[pts]="$FRAME_PTS"
  FRAME[pts_time]="${FRAME[pts_time]:-$FRAME_PTS_TIME}"
  FRAME[time_base]="$FRAME_TIME_BASE"
  if ((match)); then
    if ((FRAME_MATCH_COUNT == 0)); then
      fail "ffprobe did not report the FFmpeg-selected frame PTS $FRAME_PTS at ${FRAME_PTS_TIME}s"
    else
      fail "ffprobe reported $FRAME_MATCH_COUNT frames with the FFmpeg-selected PTS $FRAME_PTS; frame identity is ambiguous"
    fi
    return 1
  fi
  pass "ffprobe metadata PTS ${FRAME[pts]} matches the FFmpeg-decoded frame PTS $FRAME_PTS"
  return 0
}

require_tools() {
  command -v ffmpeg >/dev/null 2>&1 || die "ffmpeg is not installed"
  command -v ffprobe >/dev/null 2>&1 || die "ffprobe is not installed"
}

collect_tool_versions() {
  FFMPEG_VERSION="$(ffmpeg -version 2>&1 | sed -n 1p)"
  FFPROBE_VERSION="$(ffprobe -version 2>&1 | sed -n 1p)"
}

json_string() {
  local text="$1"
  text="${text//\\/\\\\}"
  text="${text//\"/\\\"}"
  text="${text//$'\n'/\\n}"
  text="${text//$'\r'/\\r}"
  text="${text//$'\t'/\\t}"
  text="${text//$'\b'/\\b}"
  text="${text//$'\f'/\\f}"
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

json_value() {
  if [[ -n "$1" ]]; then
    json_string "$1"
  else
    printf 'null'
  fi
}

observed_fields_json() {
  local values_name="$1"
  shift
  local -n values="$values_name"
  local first=1 key
  for key in "$@"; do
    ((first)) || printf ', '
    first=0
    printf '%s: %s' "$(json_string "$key")" "$(json_value "${values[$key]:-}")"
  done
}

samples_json() {
  local first=1 sample
  for sample in "${SAMPLE_RESULTS[@]+"${SAMPLE_RESULTS[@]}"}"; do
    ((first)) || printf ', '
    first=0
    printf '%s' "$sample"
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
  local digest result="PASS" evidence_kind="file-check"
  ((DEVICE_EXPORT)) && evidence_kind="device-export"
  ((FAILURES == 0)) || result="FAIL"
  digest="$(sha256sum "$FILE" | cut -d' ' -f1)"
  mkdir -p "$(dirname "$MANIFEST")"
  {
    printf '{\n'
    printf '  "version": 2,\n'
    printf '  "input": {"kind": %s, "name": %s, "sha256": "%s", "bytes": %s},\n' \
      "$(json_string "$evidence_kind")" "$(json_string "$(basename "$FILE")")" "$digest" "$(stat -c %s "$FILE")"
    printf '  "device": {"model": %s, "androidBuild": %s},\n' \
      "$(json_value "$DEVICE_MODEL")" "$(json_value "$ANDROID_BUILD")"
    printf '  "build": {"app": %s, "appRevision": %s, "evidenceToolRevision": %s},\n' \
      "$(json_value "$APP_BUILD")" "$(json_value "$APP_REVISION")" "$(json_value "${GITHUB_SHA:-}")"
    printf '  "route": {"name": %s, "backend": %s, "surfaceFormat": %s},\n' \
      "$(json_value "$ROUTE")" "$(json_value "$BACKEND")" "$(json_value "$SURFACE_FORMAT")"
    printf '  "independentDecoder": {"name": "FFmpeg", "version": %s, "probe": {"name": "ffprobe", "version": %s}, "codec": %s},\n' \
      "$(json_string "$FFMPEG_VERSION")" "$(json_string "$FFPROBE_VERSION")" "$(json_value "${STREAM[codec_name]:-}")"
    printf '  "target": {%s},\n' "$(expected_json)"
    printf '  "observed": {"stream": {%s}, "frame": {%s}},\n' \
      "$(observed_fields_json STREAM codec_name width height pix_fmt time_base color_primaries color_transfer color_space color_range)" \
      "$(observed_fields_json FRAME requested_time_seconds pts pts_time time_base color_primaries color_transfer color_space color_range)"
    printf '  "patches": [%s],\n' "$(samples_json)"
    printf '  "numericSummary": {"samples": %s, "tolerance": %s},\n' "${#SAMPLES[@]}" "$TOLERANCE"
    printf '  "measurement": "independent FFmpeg decode of one frame to coded YCbCr samples; no display measurement",\n'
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
  validate_device_export_inputs
  [[ "$TIME" =~ ^[0-9]+(\.[0-9]+)?$ ]] || die "--time must be a number of seconds"
  [[ "$TOLERANCE" =~ ^[0-9]+$ ]] || die "--tolerance must be a whole number of codes"
  WORK="$(mktemp -d)"
  trap 'rm -rf "$WORK"' EXIT
  collect_tool_versions
  echo "independent decoder: $FFMPEG_VERSION"
  echo "metadata probe: $FFPROBE_VERSION"
  local stream_text
  stream_text="$(ffprobe -v error -select_streams v:0 \
    -show_entries stream=codec_name,width,height,pix_fmt,time_base,color_primaries,color_transfer,color_space,color_range \
    -of default=noprint_wrappers=1 "$FILE")" || die "ffprobe could not read $FILE"
  parse_into STREAM "$stream_text"
  FRAME[requested_time_seconds]="$TIME"
  check_expectations
  if select_frame; then
    if probe_selected_frame; then
      check_frame_agreement
      check_samples
    fi
  fi
  write_manifest
  if ((FAILURES > 0)); then
    echo "result: FAIL ($FAILURES checks)"
    exit 1
  fi
  echo "result: PASS"
}

main "$@"
