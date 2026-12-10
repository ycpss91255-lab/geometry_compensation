#!/usr/bin/env bats

setup() {
  load test_helper
}

config_scope_files() {
  local f
  for f in \
    "${RS_SRC}/.hadolint.yaml" \
    "${RS_SRC}/justfile" \
    "${RS_SRC}/Cargo.toml" \
    "${RS_SRC}/setup.toml" \
    "${RS_SRC}"/ros/*.toml \
    "${RS_SRC}"/config/*.yaml \
    "${RS_SRC}"/ros/*.yaml; do
    [ -f "${f}" ] || continue
    [ -L "${f}" ] && continue
    echo "${f}"
  done
  find "${RS_SRC}/.github" -type f \( -name '*.yaml' -o -name '*.yml' \) | sort
}

comment_lines() {
  grep -nHE '^[[:space:]]*#|[[:space:]]#([[:space:]]|$)' "$@" |
    grep -vE ':[0-9]+:#!' |
    grep -vE 'uses:[[:space:]]*[^[:space:]]+@[0-9a-f]{40}[[:space:]]+#[[:space:]]*v[0-9][^[:space:]]*[[:space:]]*$' |
    grep -vE '#[[:space:]]*(SPDX-|shellcheck[[:space:]]|hadolint[[:space:]])' ||
    true
}

@test "config scope lists the non-symlink files of issue #16" {
  run config_scope_files
  echo "${output}"
  [ "${status}" -eq 0 ]
  [[ "${output}" == *"/Cargo.toml"* ]]
  [[ "${output}" == *"/setup.toml"* ]]
  [[ "${output}" == *"/ros/Cargo.toml"* ]]
  [[ "${output}" == *"/config/ros_node.param.yaml"* ]]
  [[ "${output}" == *"/.github/workflows/main.yaml"* ]]
  [[ "${output}" != *"/.hadolint.yaml"* ]]
  [[ "${output}" != *"${RS_SRC}/justfile"* ]]
}

@test "config files carry no explanatory comments" {
  mapfile -t files < <(config_scope_files)
  run comment_lines "${files[@]}"
  echo "${output}"
  [ "${status}" -eq 0 ]
  [ -z "${output}" ]
}
