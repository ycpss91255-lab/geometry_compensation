#!/usr/bin/env bats

load test_helper

rs_apply_copy() {
  local dir="${BATS_FILE_TMPDIR}/$1"
  mkdir -p "${dir}"
  tar -C "${RS_SRC}" \
    --exclude=./.git --exclude=./target --exclude=./log \
    --exclude=./setup.local.toml --exclude=./compose.yaml \
    --exclude=./.env --exclude=./.env.generated --exclude=./.env.local \
    -cf - . | tar -C "${dir}" -xf -
  local rc=0
  (cd "${dir}" && ./script/setup.sh apply) >"${BATS_FILE_TMPDIR}/$1.log" 2>&1 || rc=$?
  echo "${rc}" >"${BATS_FILE_TMPDIR}/$1.status"
}

setup_file() {
  rs_apply_copy geometry_compensation
  rs_apply_copy geometry_compensation-wt
  rs_apply_copy demo_ws/geometry_compensation-wt
}

rs_generated_image_name() {
  local status_file="${BATS_FILE_TMPDIR}/$1.status"
  [ "$(cat "${status_file}")" = "0" ] || {
    tail -40 "${BATS_FILE_TMPDIR}/$1.log"
    return 1
  }
  sed -n 's/^IMAGE_NAME=//p' "${BATS_FILE_TMPDIR}/$1/.env.generated" | tail -n 1
}

@test "setup.sh apply in a copy named geometry_compensation gives IMAGE_NAME geometry_compensation" {
  run rs_generated_image_name geometry_compensation
  echo "IMAGE_NAME=${output} want geometry_compensation"
  [ "${status}" -eq 0 ]
  [ "${output}" = "geometry_compensation" ]
}

@test "setup.sh apply in a copy named geometry_compensation-wt gives IMAGE_NAME geometry_compensation-wt" {
  run rs_generated_image_name geometry_compensation-wt
  echo "IMAGE_NAME=${output} want geometry_compensation-wt"
  [ "${status}" -eq 0 ]
  [ "${output}" = "geometry_compensation-wt" ]
}

@test "two copies with different directory names get different IMAGE_NAMEs" {
  local main wt
  main="$(rs_generated_image_name geometry_compensation)"
  wt="$(rs_generated_image_name geometry_compensation-wt)"
  echo "geometry_compensation -> ${main}, geometry_compensation-wt -> ${wt}"
  [ -n "${main}" ]
  [ -n "${wt}" ]
  [ "${main}" != "${wt}" ]
}

@test "setup.sh apply in a copy at demo_ws/geometry_compensation-wt gives IMAGE_NAME geometry_compensation-wt" {
  run rs_generated_image_name demo_ws/geometry_compensation-wt
  echo "IMAGE_NAME=${output} want geometry_compensation-wt"
  [ "${status}" -eq 0 ]
  [ "${output}" = "geometry_compensation-wt" ]
}
