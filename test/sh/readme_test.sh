#!/bin/sh

DOC="${DOC:-README.md}"
. ./test/package_names.sh
failures=0

fail() {
	echo "FAIL: $*"
	failures=$((failures + 1))
}

section() {
	awk -v want="## $1" '
		/^## / { insec = ($0 == want); next }
		insec
	' "$DOC"
}

has_heading() {
	grep -qxF "## $1" "$DOC"
}

need_in() {
	sec=$1
	shift
	if ! has_heading "$sec"; then
		fail "missing heading '## $sec'"
		return
	fi
	body=$(section "$sec")
	for s in "$@"; do
		printf '%s\n' "$body" | grep -qF -e "$s" ||
			fail "section '## $sec' does not mention '$s'"
	done
}

if [ ! -f "$DOC" ]; then
	fail "$DOC does not exist"
	echo "FAILED: $failures check(s) failed"
	exit 1
fi

first=$(grep -m1 '^# ' "$DOC")
[ "$first" = "# ros_node-rs" ] || fail "title is '$first', want '# ros_node-rs'"
if grep -qF 'rust_ros2_template' "$DOC"; then
	fail "old name rust_ros2_template still in $DOC"
fi

need_in '從範本建立 node repo' \
	'Use this template' \
	"$PKG" \
	'ros_node' \
	'config/ros_node.param.yaml' \
	'schema/ros_node.schema.json' \
	'launch/ros_node.launch.xml' \
	'ros/share/config' \
	'symlink' \
	'just test'

need_in '目錄結構' \
	'core/' 'ros/' 'config/' 'schema/' 'launch/' 'test/' 'doc/node-spec.md'

need_in '開發' 'just build' 'just test' 'just lint' 'Docker'

need_in '執行' \
	"ros2 launch $PKG ros_node.launch.xml" \
	'deploy_param_file' \
	'-p' \
	'topics.input.' \
	'topics.output.' \
	'qos.' \
	'node_ready' \
	'healthcheck'
if has_heading '執行'; then
	run_body=$(section '執行')
	printf '%s\n' "$run_body" | grep -F '<' | grep -F -- '-p' | grep -qE '部署' ||
		fail "section '## 執行' has no line giving the layer order (repo file < 部署 < -p)"
	printf '%s\n' "$run_body" |
		awk '/^[[:space:]]*```toml/ { inblk = 1; next } /^[[:space:]]*```/ { inblk = 0 } inblk' |
		grep -E '^[[:space:]]*test[[:space:]]*=' | grep -qF 'node_ready' ||
		fail "section '## 執行' has no toml block with a 'test = [... node_ready ...]' healthcheck line"
fi

need_in '共用映像' \
	'ghcr.io/ycpss91255-lab/ros_node-rs:main-rust-base' \
	'<tag>-rust-base' \
	'source /opt/ros/humble/setup.bash' \
	'base#2590' \
	'setup.toml' \
	'build_args' \
	'APT_MIRROR_UBUNTU=archive.ubuntu.com'

need_in '介面套件' 'vision_interfaces' 'v0.1.0' 'colcon' 'use ros_env::vision_interfaces;'

need_in 'QoS 注意事項' 'SensorDataQoS'

grep -qE '\]\((\./)?doc/node-spec\.md(#[^)]*)?\)' "$DOC" ||
	fail "no markdown link to doc/node-spec.md"

for pat in '/home/' '/Users/' '/root/'; do
	if grep -qF "$pat" "$DOC"; then
		fail "$DOC contains a home path ('$pat'): $(grep -nF "$pat" "$DOC" | head -n 3)"
	fi
done
bad=$(grep -oE '[^[:space:]`"(]+/ros_node-rs:devel' "$DOC" | grep -vxF '<user>/ros_node-rs:devel')
[ -z "$bad" ] || fail "local image names must be '<user>/ros_node-rs:devel', found: $bad"
grep -qF '<user>/ros_node-rs:devel' "$DOC" ||
	fail "$DOC does not name the local image '<user>/ros_node-rs:devel'"

if [ "$failures" -ne 0 ]; then
	echo "FAILED: $failures check(s) failed"
	exit 1
fi
echo "PASS"
exit 0
