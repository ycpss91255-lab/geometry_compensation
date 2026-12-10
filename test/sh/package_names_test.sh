#!/bin/sh

DOC="${DOC:-README.md}"
NAMES_FILE="test/package_names.sh"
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

cargo_name() {
	awk -F'"' '
		/^\[/ { inpkg = ($0 == "[package]"); next }
		inpkg && /^name *=/ { print $2; exit }
	' "$1"
}

if [ ! -f "$NAMES_FILE" ]; then
	echo "FAIL: $NAMES_FILE does not exist"
	echo "FAILED: 1 check(s) failed"
	exit 1
fi
# shellcheck source=SCRIPTDIR/../package_names.sh
. "./$NAMES_FILE"
if [ -z "$PKG" ] || [ -z "$CORE" ]; then
	echo "FAIL: $NAMES_FILE must set PKG and CORE, got PKG='$PKG' CORE='$CORE'"
	echo "FAILED: 1 check(s) failed"
	exit 1
fi
name_re="$PKG|$CORE"

hits=$(grep -rnIE "$name_re" test | grep -v "^$NAMES_FILE:")
if [ -n "$hits" ]; then
	fail "package names hard-coded in test/ (use PKG / CORE from $NAMES_FILE):"
	printf '%s\n' "$hits" | cut -d: -f1,2 | sed 's/^/  /'
fi
paths=$(find test | grep -E "$name_re")
if [ -n "$paths" ]; then
	fail "package names in file names under test/:"
	printf '%s\n' "$paths" | sed 's/^/  /'
fi

xml_name=$(sed -n 's:^ *<name>\(.*\)</name> *$:\1:p' ros/package.xml | head -n 1)
[ "$xml_name" = "$PKG" ] ||
	fail "ros/package.xml <name> is '$xml_name', $NAMES_FILE has PKG=$PKG"
[ "$(cargo_name ros/Cargo.toml)" = "$PKG" ] ||
	fail "ros/Cargo.toml [package] name is '$(cargo_name ros/Cargo.toml)', $NAMES_FILE has PKG=$PKG"
[ "$(cargo_name core/Cargo.toml)" = "$CORE" ] ||
	fail "core/Cargo.toml [package] name is '$(cargo_name core/Cargo.toml)', $NAMES_FILE has CORE=$CORE"

sec='從範本建立 node repo'
if [ ! -f "$DOC" ]; then
	fail "$DOC does not exist"
elif ! grep -qxF "## $sec" "$DOC"; then
	fail "missing heading '## $sec' in $DOC"
else
	body=$(section "$sec")
	if printf '%s\n' "$body" | grep -qF "維持 \`$PKG\`"; then
		fail "section '## $sec' still says to keep (維持) \`$PKG\`"
	fi
	for s in \
		"$CORE" "$PKG" '<module>_core' '<module>_ros' \
		'Cargo.toml' 'core/Cargo.toml' 'ros/Cargo.toml' 'ros/package.xml' \
		'ros/src' 'launch/ros_node.launch.xml' "$NAMES_FILE" \
		'test/fixtures/topic_probe' \
		'cargo update --workspace' 'cargo fmt --all'; do
		printf '%s\n' "$body" | grep -qF -e "$s" ||
			fail "section '## $sec' does not mention '$s'"
	done
	printf '%s\n' "$body" | grep -E "$name_re" | grep -qF '<module>_' ||
		fail "section '## $sec' has no line renaming $CORE/$PKG to <module>_core/<module>_ros"
fi

if [ "$failures" -ne 0 ]; then
	echo "FAILED: $failures check(s) failed"
	exit 1
fi
echo "PASS"
exit 0
