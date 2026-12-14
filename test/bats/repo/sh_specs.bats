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

@test "param default lint passes its fixtures (test/sh/param_default_lint_test.sh)" {
  run_spec param_default_lint_test.sh
  [ "${status}" -eq 0 ]
}

@test "README.md explains the template (test/sh/readme_test.sh)" {
  run_spec readme_test.sh
  [ "${status}" -eq 0 ]
}

@test "package names live only in test/package_names.sh (test/sh/package_names_test.sh)" {
  run_spec package_names_test.sh
  [ "${status}" -eq 0 ]
}
