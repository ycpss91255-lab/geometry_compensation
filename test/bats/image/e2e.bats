#!/usr/bin/env bats

load test_helper

setup() {
  bats_require_minimum_version 1.5.0
  local copy="${BATS_TEST_TMPDIR}/repo"
  mkdir "${copy}"
  cd "${copy}"
  tar -C "${RS_SRC}" --exclude=./.git --exclude=./target --exclude=./log \
    --exclude=./setup.local.toml --exclude='./.env*' -cf - . | tar -xf -
  export E2E_IMAGE
  E2E_IMAGE="$(rs_spec_tag e2e)"
  rs_build_once devel "${E2E_IMAGE}"
  [ "$(rs_build_status "${E2E_IMAGE}")" = 0 ] || { rs_build_log "${E2E_IMAGE}" | tail -40; return 1; }
  rm script/build.sh
  cat >script/build.sh <<'SH'
#!/usr/bin/env bash
[[ ${1:-devel} == devel ]]
SH
  chmod +x script/build.sh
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
  [[ $1 =~ cargo[[:space:]]+(run|build) && $1 == *--example* ]] || return 1
  touch .devel-example
  tar -cf - Cargo.toml Cargo.lock core example | docker run --rm -i \
    "${opts[@]}" --entrypoint bash "${E2E_IMAGE}" -ec '
      cd "$(mktemp -d)"
      tar -xf -
      exec bash -c "$1" bash "${@:2}"
    ' bash "$@"
}
SH
}

check_comparisons() {
  [ -f .devel-example ]
  local number='[+-]?([0-9]+([.][0-9]*)?|[.][0-9]+)([eE][+-]?[0-9]+)?'
  local value="(${number}|NaN|OK|MARK_[AB]_(NOT_FOUND|TOO_SMALL))([[:space:]]|$)"
  local sep='[[:space:]:=]*' line count=0
  for line in "${lines[@]}"; do
    [[ ${line} =~ (actual|expected|tol|實際值|預期值|容差) ]] || continue
    [[ ${line} =~ (actual|實際值)${sep}${value} ]]
    [[ ${line} =~ (expected|預期值)${sep}${value} ]]
    [[ ${line} =~ (tolerance|tol|容差)${sep}${number} ]]
    count=$((count + 1))
  done
  [ "${count}" -ge 2 ]
}

@test "just e2e runs the devel example and reports each comparison before E2E PASS" {
  run --separate-stderr just e2e
  echo "${output}"
  echo "${stderr}"
  [ "${status}" -eq 0 ]
  [ "${lines[-1]}" = "E2E PASS" ]
  check_comparisons
}

@test "just e2e reports E2E FAIL and exits nonzero for a wrong expected value in a copy" {
  python3 - <<'PY'
from pathlib import Path
import re

path = next(Path("example").glob("expected.*"), None)
assert path is not None, "missing example/expected.*"
data = path.read_text()
value = r"(?<![\w.])[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?"
changed = re.sub(value, "987654.0", data, count=1)
assert changed != data
path.write_text(changed)
PY
  run --separate-stderr just e2e
  echo "${output}"
  echo "${stderr}"
  [ "${status}" -ne 0 ]
  [ "${lines[-1]}" = "E2E FAIL" ]
  check_comparisons
  [[ ${output} =~ (expected|預期值)[[:space:]:=]*987654 ]]
}
