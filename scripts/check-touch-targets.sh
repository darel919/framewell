#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

SOURCE_DIR=app/src/main/java
LIMIT_DP=48
CONST_PATTERN='(val|const val) [A-Za-z_]+ *(: *Dp)? *= *[0-9.]+\.dp *$'
GESTURE_PATTERN='\.(clickable|combinedClickable|toggleable|selectable|draggable|anchoredDraggable)[ ({]|(^|[^A-Za-z0-9_])pointerInput\('
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(dirname "$SCRIPT_DIR")"

scan_tree() {
  local tree="$1" exemptions="$2" consts status=0
  local -a sources=()
  if [[ ! -d "$tree/$SOURCE_DIR" ]]; then
    echo "touch-target check: $SOURCE_DIR not found under $tree" >&2
    return 1
  fi
  consts="$(mktemp)"
  grep -rHE --include='*.kt' "$CONST_PATTERN" "$tree/$SOURCE_DIR" > "$consts" || true
  mapfile -t sources < <(grep -rlE --include='*.kt' "$GESTURE_PATTERN" "$tree/$SOURCE_DIR" | sort)
  awk -v limit="$LIMIT_DP" -f "$SCRIPT_DIR/touch-target-scan.awk" "$consts" "$exemptions" "${sources[@]}" || status=$?
  rm -f "$consts"
  return "$status"
}

write_fixture() {
  local ui_dir="$1/$SOURCE_DIR/app/framewell/ui"
  mkdir -p "$ui_dir"
  cat > "$ui_dir/Fixture.kt" <<'KOTLIN'
private val TOUCH = 48.dp

fun passingRow(modifier: Modifier) = modifier
    .heightIn(min = TOUCH)
    .selectable(selected = true, onClick = {})

fun shortRow(modifier: Modifier) = modifier
    .height(20.dp)
    .clickable { }

fun unsizedRow(modifier: Modifier) = modifier
    .fillMaxWidth()
    .pointerInput(Unit) { }

fun declaredRegion(modifier: Modifier) = modifier.sizeIn(minWidth = TOUCH, minHeight = TOUCH).pointerInput(Unit) { }
KOTLIN
}

expect_fixture() {
  local tree="$1" exemptions="$2" want_status="$3" want_summary="$4" output status=0
  output="$(scan_tree "$tree" "$exemptions" 2>&1)" || status=$?
  if [[ "$status" -ne "$want_status" ]] || ! grep -q "$want_summary" <<< "$output"; then
    echo "self-test FAILED: want status $want_status and '$want_summary'" >&2
    sed 's/^/    /' <<< "$output" >&2
    return 1
  fi
  echo "self-test ok: $want_summary"
}

self_test() {
  local fixture ui_file failed=0
  fixture="$(mktemp -d)"
  ui_file=app/src/main/java/app/framewell/ui/Fixture.kt
  write_fixture "$fixture"
  : > "$fixture/none.tsv"
  printf '%s\t%s\t%s\n' "$ui_file" '.pointerInput(Unit) { }' 'fixture' > "$fixture/unsized.tsv"
  printf '%s\t%s\t%s\n' "$ui_file" '.pointerInput(Unit) { }' 'fixture' > "$fixture/both.tsv"
  printf '%s\t%s\t%s\n' "$ui_file" '.clickable { }' 'fixture' >> "$fixture/both.tsv"
  expect_fixture "$fixture" "$fixture/none.tsv" 1 "2 declared, 0 exempt, 2 undeclared" || failed=1
  expect_fixture "$fixture" "$fixture/unsized.tsv" 1 "2 declared, 1 exempt, 1 undeclared" || failed=1
  expect_fixture "$fixture" "$fixture/both.tsv" 0 "2 declared, 2 exempt, 0 undeclared" || failed=1
  rm -rf "$fixture"
  return "$failed"
}

main() {
  case "${1:-}" in
    '') scan_tree "$ROOT" "$SCRIPT_DIR/touch-target-exemptions.tsv" ;;
    --self-test) self_test ;;
    *) echo "usage: scripts/check-touch-targets.sh [--self-test]" >&2; exit 2 ;;
  esac
}

main "$@"
