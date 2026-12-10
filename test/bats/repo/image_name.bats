#!/usr/bin/env bats

setup() {
  load test_helper
}

setup_image_rule() {
  yq -p toml -o yaml '.image.rules[0].rule // ""' "${RS_SRC}/setup.toml"
}

@test "setup.toml first image rule pins the repo name geometry_compensation" {
  run setup_image_rule
  echo "setup.toml image.rules[0]=${output:-<unset>}"
  [ "${status}" -eq 0 ]
  [ "${output}" = "string:geometry_compensation" ]
}

@test "setup.toml image rules do not use the template name ros_node-rs" {
  run yq -p toml -o yaml '[.image.rules[].rule | select(. == "string:ros_node-rs")] | length' "${RS_SRC}/setup.toml"
  echo "template-name rules=${output}"
  [ "${status}" -eq 0 ]
  [ "${output}" = "0" ]
}
