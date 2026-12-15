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
  E2E_IMAGE="$(rs_spec_tag e2e-fields)"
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

@test "just e2e compares every mark field and overall status in optical, body and single_row" {
  run --separate-stderr just e2e
  echo "${output}"
  echo "${stderr}"
  [ "${status}" -eq 0 ]
  [ "${lines[-1]}" = "E2E PASS" ]
  [ -f .devel-example ]
  python3 - "${output}" <<'PY'
import math
import re
import sys

fields = ("dx", "dy", "dz", "scale_m_per_px", "feature_row_px", "feature_col_px")
scale_a = 0.02 / 3
scale_b = 0.02 / 5
marks = {
    "optical.mark_a": (2 * scale_a, -scale_a, "NaN", scale_a, 2, 6),
    "body.mark_a": ("NaN", -2 * scale_a, scale_a, scale_a, 2, 6),
    "body.mark_b": ("NaN", 3 * scale_b, -scale_b, scale_b, 4, 1),
    "single_row.mark_a": ("NaN", "NaN", "NaN", 0.02, 1, 6),
}
wanted = {
    "optical.status": "OK",
    "body.status": "OK",
    "single_row.status": "MARK_A_TOO_SMALL",
}
for mark, values in marks.items():
    for field, value in zip(fields, values):
        wanted[f"{mark}.{field}"] = value

seen = set()
for line in sys.argv[1].splitlines()[:-1]:
    match = re.fullmatch(r"(\S+) 實際值=(\S+) 預期值=(\S+) 容差=(\S+)", line)
    assert match, line
    key, actual, expected, tolerance = match.groups()
    assert key in wanted and key not in seen, key
    seen.add(key)
    target = wanted[key]
    tol = float(tolerance)
    assert 0 <= tol <= 1e-9, line
    if isinstance(target, str):
        assert actual == expected == target, line
    else:
        assert abs(float(expected) - target) <= 1e-9, line
        assert math.isclose(float(actual), float(expected), rel_tol=0, abs_tol=tol), line
assert seen == wanted.keys(), sorted(wanted.keys() - seen)
PY
}

check_mismatch() {
  local key="$1" expected="$2" actual="$3"
  sed -i "s/^${key//./[.]}=.*/${key}=${expected}/" example/expected.txt
  run --separate-stderr just e2e
  echo "${output}"
  echo "${stderr}"
  [ "${status}" -ne 0 ]
  [ "${lines[-1]}" = "E2E FAIL" ]
  grep -F "${key} 實際值=${actual} 預期值=${expected} 容差=" <<<"${output}"
}

@test "just e2e rejects a finite mark_b value when NaN is expected" {
  check_mismatch body.mark_b.dy NaN 0.012
}

@test "just e2e rejects a NaN offset when a finite value is expected" {
  check_mismatch single_row.mark_a.dx 1 NaN
}

@test "just e2e rejects an incorrect overall status" {
  check_mismatch single_row.status OK MARK_A_TOO_SMALL
}
