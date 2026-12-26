#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

ALLOWLIST=app/glue-allowlist.txt
PENDING=app/glue-pending.txt
MEDIA3='androidx\.media3'

kotlin_files() {
  find . \( -name .git -o -name .gradle -o -name .kotlin -o -name build -o -name target -o -name node_modules \) -prune \
    -o -type f -name '*.kt' -print | sed 's|^\./||' | grep -vE '/src/(test|androidTest)/' | sort -u
}

is_ui() {
  [[ "$1" == ui/* || "$1" == */ui/* ]]
}

is_violation() {
  if is_ui "$1"; then
    grep -qE "$MEDIA3" "$1"
  else
    return 0
  fi
}

list_entries() {
  sed '/^$/d' "$1" | sort -u
}

current_violations() {
  local file
  while IFS= read -r file; do
    if grep -qxF -- "$file" "$ALLOWLIST" && ! grep -qE "$MEDIA3" "$file"; then
      continue
    fi
    if is_violation "$file"; then
      printf '%s\n' "$file"
    fi
  done < <(kotlin_files)
}

missing_glue_entries() {
  local entry
  while IFS= read -r entry; do
    if [[ ! -f "$entry" ]]; then
      printf '%s\n' "$entry"
    fi
  done < <(list_entries "$ALLOWLIST")
}

report() {
  printf '%s\n' "$1" >&2
  sed 's/^/  /' <<< "$2" >&2
}

verify() {
  local new stale missing failed=0
  new="$(comm -23 <(current_violations | sort -u) <(list_entries "$PENDING"))"
  stale="$(comm -13 <(current_violations | sort -u) <(list_entries "$PENDING"))"
  missing="$(missing_glue_entries)"
  if [[ -n "$new" ]]; then
    report "New Kotlin violation. Move the logic to Rust, or list the file in $ALLOWLIST only if it calls an ENG-3 Java-only API and imports no androidx.media3:" "$new"
    failed=1
  fi
  if [[ -n "$stale" ]]; then
    report "Pending entry no longer violates. Remove it from $PENDING:" "$stale"
    failed=1
  fi
  if [[ -n "$missing" ]]; then
    report "Glue entry does not exist. Remove it from $ALLOWLIST:" "$missing"
    failed=1
  fi
  if [[ $failed -eq 0 ]]; then
    printf 'boundary check passed: %s glue files, %s pending files\n' \
      "$(list_entries "$ALLOWLIST" | wc -l)" "$(list_entries "$PENDING" | wc -l)"
  fi
  return "$failed"
}

check_tree() {
  (
    cd "$1"
    if [[ ! -f "$ALLOWLIST" || ! -f "$PENDING" ]]; then
      echo "boundary check: $ALLOWLIST and $PENDING are both required" >&2
      exit 1
    fi
    verify
  )
}

expect_result() {
  local want="$1" label="$2" root="$3" output got=pass
  output="$(check_tree "$root" 2>&1)" || got=fail
  if [[ -n "$output" ]]; then
    sed 's/^/    /' <<< "$output"
  fi
  if [[ "$got" != "$want" ]]; then
    echo "self-test FAILED: $label: expected $want, got $got" >&2
    return 1
  fi
  echo "self-test ok: $label -> $want"
}

self_test() {
  local root="$1" fixture ui_dir render_dir
  fixture="$(mktemp -d)"
  trap "rm -rf '$fixture'" EXIT
  render_dir=app/src/main/java/app/framewell/render
  ui_dir=app/src/main/java/app/framewell/ui
  mkdir -p "$fixture/app" "$fixture/$render_dir" "$fixture/$ui_dir"
  printf '%s\n' 'package app.framewell.render' '' 'import androidx.media3.common.Player' '' \
    'class TempMedia3Import(val player: Player)' > "$fixture/$render_dir/TempMedia3Import.kt"
  printf '%s\n' 'package app.framewell.ui' '' 'class Clean' > "$fixture/$ui_dir/Clean.kt"
  : > "$fixture/$ALLOWLIST"
  : > "$fixture/$PENDING"
  expect_result fail "Media3 import under render/ with no list entry" "$fixture"
  printf '%s\n' "$render_dir/TempMedia3Import.kt" > "$fixture/$PENDING"
  expect_result pass "Media3 import under render/ listed as pending" "$fixture"
  printf '%s\n' "$render_dir/TempMedia3Import.kt" "$ui_dir/Clean.kt" > "$fixture/$PENDING"
  expect_result fail "pending entry that no longer violates" "$fixture"
  : > "$fixture/$PENDING"
  printf '%s\n' "$render_dir/TempMedia3Import.kt" > "$fixture/$ALLOWLIST"
  expect_result fail "Media3 import in an allowlisted file" "$fixture"
  expect_result pass "repository tree" "$root"
}

main() {
  local root
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
  case "${1:-}" in
    '') check_tree "$root" ;;
    --self-test) self_test "$root" ;;
    *) echo "usage: scripts/check-boundary.sh [--self-test]" >&2; exit 2 ;;
  esac
}

main "$@"
