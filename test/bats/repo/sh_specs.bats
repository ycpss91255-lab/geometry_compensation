#!/usr/bin/env bats

setup() {
  load test_helper
}

run_spec() {
  cd "${RS_SRC}" || return 1
  run sh "test/sh/$1"
  echo "exit=${status}"
  echo "${output}"
}

@test "README.md documents mark offsets and standalone verification (test/sh/readme_test.sh)" {
  run_spec readme_test.sh
  [ "${status}" -eq 0 ]
}
