RS_SRC="${RS_SRC:-$(cd "${BATS_TEST_DIRNAME}/../../.." && pwd)}"
export RS_SRC

# shellcheck source=SCRIPTDIR/../../package_names.sh
source "${RS_SRC}/test/package_names.sh"
export PKG CORE

rs_just_recipes() {
  just --justfile "${RS_SRC}/justfile" --working-directory "${RS_SRC}" --summary |
    tr ' ' '\n' | grep -v '::' | sed '/^$/d'
}

rs_workflow_files() {
  find "${RS_SRC}/.github/workflows" -maxdepth 1 -type f \
    \( -name '*.yaml' -o -name '*.yml' \) | sort
}
