#!/usr/bin/env bats

load test_helper

setup() {
  bats_require_minimum_version 1.5.0
  mkdir "${BATS_TEST_TMPDIR}/repo"
  cd "${BATS_TEST_TMPDIR}/repo"
  tar -C "${RS_SRC}" --exclude=./.git --exclude=./target --exclude=./log \
    --exclude=./setup.local.toml --exclude='./.env*' -cf - . | tar -xf -
  rm script/build.sh
}

check_e2e_failure() {
  chmod +x script/build.sh
  run --separate-stderr just e2e
  echo "${output}"
  echo "${stderr}"
  [ "${status}" -ne 0 ]
  [[ ${stderr} == *"$1"* ]]
  [ "${output##*$'\n'}" = "E2E FAIL" ]
}

@test "just e2e preserves the example compiler error on stderr and ends with E2E FAIL" {
  export E2E_IMAGE
  E2E_IMAGE="$(rs_spec_tag e2e-build-failure)"
  rs_build_once devel "${E2E_IMAGE}"
  [ "$(rs_build_status "${E2E_IMAGE}")" = 0 ] || { rs_build_log "${E2E_IMAGE}" | tail -40; return 1; }
  cat >script/build.sh <<'SH'
#!/usr/bin/env bash
[[ ${1:-devel} == devel ]]
SH
  cat >>script/local/_compose.sh <<'SH'

rs_compose_run() {
  [[ $1 == devel ]] || return 1
  shift 2
  local opts=()
  while [[ $1 != -- ]]; do
    opts+=("$1")
    shift
  done
  shift
  tar -cf - Cargo.toml Cargo.lock core example | docker run --rm -i \
    "${opts[@]}" --entrypoint bash "${E2E_IMAGE}" -ec '
      cd "$(mktemp -d)"
      tar -xf -
      exec bash -c "$1" bash "${@:2}"
    ' bash "$@"
}
SH
  echo 'compile_error!("forced e2e compilation failure");' >>core/examples/e2e.rs
  check_e2e_failure "forced e2e compilation failure"
}

@test "just e2e preserves the image build error on stderr and ends with E2E FAIL" {
  cat >script/build.sh <<'SH'
#!/usr/bin/env bash
echo "forced devel image build failure" >&2
exit 1
SH
  check_e2e_failure "forced devel image build failure"
}
