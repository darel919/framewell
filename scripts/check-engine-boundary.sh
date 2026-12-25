#!/usr/bin/env bash
# Engine language boundary (PRD Appendix A, 3.4). Engine code is Rust in core/.
# Kotlin under app/src/main/java/app/framewell is frontend, or glue listed in
# app/glue-allowlist.txt, or legacy engine code listed in app/engine-legacy.txt.
# Usage: scripts/check-engine-boundary.sh [base-ref]
#   base-ref (optional): git ref of the target branch. Rule 4 compares the legacy list with it.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
src="$root/app/src/main/java/app/framewell"
glue="$root/app/glue-allowlist.txt"
legacy="$root/app/engine-legacy.txt"
base_ref="${1:-}"
failures=0

fail() { echo "FAIL: $1" >&2; failures=$((failures + 1)); }

list_entries() { grep -v -E '^\s*(#|$)' "$1" | sed 's/[[:space:]]*$//'; }

forbidden='^import (androidx\.media3\.|android\.media\.MediaCodec|android\.media\.MediaExtractor|android\.media\.MediaMuxer|android\.media\.AudioTrack|android\.media\.AudioRecord|android\.media\.ImageReader|android\.media\.audiofx\.|android\.opengl\.|javax\.microedition\.khronos\.|android\.hardware\.HardwareBuffer)'

# Rule 3: every listed file must exist.
for list in "$glue" "$legacy"; do
  while IFS= read -r entry; do
    [ -f "$src/$entry" ] || fail "$(basename "$list") lists a missing file: $entry"
  done < <(list_entries "$list")
done

# Rules 1 and 2: walk every Kotlin file.
legacy_count=0
while IFS= read -r file; do
  rel="${file#"$src/"}"
  if list_entries "$legacy" | grep -x -F "$rel" >/dev/null; then
    legacy_count=$((legacy_count + 1))
    continue
  fi
  if [[ "$rel" != ui/* ]] && ! list_entries "$glue" | grep -x -F "$rel" >/dev/null; then
    fail "$rel is engine code outside ui/ and not in glue-allowlist.txt"
  fi
  if grep -E -q "$forbidden" "$file"; then
    fail "$rel imports a forbidden engine package (Section 3.4)"
  fi
done < <(find "$src" -name '*.kt' -type f | sort)

# Rule 4: the legacy list may only shrink.
if [ -n "$base_ref" ] && git -C "$root" cat-file -e "$base_ref:app/engine-legacy.txt" 2>/dev/null; then
  added=$(comm -13 \
    <(git -C "$root" show "$base_ref:app/engine-legacy.txt" | list_entries /dev/stdin | sort -u) \
    <(list_entries "$legacy" | sort -u) || true)
  [ -z "$added" ] || fail "engine-legacy.txt gained entries: $(echo "$added" | tr '\n' ' ')"
elif [ -n "$base_ref" ]; then
  echo "note: $base_ref has no engine-legacy.txt, so rule 4 is not compared"
fi

# Rule 5: report the count.
echo "legacy engine files still in Kotlin: $legacy_count (zero at CT-R.15)"
if [ "$failures" -gt 0 ]; then
  echo "engine boundary check failed with $failures problem(s)" >&2
  exit 1
fi
echo "engine boundary check passed"
