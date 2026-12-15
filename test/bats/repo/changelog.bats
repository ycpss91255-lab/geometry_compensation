#!/usr/bin/env bats

setup() {
  load test_helper
  changelog="${RS_SRC}/doc/changelog/CHANGELOG.md"
}

@test "CHANGELOG keeps Unreleased as the first section" {
  run grep -m1 '^## ' "${changelog}"
  [ "${status}" -eq 0 ]
  [ "${output}" = '## [Unreleased]' ]
}

@test "CHANGELOG has a dated v0.1.0-rc1 prerelease without the template placeholder" {
  run awk '
    /^## / { rc = ($2 == "[v0.1.0-rc1]") }
    rc { print }
  ' "${changelog}"
  [ "${status}" -eq 0 ]
  grep -Eq '^## \[v0\.1\.0-rc1\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$' <<<"${output}"
  grep -Fxq '預發布，測試用，不是正式版。' <<<"${output}"
  [[ "${output}" != *"Initial release"* ]]
}
