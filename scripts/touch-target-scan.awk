function trim(s) {
  sub(/^[ \t]+/, "", s)
  sub(/[ \t]+$/, "", s)
  return s
}

function is_gesture(s) {
  return s ~ /\.(clickable|combinedClickable|toggleable|selectable|draggable|anchoredDraggable)[ ({]/ || s ~ /(^|[^A-Za-z0-9_])pointerInput\(/
}

function dot_line(i, file) {
  return F[i] == file && trim(L[i]) ~ /^(\.|\}\.)/
}

function closes(i, file) {
  return F[i] == file && trim(L[i]) ~ /^\}\)?$/
}

function find_open(j,   depth, i, c, ch, t) {
  depth = 1
  for (i = j; i >= 1; i--) {
    t = L[i]
    for (c = length(t); c >= 1; c--) {
      ch = substr(t, c, 1)
      if (ch == "}") depth++
      else if (ch == "{" && --depth == 0) return i
    }
  }
  return 0
}

function prev_chain(i, file,   o) {
  if (dot_line(i - 1, file)) return i - 1
  if (closes(i - 1, file)) o = find_open(i - 2)
  else if (F[i] == file && trim(L[i]) ~ /^\}\./) o = find_open(i - 1)
  else return 0
  return o > 0 && dot_line(o, file) ? o : 0
}

function chain(k,   idx, m, i, p, file, text, j) {
  file = F[k]
  m = 1
  idx[m] = k
  i = k
  if (dot_line(k, file)) {
    while ((p = prev_chain(i, file)) > 0) {
      idx[++m] = p
      i = p
    }
    if (i > 1 && F[i - 1] == file) idx[++m] = i - 1
  }
  i = k
  while (dot_line(i + 1, file)) idx[++m] = ++i
  text = ""
  for (j = 1; j <= m; j++) text = text " " L[idx[j]]
  return text
}

function load_const(   file, text, m, name, val) {
  file = substr($0, 1, index($0, ":") - 1)
  text = substr($0, index($0, ":") + 1)
  sub(/^[0-9]+:/, "", text)
  if (!match(text, /val [A-Za-z_][A-Za-z0-9_]* *(: *Dp)? *= *[0-9.]+\.dp *$/)) return
  m = substr(text, RSTART, RLENGTH)
  name = m
  sub(/^val /, "", name)
  sub(/[^A-Za-z0-9_].*$/, "", name)
  val = m
  sub(/^.*= */, "", val)
  sub(/\.dp *$/, "", val)
  CV[file SUBSEP name] = val + 0
  if (!(name in GM) || val + 0 < GM[name]) GM[name] = val + 0
}

function dp_value(tok, file) {
  if (tok ~ /^[0-9]+(\.[0-9]+)?\.dp$/) return substr(tok, 1, length(tok) - 3) + 0
  if ((file SUBSEP tok) in CV) return CV[file SUBSEP tok]
  if (tok in GM) return GM[tok]
  return -1
}

function named(args, key,   m) {
  if (!match(args, key "[ ]*=[ ]*[A-Za-z0-9_.]+")) return ""
  m = substr(args, RSTART, RLENGTH)
  sub(/^[^=]*= */, "", m)
  return m
}

function value_of(args, key, file,   tok) {
  tok = key == "" ? trim(args) : named(args, key)
  if (tok == "") return -1
  return dp_value(tok, file)
}

function note_min(v) {
  if (v >= LIMIT) min_h = 1
}

function classify(name, args, file,   v) {
  if (name == "heightIn") return note_min(value_of(args, "min", file))
  if (name == "sizeIn" || name == "defaultMinSize") return note_min(value_of(args, "minHeight", file))
  v = value_of(args, "", file)
  if (v < 0) return
  if (name == "width" || name == "requiredWidth") {
    if (v < LIMIT) small = 1
    return
  }
  if (v >= LIMIT) min_h = 1
  else small = 1
}

function scan(text, file, name,   rest, p, before, args, cend) {
  rest = text
  while ((p = index(rest, name "(")) > 0) {
    before = p > 1 ? substr(rest, p - 1, 1) : ""
    rest = substr(rest, p + length(name) + 1)
    if (before ~ /[A-Za-z0-9_]/) continue
    cend = index(rest, ")")
    args = cend > 0 ? substr(rest, 1, cend - 1) : ""
    if (index(args, "(") > 0) args = ""
    classify(name, args, file)
  }
}

function verdict(text, file,   i) {
  small = 0
  min_h = 0
  for (i in NAMES) scan(text, file, NAMES[i])
  if (text ~ /fillMaxSize\(/) min_h = 1
  if (small && !min_h) return "size under " LIMIT " dp"
  if (min_h) return ""
  return "no " LIMIT " dp touch size declared"
}

function load_exemption(   parts) {
  split($0, parts, "\t")
  ne++
  EP[ne] = parts[1]
  ET[ne] = trim(parts[2])
}

function exempt(k,   i, p, text) {
  text = trim(L[k])
  for (i = 1; i <= ne; i++) {
    p = "/" EP[i]
    if (ET[i] == text && substr(F[k], length(F[k]) - length(p) + 1) == p) {
      used[i] = 1
      return 1
    }
  }
  return 0
}

BEGIN {
  LIMIT = limit + 0
  split("height requiredHeight width requiredWidth size requiredSize heightIn sizeIn defaultMinSize", NAMES, " ")
}

FILENAME == ARGV[1] { load_const(); next }
FILENAME == ARGV[2] { load_exemption(); next }

{
  n++
  F[n] = FILENAME
  L[n] = $0
  LN[n] = FNR
}

END {
  for (k = 1; k <= n; k++) {
    if (!is_gesture(L[k])) continue
    sites++
    reason = verdict(chain(k), F[k])
    if (reason == "") {
      declared++
    } else if (exempt(k)) {
      exempted++
      printf "exempt: %s:%d: %s\n", F[k], LN[k], trim(L[k])
    } else {
      undeclared++
      printf "%s:%d: %s: %s\n", F[k], LN[k], reason, trim(L[k])
    }
  }
  for (i = 1; i <= ne; i++) {
    if (used[i]) continue
    stale++
    printf "stale exemption, no matching region: %s: %s\n", EP[i], ET[i]
  }
  printf "touch-target check: %d custom gesture regions: %d declared, %d exempt, %d undeclared\n", sites, declared, exempted, undeclared
  if (sites == 0 || undeclared > 0 || stale > 0) exit 1
}
