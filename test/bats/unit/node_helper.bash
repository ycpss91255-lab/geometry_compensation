NODE=/t/ros_node
IN_TOPIC=/t/ros_node/input/data
OUT_TOPIC=/t/ros_node/output/data
NODE_WS="${RS_WS}/node_ws"
NODE_SRC="${RS_WS}/node_src"

RS_PLANTED_CONFIG=(config/shell/x config/shell/extra.param.yaml config/notes.txt)

node_setup() {
  if [[ -f "${NODE_WS}/install/setup.bash" ]]; then
    # shellcheck disable=SC1091
    source "${NODE_WS}/install/setup.bash"
  fi
  NODE_LOG="${BATS_TEST_TMPDIR}/node.log"
  NODE_PID=""
  PUB_PID=""
  export ROS_DOMAIN_ID=$(($1 + BATS_TEST_NUMBER))
  export ROS_LOCALHOST_ONLY=1
}

node_teardown() {
  local pid
  for pid in "${PUB_PID}" "${NODE_PID}"; do
    [[ -n "${pid}" ]] || continue
    kill -INT -- "-${pid}" 2>/dev/null || kill -INT "${pid}" 2>/dev/null || true
    for _ in 1 2 3 4 5 6 7 8 9 10; do
      kill -0 "${pid}" 2>/dev/null || break
      sleep 0.5
    done
    kill -KILL -- "-${pid}" 2>/dev/null || kill -KILL "${pid}" 2>/dev/null || true
  done
  wait 2>/dev/null || true
  ros2 daemon stop >/dev/null 2>&1 || true
}

rs_node_build_once() {
  local ws="${NODE_WS}"
  if [[ ! -f "${ws}/build.status" ]]; then
    local src="${NODE_SRC}" rc=0 f
    rm -rf "${src}"
    mkdir -p "${src}" "${ws}"
    cp -a "${RS_SRC}/." "${src}/"
    rm -rf "${src}/target"
    for f in "${RS_PLANTED_CONFIG[@]}"; do
      mkdir -p "$(dirname "${src}/${f}")"
      echo "planted by the spec: must not be installed" >"${src}/${f}"
    done
    (
      cd "${ws}" &&
        COLCON_LOG_PATH="${ws}/log" colcon build \
          --base-paths "${src}" \
          --packages-up-to "${PKG}" \
          --build-base "${ws}/build" \
          --install-base "${ws}/install" \
          --event-handlers console_direct+
    ) >"${ws}/build.log" 2>&1 || rc=$?
    echo "${rc}" >"${ws}/build.status"
  fi
}

require_build() {
  if [[ "$(cat "${NODE_WS}/build.status")" != "0" ]]; then
    echo "colcon build of ${PKG} failed:"
    tail -n 60 "${NODE_WS}/build.log"
    return 1
  fi
  [[ -f "${NODE_WS}/install/setup.bash" ]] || { echo "no install/setup.bash"; return 1; }
}

share_dir() {
  ros2 pkg prefix --share "${PKG}" 2>/dev/null
}

repo_params() {
  local f
  f="$(share_dir)/config/ros_node.param.yaml"
  [[ -f "${f}" ]] || { echo "not installed: ${f}" >&2; return 1; }
  echo "${f}"
}

prefix_in() {
  python3 -c '
import sys, yaml
p = yaml.safe_load(open(sys.argv[1]))["/**"]["ros__parameters"]["processing"]["prefix"]
if not isinstance(p, str):
    sys.exit("processing.prefix is not a string: %r" % (p,))
print(p)
' "$1"
}

start_node() {
  timeout --signal=INT --kill-after=5 120 "$@" >"${NODE_LOG}" 2>&1 3>&- &
  NODE_PID=$!
}

start_launch() {
  require_build || return 1
  local wrapper="${BATS_TEST_TMPDIR}/wrap.launch.xml" a args=""
  for a in "$@"; do
    args+="      <arg name=\"${a%%:=*}\" value=\"${a#*:=}\"/>"$'\n'
  done
  cat >"${wrapper}" <<XML
<launch>
  <group>
    <push-ros-namespace namespace="t"/>
    <include file="\$(find-pkg-share ${PKG})/launch/ros_node.launch.xml">
${args}    </include>
  </group>
</launch>
XML
  start_node ros2 launch "${wrapper}"
}

start_run() {
  require_build || return 1
  start_node ros2 run "${PKG}" ros_node --ros-args -r __ns:=/t "$@"
}

node_topics() {
  local section="$1" info="$2"
  awk -v want="  ${section}:" '
    /^  [A-Z][A-Za-z ]*:$/ { insec = ($0 == want); next }
    insec && /^    \// { sub(/^ +/, ""); sub(/:.*/, ""); print }
  ' <<<"${info}" | grep -vxE '/parameter_events|/rosout' | sort
}

dump_node_log() {
  echo "node log:"
  cat "${NODE_LOG}"
}

wait_for_endpoints() {
  local info=""
  SUBS="" PUBS=""
  for _ in $(seq 1 15); do
    if ! kill -0 "${NODE_PID}" 2>/dev/null; then
      echo "node exited early"
      dump_node_log
      return 1
    fi
    info="$(ros2 node info --no-daemon --spin-time 1 "${NODE}" 2>/dev/null)" || true
    SUBS="$(node_topics Subscribers "${info}")"
    PUBS="$(node_topics Publishers "${info}")"
    [[ -n "${SUBS}" && -n "${PUBS}" ]] && return 0
    sleep 1
  done
  echo "timed out waiting for ${NODE} endpoints; last info:"
  echo "${info}"
  dump_node_log
  return 1
}

roundtrip() {
  local text="$1" got="${BATS_TEST_TMPDIR}/echo.out"
  wait_for_endpoints || return 1
  timeout --kill-after=5 30 ros2 topic echo --no-daemon --once --field data "${OUT_TOPIC}" std_msgs/msg/String \
    >"${got}" 2>&1 &
  local echo_pid=$!
  timeout --signal=INT --kill-after=5 40 ros2 topic pub -r 2 "${IN_TOPIC}" std_msgs/msg/String \
    "{data: '${text}'}" >/dev/null 2>&1 3>&- &
  PUB_PID=$!
  local rc=0
  wait "${echo_pid}" || rc=$?
  kill -INT "${PUB_PID}" 2>/dev/null || true
  if [[ "${rc}" -ne 0 ]]; then
    echo "no message on ${OUT_TOPIC} (echo exit ${rc}):"
    cat "${got}"
    dump_node_log
    return 1
  fi
  # shellcheck disable=SC2034
  RECEIVED="$(sed '/^---$/d' "${got}")"
}
