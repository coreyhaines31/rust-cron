#!/bin/sh
# Smoke-tests a built cron binary: known answers, JSON, help and exit codes.
# Usage: cargo build --release && sh tools/smoke.sh target/release/cron
set -eu
bin=${1:-./cron}

expect() {
  want=$1
  shift
  got=$("$bin" "$@")
  if [ "$got" != "$want" ]; then
    printf 'FAIL: cron %s\n  want: %s\n  got:  %s\n' "$*" "$want" "$got" >&2
    exit 1
  fi
}

expect_status() {
  want=$1
  shift
  set +e
  "$bin" "$@" >/dev/null 2>&1
  got=$?
  set -e
  if [ "$got" != "$want" ]; then
    printf 'FAIL: cron %s exited %s, want %s\n' "$*" "$got" "$want" >&2
    exit 1
  fi
}

expect "2026-12-28T09:00:00
2026-12-28T09:15:00
2026-12-28T09:30:00
2026-12-28T09:45:00
2026-12-28T10:00:00" next "*/15 9-17 * * MON-FRI" --from 2026-12-26T08:00:00 --count 5
expect "2028-02-29T00:00:00" next "0 0 29 2 *" --from 2026-01-01 --count 1
expect "2026-12-01T00:00:00" prev "0 0 1 * *" --from 2026-12-26T08:00:00
expect "valid: 0 0 1 * *
At 00:00 on day 1 of the month" validate "0 0 1 * *"
expect "At 00:00" describe "@daily"
expect "At 09:00 on Monday" describe "0 9 * * MON"
"$bin" next "@hourly" --from 2026-12-26T08:00:00 --count 1 --json | grep -q '"runs":\["2026-12-26T09:00:00"\]'
"$bin" validate "0 25 * * *" --json | grep -q '"field":"hour"'
"$bin" describe "@weekly" --json | grep -q '"fields":"0 0 \* \* 0"'
"$bin" --help | grep -q 'Usage: cron'
"$bin" next --help | grep -q -- '--json'
expect_status 0 next "@daily"
expect_status 0 validate "0 0 30 2 *"
expect_status 1 validate "0 25 * * *"
expect_status 1 next "* * * *"
expect_status 1 next "@daily" --from 2026-02-30
expect_status 1 next "0 0 30 2 *"
expect_status 2 next "@daily" --count 0
expect_status 2 frobnicate
expect_status 2 next
expect_status 2
echo "smoke test passed"
