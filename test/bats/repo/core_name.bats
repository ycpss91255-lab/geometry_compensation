#!/usr/bin/env bats

setup() {
  load test_helper
}

@test "workspace dependency geometry_compensation_core points to core" {
  run yq -p toml -o yaml '.workspace.dependencies.geometry_compensation_core.path' "${RS_SRC}/Cargo.toml"
  echo "geometry_compensation_core.path=${output}"
  [ "${status}" -eq 0 ]
  [ "${output}" = "core" ]
}

@test "core/Cargo.toml names the package geometry_compensation_core" {
  run yq -p toml -o yaml '.package.name' "${RS_SRC}/core/Cargo.toml"
  echo "package.name=${output}"
  [ "${status}" -eq 0 ]
  [ "${output}" = "geometry_compensation_core" ]
}

@test "Cargo.lock includes geometry_compensation_core" {
  run yq -p toml -o yaml '.package[].name' "${RS_SRC}/Cargo.lock"
  echo "locked packages=[${output}]"
  [ "${status}" -eq 0 ]
  grep -qx geometry_compensation_core <<<"${output}"
}

@test "Cargo manifests and lockfile contain no node_core" {
  cd "${RS_SRC}"
  run grep -nw node_core Cargo.toml core/Cargo.toml Cargo.lock
  echo "${output}"
  [ "${status}" -eq 1 ]
}
