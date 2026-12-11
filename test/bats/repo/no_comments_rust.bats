#!/usr/bin/env bats

setup() {
  load test_helper
}

rust_sources() {
  find "${RS_SRC}/core" "${RS_SRC}/ros" -type f -name '*.rs' -not -path '*/target/*' | sort
}

rust_comment_lines() {
  local file
  while IFS= read -r file; do
    sed -E 's/"([^"\\]|\\.)*"/""/g' "${file}" |
      grep -nE '//' |
      sed "s|^|${file#"${RS_SRC}"/}:|"
  done < <(rust_sources)
}

@test "core and ros Rust sources exist" {
  run rust_sources
  [ "${status}" -eq 0 ]
  [ -n "${output}" ]
}

@test "core and ros Rust sources and tests carry no // /// //! comments" {
  run rust_comment_lines
  echo "${output}"
  [ -z "${output}" ]
}
