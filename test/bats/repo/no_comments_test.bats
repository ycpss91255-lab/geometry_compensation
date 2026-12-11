#!/usr/bin/env bats

setup() {
  load test_helper
}

test_hash_files() {
  local f
  while IFS= read -r f; do
    [ -L "${f}" ] && continue
    echo "${f}"
  done < <(find "${RS_SRC}/test" \( -type f -o -type l \) \
    \( -name '*.bats' -o -name '*.bash' -o -name '*.sh' \
    -o -name '*.toml' -o -name '*.yaml' -o -name '*.yml' \) | sort)
}

test_rust_files() {
  local f
  while IFS= read -r f; do
    [ -L "${f}" ] && continue
    echo "${f}"
  done < <(find "${RS_SRC}/test" \( -type f -o -type l \) -name '*.rs' \
    -not -path '*/test/fixtures/param_lint/*' -not -path '*/target/*' | sort)
}

hash_comment_lines() {
  local files=("$@")
  [ "${#files[@]}" -gt 0 ] || mapfile -t files < <(test_hash_files)
  awk '
    function heredoc_delim(line,    i, n, c, q, rest, d) {
      n = length(line)
      q = ""
      for (i = 1; i <= n; i++) {
        c = substr(line, i, 1)
        if (q == "'\''") {
          if (c == "'\''") q = ""
        } else if (q == "\"") {
          if (c == "\\") i++
          else if (c == "\"") q = ""
        } else if (c == "\\") {
          i++
        } else if (c == "'\''" || c == "\"") {
          q = c
        } else if (c == "#" && (i == 1 || substr(line, i - 1, 1) ~ /[[:space:]]/)) {
          return ""
        } else if (substr(line, i, 2) == "<<" && substr(line, i + 2, 1) != "<" &&
                   (i == 1 || substr(line, i - 1, 1) != "<")) {
          rest = substr(line, i + 2)
          strip = (substr(rest, 1, 1) == "-")
          if (strip) rest = substr(rest, 2)
          sub(/^[[:space:]]+/, "", rest)
          c = substr(rest, 1, 1)
          if (c == "'\''" || c == "\"") {
            d = substr(rest, 2)
            if (index(d, c) == 0) return ""
            return substr(d, 1, index(d, c) - 1)
          }
          if (match(rest, /^[A-Za-z_][A-Za-z0-9_]*/)) return substr(rest, 1, RLENGTH)
          return ""
        }
      }
      return ""
    }
    FNR == 1 { delim = "" }
    delim != "" {
      body = $0
      if (strip) sub(/^\t+/, "", body)
      if (body == delim) delim = ""
      next
    }
    {
      if ($0 ~ /^[[:space:]]*#|[[:space:]]#([[:space:]]|$)/) print FILENAME ":" FNR ":" $0
      delim = heredoc_delim($0)
    }
  ' "${files[@]}" |
    grep -vE ':1:#!' |
    grep -vE '#[[:space:]]*(SPDX-|shellcheck[[:space:]]|hadolint[[:space:]])' |
    sed "s|^${RS_SRC}/||" ||
    true
}

rust_comment_lines() {
  local f
  while IFS= read -r f; do
    sed -E 's/"([^"\\]|\\.)*"/""/g' "${f}" |
      grep -nE '//' |
      sed "s|^|${f#"${RS_SRC}"/}:|"
  done < <(test_rust_files)
}

@test "test scope lists the non-symlink files of issue #15" {
  run test_hash_files
  echo "${output}"
  [ "${status}" -eq 0 ]
  [[ "${output}" == *"/test/bats/repo/test_helper.bash"* ]]
  [[ "${output}" == *"/test/sh/readme_test.sh"* ]]
  [[ "${output}" == *"/test/fixtures/topic_probe/Cargo.toml"* ]]
  [[ "${output}" == *"/test/package_names.sh"* ]]
  run test_rust_files
  echo "${output}"
  [[ "${output}" == *"/test/fixtures/topic_probe/src/main.rs"* ]]
  [[ "${output}" != *"/param_lint/"* ]]
}

@test "test bats, shell, toml and yaml files carry no explanatory comments" {
  run hash_comment_lines
  echo "${output}"
  [ "${status}" -eq 0 ]
  [ -z "${output}" ]
}

write_heredoc_fixture() {
  printf '%s\n' \
    'write_stub() {' \
    "  cat >\"\$1\" <<'EOF'" \
    '#!/usr/bin/env bash' \
    '# stub data' \
    'echo hi' \
    'EOF' \
    '}' \
    '# explanatory comment' \
    'write_xml() {' \
    '  cat >"$1" <<XML' \
    '# xml data' \
    '<a/>' \
    'XML' \
    '}' >"$1"
}

@test "hash comment check skips heredoc bodies but still flags comments outside them" {
  local fx="${BATS_TEST_TMPDIR}/heredoc.bash"
  write_heredoc_fixture "${fx}"
  run hash_comment_lines "${fx}"
  echo "${output}"
  [ "${status}" -eq 0 ]
  [ "${output}" = "${fx}:8:# explanatory comment" ]
}

@test "test Rust helpers carry no // comments" {
  run rust_comment_lines
  echo "${output}"
  [ -z "${output}" ]
}
