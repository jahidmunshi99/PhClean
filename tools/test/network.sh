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
  # The page runs in a helper of the system, so its connections belong to another process.
  "$@" >"$log/out" 2>&1 &
  program=$!
  looks=0
  while kill -0 "$program" 2>/dev/null; do
    lsof -nP -iTCP -iUDP -a -c walk -c com.apple.WebKit -c PhClean 2>/dev/null >>"$log/seen" || true
    looks=$((looks + 1))
    sleep 0.1
  done
  wait "$program" || { tail -5 "$log/out"; exit 1; }
  grep -vE '^COMMAND|127\.0\.0\.1|\[::1\]' "$log/seen" >"$log/outside" || true
  how="$looks looks"
fi
if [ -s "$log/outside" ]; then
  echo "| $(uname) | **FAIL** | $(wc -l <"$log/outside") connections to other computers. $how |"
  sort "$log/outside" | uniq -c | head -20
  exit 1
fi
echo "| $(uname) | PASS | No connection to another computer. $how |"
