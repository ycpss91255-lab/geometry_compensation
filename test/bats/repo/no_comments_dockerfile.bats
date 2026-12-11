#!/usr/bin/env bats

setup() {
  load test_helper
}

dockerfile_explanatory_comments() {
  grep -nE '^[[:space:]]*#' "${RS_SRC}/Dockerfile" |
    grep -vE '^[0-9]+:# (syntax|escape)=' |
    grep -vE '^[0-9]+:[[:space:]]*# hadolint (ignore|shell|global)' |
    grep -vE '^[0-9]+:[[:space:]]*# shellcheck (disable|enable|source|shell)=' |
    grep -vE '^[0-9]+:[[:space:]]*# SPDX-' ||
    true
}

@test "Dockerfile carries no explanatory comments" {
  run dockerfile_explanatory_comments
  echo "explanatory comment lines=$(printf '%s' "${output}" | grep -c . || true)"
  echo "${output}" | head -n 20
  [ "${status}" -eq 0 ]
  [ -z "${output}" ]
}

@test "Dockerfile keeps its hadolint directives" {
  run grep -cE '^[[:space:]]*# hadolint ignore=' "${RS_SRC}/Dockerfile"
  echo "hadolint directives=${output}"
  [ "${status}" -eq 0 ]
  [ "${output}" -ge 1 ]
}
