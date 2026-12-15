#!/usr/bin/env bats

load test_helper

@test "justfile exposes a top-level e2e recipe" {
  run rs_just_recipes
  echo "${output}"
  [ "${status}" -eq 0 ]
  grep -Fxq e2e <<<"${output}"
}

@test "example contains a binary mask, settings and expected values under 64 KiB" {
  cd "${RS_SRC}/example"
  python3 - <<'PY'
from pathlib import Path

files = [p for p in Path(".").rglob("*") if p.is_file()]
assert sum(p.stat().st_size for p in files) < 64 * 1024
assert any(p.stat().st_size for p in Path(".").glob("expected.*") if p.is_file())
assert any(p.stat().st_size for p in files if p.stem.startswith(("config", "settings")))

def binary_mask(path):
    data = path.read_bytes()
    if data.startswith((b"P2", b"P5")):
        kind, width, height, maximum, pixels = data.split(None, 4)
        values = list(pixels) if kind == b"P5" else list(map(int, pixels.split()))
        return len(values) == int(width) * int(height) and set(values) in ({0, 1}, {0, int(maximum)})
    return set(b"".join(data.split()).replace(b",", b"")) == set(b"01")

assert any(binary_mask(p) for p in files if p.suffix == ".pgm" or "mask" in p.stem)
PY
}
