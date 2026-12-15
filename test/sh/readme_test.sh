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

need_in '用途' 'geometry_compensation_core' 'mark' '偏移'
need_in '輸入' 'mark' 'mask' '已知尺寸' '相機內參' '任務設定'
need_in '輸出' 'mark' '偏移' 'status' 'optical' 'body' '座標'
need_in '驗證' 'cargo test' 'cargo run --example synthetic'

for pat in 'ros_node-rs' 'rust_ros2_template' 'node_core' 'Use this template' '從範本建立' 'node repo' 'publish-rust-base'; do
	if grep -qiF "$pat" "$DOC"; then
		fail "$DOC still mentions the template ('$pat')"
	fi
done

for pat in 'pipeline|pipe[-_ ]line|scheduler|(^|[^a-z])workflow([^a-z]|$)|upstream|downstream' \
	'管線|流水線|排程|上游|下游|工作流' \
	'vision_depth|object_pose|vision_interfaces|module[.]toml' \
	'貨架|儲位|棧板|pallet|shelf|shelves|(^|[^a-z])racks?([^a-z]|$)'; do
	if grep -qiE "$pat" "$DOC"; then
		fail "$DOC contains pipeline terminology: $(grep -niE "$pat" "$DOC" | head -n 3)"
	fi
done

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
if [ "$failures" -ne 0 ]; then
	echo "FAILED: $failures check(s) failed"
	exit 1
fi
echo "PASS"
exit 0
