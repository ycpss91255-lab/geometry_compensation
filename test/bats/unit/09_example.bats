#!/usr/bin/env bats

setup() {
  load test_helper
}

@test "synthetic example constructs a mask and camera principal point without external data" {
  local example="${RS_SRC}/core/examples/synthetic.rs"
  [ -f "${example}" ]
  grep -qF 'Mask::new' "${example}"
  grep -qiE 'cx.*700[.]0' "${example}"
  grep -qiE 'cy.*415[.]0' "${example}"
  grep -qE 'compute[[:space:]]*\(' "${example}"
  run grep -nE 'include(_bytes|_str)?!|std::(fs|net)|File::open|read_to_string' "${example}"
  [ "${status}" -eq 1 ]
}

@test "cargo run --example synthetic prints optical offsets for center (750,405), principal point (700,415) and 0.002 m/px" {
  local src
  src="$(rs_stage_src)"
  cd "${src}"
  run cargo run --example synthetic --quiet --locked --offline
  echo "${output}"
  [ "${status}" -eq 0 ]
  [ "${output}" = 'optical dx=0.100 m dy=-0.020 m' ]
}
