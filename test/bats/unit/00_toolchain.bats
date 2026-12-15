#!/usr/bin/env bats

setup() {
  load test_helper
}

@test "no ROS environment (ROS_DISTRO unset)" {
  echo "ROS_DISTRO=${ROS_DISTRO:-<unset>}"
  [ -z "${ROS_DISTRO:-}" ]
}

@test "no ROS installation under /opt/ros" {
  run ls -A /opt/ros
  echo "/opt/ros: ${output}"
  [ ! -e /opt/ros ]
}

@test "no interface packages under /opt/interfaces" {
  run ls -A /opt/interfaces
  echo "/opt/interfaces: ${output}"
  [ ! -e /opt/interfaces ]
}

@test "ros2 and colcon are not on PATH" {
  run bash -c 'command -v ros2 colcon'
  echo "found: ${output:-<none>}"
  [ -z "${output}" ]
}

@test "cargo is on PATH and runs" {
  run cargo --version
  echo "${output}"
  [ "${status}" -eq 0 ]
  [[ "${output}" == cargo\ * ]]
}

@test "rustc is on PATH and runs" {
  run rustc --version
  echo "${output}"
  [ "${status}" -eq 0 ]
  [[ "${output}" == rustc\ * ]]
}

@test "cargo fmt and cargo clippy run" {
  run bash -c 'cargo fmt --version && cargo clippy --version'
  echo "${output}"
  [ "${status}" -eq 0 ]
}

@test "repo source is mounted at RS_SRC" {
  [ -f "${RS_SRC}/test/bats/unit/test_helper.bash" ]
}
