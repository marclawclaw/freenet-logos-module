#!/usr/bin/env bash
# The package in a Logos daemon: another module has the node run, reaches it, and it is gone afterwards, also when the
# module's process is killed. It gives itself a network with loopback only, so it can't reach the real Freenet. Needs
# LOGOSCTL, and two .lgx files: MODULE (.#lgx) and CALLER (.#test-caller-lgx).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
if [[ -z ${ISOLATED:-} ]]; then
  ISOLATED=1 DBUS_SESSION_BUS_ADDRESS=unix:path=/nonexistent exec "$here/offline.sh" "$here/${0##*/}"
fi
[[ $(wc -l < /proc/net/route) -le 1 ]] || { echo "there is a network here" >&2; exit 1; }
root=$(mktemp -d)
ctl() { HOME="$root/home" "$LOGOSCTL" --json --config-dir "$root/logos" "$@"; }
trap 'ctl daemon stop >/dev/null 2>&1 || true; rm -rf "$root"' EXIT
fail() { echo "FAILED: $1" >&2; tail -n 15 "$root"/logos/logs/daemon.log | cut -c1-300 >&2; exit 1; }
node() { ctl call freenet_node_test_caller node "$1" | jq -r .result; }
# The node's own processes: those with the module's data directory in their arguments.
nodes() { pgrep -f "/freenet network .*$root/" || true; }
until_true() { # what, jq condition on the status
  local reply=
  for _ in $(seq 160); do reply=$(node status); jq -e ".ok | $2" <<<"$reply" >/dev/null 2>&1 && return; sleep 0.25; done
  fail "never $1: ${reply:0:900}"
}
until_gone() { for _ in $(seq 60); do [[ -z $(nodes) ]] && return; sleep 0.25; done; fail "the node still runs $1"; }

mkdir "$root/home"
ctl daemon start --detach >/dev/null
for lgx in "$MODULE" "$CALLER"; do ctl install "$lgx" -y >/dev/null; done
ctl module load freenet_node_test_caller >/dev/null || fail "load"
until_true "stopped" '.state == "stopped" and .address == null and .users == []'
[[ -z $(nodes) ]] || fail "it runs a node that nobody asked for"
# logosctl is no module.
[[ $(ctl call freenet_node_module start | jq -r .result | jq -r .error.code) == not_allowed ]] || fail "logosctl may start it"

# Without a network, it says what is wrong.
[[ $(node start) == '{"ok":null}' ]] || fail "start"
until_true "told of the missing network" '.state == "starting" and (.problem | contains("gateway"))'
[[ $(node stop) == '{"ok":null}' ]] || fail "stop"
until_true "stopped again" '.state == "stopped"'

# As the first node of a network of its own, it needs no other.
dir=$(dirname "$(find "$root" -name output.log -path '*/freenet_node_module/*')")
[[ -d $dir/data ]] || fail "no data directory"
printf '%s\n' --skip-load-from-network --is-gateway --network-address 127.0.0.1 --network-port 45999 \
  --public-network-address 127.0.0.1 --public-network-port 45999 >"$dir/test-arguments"
node start >/dev/null
until_true "running" '.state == "running" and .peers == 0 and .problem == null and .users == ["freenet_node_test_caller"]'
[[ $(ctl call freenet_node_test_caller heard | jq -r .result) == yes ]] || fail "no event"
status=$(node status | jq .ok)
version=$(curl -sf "http://$(jq -r .address <<<"$status")/v1/version" | jq -r .version)
[[ $version == "$(jq -r .version <<<"$status")" ]] || fail "it is Freenet $version"
[[ $(nodes | wc -l) -ge 1 ]] || fail "no process"

node stop >/dev/null
until_true "stopped at the end" '.state == "stopped"'
until_gone "after stop"

node start >/dev/null
until_true "running before the kill" '.state == "running"'
host=$(ps -o ppid= -p "$(pgrep -o -f "^/bin/sh -c .*$root/")" | tr -d ' ')
kill -9 "$host"
until_gone "after its module was killed"
echo PASSED
