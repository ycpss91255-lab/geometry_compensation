#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/_compose.sh"
cd "${repo_root}"

if ! log=$(./script/build.sh devel 2>&1); then
  printf '%s\n' "${log}" >&2
  echo "E2E FAIL"
  exit 1
fi

rc=0
output=$(COMPOSE_PROGRESS=quiet rs_compose_run devel ro -- 'cargo run --quiet --locked --example e2e') || rc=$?
if [[ -n ${output} ]]; then
  printf '%s\n' "${output}"
fi
if ((rc != 0)) && [[ ${output##*$'\n'} != "E2E FAIL" ]]; then
  echo "E2E FAIL"
fi
exit "${rc}"
