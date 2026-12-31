#!/usr/bin/env bash
# Starts a program with the window and writes down every connection that it or its web view asks for. Any address outside
# this computer is a failure. Usage: network.sh program [arguments]
set -euo pipefail
log=$(mktemp -d)
if [ "$(uname)" = Linux ]; then
  # Every call of every process, so that even a very short one is seen.
  strace -f -qq -e trace=connect,sendto,sendmsg,sendmmsg -e signal=none -o "$log/calls" "$@" >"$log/out" 2>&1 || { tail -5 "$log/out"; exit 1; }
  grep -E 'sin6?_(addr|port)' "$log/calls" >"$log/seen" || true
  grep -vE 'inet_addr\("127\.|inet_pton\(AF_INET6, "::1"' "$log/seen" >"$log/outside" || true
  how="$(wc -l <"$log/calls") calls watched"
else
  # The page runs in a helper of the system, so its connections belong to another process. The system tells the program
  # of every packet. Its names are cut after 15 letters. Needs administrator rights, so only for throwaway computers.
  sudo tcpdump -i pktap,all -k NP -n -l '(tcp or udp) and not net 127.0.0.0/8 and not host ::1' >"$log/packets" 2>"$log/tcpdump" &
  # `kill -0` would not do: this user may not send a signal to a program of the administrator, so it says "gone" while it starts.
  until grep -qs 'listening on' "$log/tcpdump"; do
    ps -p $! >/dev/null || { echo 'tcpdump ended by itself:'; cat "$log/tcpdump"; exit 1; }
    sleep 0.1
  done
  ended=0
  "$@" >"$log/out" 2>&1 || ended=$?
  sleep 2
  sudo pkill -INT -x tcpdump
  wait $! || true
  if [ "$ended" != 0 ]; then tail -5 "$log/out"; exit 1; fi
  grep -E "e?proc (${WATCH:-walk|PhClean|com\.apple\.WebKi})" "$log/packets" >"$log/outside" || true
  how="$(wc -l <"$log/packets" | tr -d ' ') packets of the whole computer watched"
fi
if [ -s "$log/outside" ]; then
  echo "| $(uname) | **FAIL** | $(wc -l <"$log/outside") connections to other computers. $how |"
  head -20 "$log/outside"
  exit 1
fi
echo "| $(uname) | PASS | No connection to another computer. $how |"
