#!/usr/bin/env bats

setup() {
  load test_helper
}

script_scope_files() {
  cd "${RS_SRC}" || return 1
  find script -type f | sort | while IFS= read -r f; do
    test -L "${f}" || printf '%s\n' "${f}"
  done
}

script_comment_lines() {
  local files
  files="$(script_scope_files)" || return 1
  [ -n "${files}" ] || return 1
  cd "${RS_SRC}" || return 1
  printf '%s\n' "${files}" | xargs awk '
    FNR == 1 && /^#!/ { next }
    /^[[:space:]]*# shellcheck [a-z]+=[^[:space:]]+[[:space:]]*$/ { next }
    /^[[:space:]]*# (SPDX-License-Identifier:|hadolint |syntax=)/ { next }
    /^[[:space:]]*#/ || /[[:space:]]#([[:space:]]|$)/ { print FILENAME ":" FNR ": " $0 }
  '
}

@test "script scope excludes symlinks into .base" {
  run script_scope_files
  [ "${status}" -eq 0 ]
  [ -n "${output}" ]
  while IFS= read -r f; do
    [ ! -L "${RS_SRC}/${f}" ]
  done <<<"${output}"
  [[ "${output}" != *"script/justfile"* ]]
  [[ "${output}" == *"script/entrypoint.sh"* ]]
}

@test "script files outside .base symlinks carry no explanatory comments" {
  run script_comment_lines
  echo "${output}" | head -40
  echo "comment lines: $(printf '%s' "${output}" | grep -c .)"
  [ "${status}" -eq 0 ]
  [ -z "${output}" ]
}
