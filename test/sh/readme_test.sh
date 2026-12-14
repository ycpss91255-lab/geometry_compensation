#!/bin/sh

DOC="${DOC:-README.md}"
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
	'node_core' \
	'just test'

need_in '目錄結構' 'core/' 'test/'

need_in '開發' 'just build' 'just test' 'just lint' 'Docker'

if has_heading '共用映像'; then
	fail "$DOC still has the ROS shared-image section '## 共用映像'"
fi
for pat in '/opt/ros' 'ROS 2 Humble' 'ros:humble' 'colcon' 'rosidl' 'ament'; do
	if grep -qF "$pat" "$DOC"; then
		fail "$DOC still mentions the ROS toolchain ('$pat'): $(grep -nF "$pat" "$DOC" | head -n 3)"
	fi
done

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
