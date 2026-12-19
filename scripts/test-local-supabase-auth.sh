#!/usr/bin/env bash
set -euo pipefail

eval "$(supabase status -o env)"
: "${API_URL:?Supabase API_URL missing}"
: "${ANON_KEY:?Supabase ANON_KEY missing}"

request_otp() {
  local phone="$1"
  curl --silent --show-error --output "$RUNNER_TEMP/request-response.json" --write-out '%{http_code}' \
    "$API_URL/auth/v1/otp" \
    -H "apikey: $ANON_KEY" -H 'Content-Type: application/json' \
    --data "{\"phone\":\"$phone\",\"create_user\":true}"
}

verify_code() {
  local phone="$1" code="$2"
  curl --silent --show-error --output "$RUNNER_TEMP/verify-response.json" --write-out '%{http_code}' \
    "$API_URL/auth/v1/verify" \
    -H "apikey: $ANON_KEY" -H 'Content-Type: application/json' \
    --data "{\"type\":\"sms\",\"phone\":\"$phone\",\"token\":\"$code\"}"
}

expect_code() {
  local actual="$1" expected="$2" label="$3"
  if [ "$actual" != "$expected" ]; then
    echo "FAIL: $label expected HTTP $expected, got $actual"
    cat "$RUNNER_TEMP/verify-response.json" 2>/dev/null || true
    cat "$RUNNER_TEMP/request-response.json" 2>/dev/null || true
    exit 1
  fi
  echo "PASS: $label (HTTP $actual)"
}

phone_a='+15555550123'
phone_b='+15555550124'
phone_c='+15555550125'
phone_d='+15555550126'
phone_e='+15555550127'

expect_code "$(request_otp "$phone_a")" 200 "request OTP"
expect_code "$(verify_code "$phone_a" 123456)" 200 "valid OTP creates session"
reuse="$(verify_code "$phone_a" 123456)"
if [ "$reuse" = 200 ]; then
  echo 'FAIL: OTP reuse unexpectedly succeeded'
  exit 1
fi
echo "PASS: OTP reuse rejected (HTTP $reuse)"

expect_code "$(request_otp "$phone_a")" 200 "request OTP for mismatch test"
mismatch="$(verify_code "$phone_b" 123456)"
if [ "$mismatch" = 200 ]; then
  echo 'FAIL: code for one phone verified a different phone'
  exit 1
fi
echo "PASS: different phone rejected (HTTP $mismatch)"

expect_code "$(request_otp "$phone_c")" 200 "request OTP for concurrent verification"
eval "$(supabase status -o env)"
verify_code "$phone_c" 789012 > "$RUNNER_TEMP/concurrent-a.out" &
pid_a=$!
verify_code "$phone_c" 789012 > "$RUNNER_TEMP/concurrent-b.out" &
pid_b=$!
wait "$pid_a" || true
wait "$pid_b" || true
status_a="$(cat "$RUNNER_TEMP/concurrent-a.out")"
status_b="$(cat "$RUNNER_TEMP/concurrent-b.out")"
successes=0
[ "$status_a" = 200 ] && successes=$((successes + 1))
[ "$status_b" = 200 ] && successes=$((successes + 1))
if [ "$successes" -ne 1 ]; then
  echo "FAIL: concurrent single-use verification expected exactly one success; got $status_a and $status_b"
  exit 1
fi
echo "PASS: concurrent verification accepted exactly one request ($status_a / $status_b)"


expect_code "$(request_otp "$phone_e")" 200 "request OTP for expiry test"
sleep 6
expired="$(verify_code "$phone_e" 567890)"
if [ "$expired" = 200 ]; then
  echo 'FAIL: expired OTP unexpectedly verified'
  exit 1
fi
echo "PASS: expired OTP rejected (HTTP $expired)"

expect_code "$(request_otp "$phone_d")" 200 "request OTP for verification rate limit"
rate_limited=0
for i in $(seq 1 40); do
  code="$(printf '%06d' "$((900000 + i))")"
  status="$(verify_code "$phone_d" "$code")"
  if [ "$status" = 429 ]; then
    rate_limited=1
    echo "PASS: verification attempt/IP rate limit enforced at attempt $i (HTTP 429)"
    break
  fi
done
if [ "$rate_limited" -ne 1 ]; then
  echo 'FAIL: expected Auth verification rate limit HTTP 429'
  exit 1
fi
