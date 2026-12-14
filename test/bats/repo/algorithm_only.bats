#!/usr/bin/env bats

setup() {
  load test_helper
}

core_dependency_names() {
  yq -p toml -o yaml \
    '[(.dependencies // {}), (."dev-dependencies" // {}), (."build-dependencies" // {})] | .[] | keys | .[]' \
    "${RS_SRC}/core/Cargo.toml"
}

@test "Cargo workspace members are exactly core" {
  run yq -p toml -o json -I0 '.workspace.members' "${RS_SRC}/Cargo.toml"
  echo "workspace.members=${output}"
  [ "${status}" -eq 0 ]
  [ "${output}" = '["core"]' ]
}

@test "repo has no ros/ directory" {
  [ ! -e "${RS_SRC}/ros" ]
}

@test "repo has no launch/ directory" {
  [ ! -e "${RS_SRC}/launch" ]
}

@test "repo has no interfaces.repos" {
  [ ! -e "${RS_SRC}/interfaces.repos" ]
}

@test "core does not depend on rclrs, ros-env or vision_interfaces" {
  run core_dependency_names
  echo "core dependencies=[${output}]"
  [ "${status}" -eq 0 ]
  ! grep -qxE 'rclrs|ros-env|ros_env|vision_interfaces' <<<"${output}"
}

@test "repo has no config/ directory" {
  [ ! -e "${RS_SRC}/config" ]
}

@test "setup.toml BASE_IMAGE is not a ROS image" {
  run yq -p toml -o yaml \
    '[.build.args[] | select(.key == "BASE_IMAGE") | .value] | .[0] // ""' \
    "${RS_SRC}/setup.toml"
  echo "BASE_IMAGE=${output}"
  [ "${status}" -eq 0 ]
  [ -n "${output}" ]
  ! grep -qiE '(^|/)ros[:-]|humble' <<<"${output}"
}

@test "Dockerfile installs no ROS toolchain" {
  run grep -nEi 'ROS_DISTRO|/opt/ros|/opt/interfaces|colcon|rosidl|ament' "${RS_SRC}/Dockerfile"
  echo "${output:-<none>}"
  [ -z "${output}" ]
}

@test "script/local does not source a ROS environment" {
  run grep -rnE 'ROS_DISTRO|/opt/ros' "${RS_SRC}/script/local"
  echo "${output:-<none>}"
  [ -z "${output}" ]
}
