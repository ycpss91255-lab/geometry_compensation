#!/usr/bin/env bats

setup() {
  load test_helper
}

python_scope_files() {
  cd "${RS_SRC}" || return 1
  find . \( -path ./.base -o -path ./.git -o -name target \) -prune -o \
    \( -type f -o -type l \) -name '*.py' -print | sed 's|^\./||' | sort |
    while IFS= read -r f; do
      test -L "${f}" || printf '%s\n' "${f}"
    done
}

python_comment_lines() {
  local files
  files="$(python_scope_files)" || return 1
  [ -n "${files}" ] || return 1
  cd "${RS_SRC}" || return 1
  printf '%s\n' "${files}" | python3 -c '
import ast
import re
import sys
import tokenize

TOOL = re.compile(r"#\s*(-\*- coding|coding[:=]|type:|noqa|pylint:|pyright:|mypy:|fmt:|isort:|SPDX-License-Identifier:)")

for path in sys.stdin.read().split():
    with open(path, encoding="utf-8") as f:
        source = f.read()
    for node in ast.walk(ast.parse(source, path)):
        if isinstance(node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            if ast.get_docstring(node, clean=False) is not None:
                line = node.body[0].lineno
                print("%s:%d: docstring" % (path, line))
    with open(path, "rb") as f:
        for tok in tokenize.tokenize(f.readline):
            if tok.type != tokenize.COMMENT:
                continue
            if tok.start[0] == 1 and tok.string.startswith("#!"):
                continue
            if TOOL.match(tok.string):
                continue
            print("%s:%d: %s" % (path, tok.start[0], tok.string))
'
}

@test "python scope excludes vendored .base and symlinks" {
  run python_scope_files
  [ "${status}" -eq 0 ]
  [ -n "${output}" ]
  while IFS= read -r f; do
    [ ! -L "${RS_SRC}/${f}" ]
    [[ "${f}" != .base/* ]]
  done <<<"${output}"
  [[ "${output}" == *"script/lint/param_schema.py"* ]]
}

@test "python files outside vendored .base carry no docstrings or explanatory comments" {
  run python_comment_lines
  echo "${output}" | head -40
  echo "comment lines: $(printf '%s' "${output}" | grep -c .)"
  [ "${status}" -eq 0 ]
  [ -z "${output}" ]
}
