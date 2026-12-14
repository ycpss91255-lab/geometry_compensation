#!/usr/bin/env bats

load test_helper

RUST_BASE_TAG="$(rs_spec_tag rust-base)"

setup_file() {
  rs_build_once rust-base "${RUST_BASE_TAG}"
}

@test "rust-base stage builds on its own (--target rust-base)" {
  run rs_build_status "${RUST_BASE_TAG}"
  [ "${output}" = "0" ] || { rs_build_log "${RUST_BASE_TAG}" | tail -40; false; }
}

@test "rust-base runs as root (Config.User empty or root; whoami=root)" {
  run docker image inspect -f '{{.Config.User}}' "${RUST_BASE_TAG}"
  echo "Config.User=${output}"
  [ "${status}" -eq 0 ]
  [[ "${output}" == "" || "${output}" == root || "${output}" == 0 || "${output}" == 0:0 ]]
  run docker run --rm --entrypoint whoami "${RUST_BASE_TAG}"
  echo "whoami=${output}"
  [ "${output}" = "root" ]
}

@test "rust-base has no entrypoint (Config.Entrypoint empty)" {
  run docker image inspect -f '{{json .Config.Entrypoint}}' "${RUST_BASE_TAG}"
  echo "Config.Entrypoint=${output}"
  [ "${status}" -eq 0 ]
  [[ "${output}" == null || "${output}" == "[]" ]]
}

@test "rust-base has no image user layer (no account with uid 1000-60000, no /home/user)" {
  run rs_in "${RUST_BASE_TAG}" -- \
    'getent passwd | awk -F: "\$3 >= 1000 && \$3 < 60000 {print}"; ls -d /home/* 2>/dev/null; true'
  echo "regular accounts / homes: ${output:-<none>}"
  [ "${status}" -eq 0 ]
  [ -z "${output}" ]
}

@test "rust-base: /etc/passwd has no account with uid >= 1000 (no host account baked in)" {
  run rs_in "${RUST_BASE_TAG}" -- \
    'awk -F: "\$3 >= 1000 && \$1 != \"nobody\" {print}" /etc/passwd'
  echo "accounts with uid >= 1000: ${output:-<none>}"
  [ "${status}" -eq 0 ]
  [ -z "${output}" ]
}

@test "rust-base has no ROS environment (no ROS_DISTRO in Config.Env)" {
  run docker image inspect -f '{{range .Config.Env}}{{println .}}{{end}}' "${RUST_BASE_TAG}"
  echo "${output}"
  [ "${status}" -eq 0 ]
  ! grep -q '^ROS_DISTRO=' <<<"${output}"
}

@test "rust-base has no /opt/ros and no /opt/interfaces" {
  run rs_in "${RUST_BASE_TAG}" -- 'ls -d /opt/ros /opt/interfaces 2>/dev/null; true'
  echo "found: ${output:-<none>}"
  [ "${status}" -eq 0 ]
  [ -z "${output}" ]
}

@test "rust-base has no colcon, ros2 or cargo-ament-build" {
  run rs_in "${RUST_BASE_TAG}" -- 'command -v colcon ros2 cargo-ament-build; true'
  echo "found: ${output:-<none>}"
  [ "${status}" -eq 0 ]
  [ -z "${output}" ]
}

@test "rust-base has cargo and rustc 1.85" {
  run rs_in "${RUST_BASE_TAG}" -- 'cargo --version && rustc --version'
  echo "${output}"
  [ "${status}" -eq 0 ]
  [[ "${output}" == *"cargo 1.85"* ]]
  [[ "${output}" == *"rustc 1.85"* ]]
}

@test "rust-base has rustfmt and clippy" {
  run rs_in "${RUST_BASE_TAG}" -- 'cargo fmt --version && cargo clippy --version'
  echo "${output}"
  [ "${status}" -eq 0 ]
}

@test "rust-base: cargo test runs a crate's tests" {
  # shellcheck disable=SC2016 # expanded in the container
  run rs_in "${RUST_BASE_TAG}" -- '
    d="$(mktemp -d)" && mkdir -p "${d}/src" &&
    printf "[package]\nname = \"probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n" >"${d}/Cargo.toml" &&
    echo "#[test] fn probe_runs() { assert_eq!(1 + 1, 2); }" >"${d}/src/lib.rs" &&
    CARGO_TARGET_DIR="${d}/target" cargo test --offline --manifest-path "${d}/Cargo.toml"'
  echo "${output}"
  [ "${status}" -eq 0 ]
  [[ "${output}" == *"test probe_runs ... ok"* ]]
}

@test "rust-base: any uid can write the Cargo registry under CARGO_HOME" {
  # shellcheck disable=SC2016 # expanded in the container
  run rs_in "${RUST_BASE_TAG}" --user 4242:4242 -e HOME=/tmp -- '
    echo "CARGO_HOME=${CARGO_HOME:-<unset>}"; [ -n "${CARGO_HOME:-}" ] &&
    mkdir -p "${CARGO_HOME}/registry/spec-4242" &&
    touch "${CARGO_HOME}/registry/spec-4242/probe"'
  echo "${output}"
  [ "${status}" -eq 0 ]
}
