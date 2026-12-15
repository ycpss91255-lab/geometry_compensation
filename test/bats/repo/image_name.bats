#!/usr/bin/env bats

setup() {
  load test_helper
}

setup_image_rule() {
  yq -p toml -o yaml '.image.rules[0].rule // ""' "${RS_SRC}/setup.toml"
}

@test "setup.toml first image rule is @basename" {
  run setup_image_rule
  echo "setup.toml image.rules[0]=${output:-<unset>}"
  [ "${status}" -eq 0 ]
  [ "${output}" = "@basename" ]
}

@test "setup.toml image rules have no string: rule" {
  run yq -p toml -o yaml '[.image.rules[].rule | select(test("^string:"))] | length' "${RS_SRC}/setup.toml"
  echo "string: rules=${output}"
  [ "${status}" -eq 0 ]
  [ "${output}" = "0" ]
}
