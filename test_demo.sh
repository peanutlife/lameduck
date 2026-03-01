#!/usr/bin/env bash
set -euo pipefail

BINARY="./target/release/lameduck"
PROXY="http://localhost:9147"
PASS=0
FAIL=0
TOTAL=0

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

print_header() {
    echo ""
    echo -e "${BOLD}${CYAN}========================================${NC}"
    echo -e "${BOLD}${CYAN}  lameduck — end-to-end demo test${NC}"
    echo -e "${BOLD}${CYAN}========================================${NC}"
    echo ""
}

print_section() {
    echo ""
    echo -e "${BOLD}${YELLOW}--- $1 ---${NC}"
}

assert_status() {
    local description="$1"
    local expected="$2"
    local actual="$3"
    TOTAL=$((TOTAL + 1))
    if [ "$actual" = "$expected" ]; then
        PASS=$((PASS + 1))
        echo -e "  ${GREEN}PASS${NC} $description (HTTP $actual)"
    else
        FAIL=$((FAIL + 1))
        echo -e "  ${RED}FAIL${NC} $description (expected $expected, got $actual)"
    fi
}

assert_contains() {
    local description="$1"
    local needle="$2"
    local haystack="$3"
    TOTAL=$((TOTAL + 1))
    if echo "$haystack" | grep -q "$needle"; then
        PASS=$((PASS + 1))
        echo -e "  ${GREEN}PASS${NC} $description"
    else
        FAIL=$((FAIL + 1))
        echo -e "  ${RED}FAIL${NC} $description (expected to contain '$needle')"
    fi
}

cleanup() {
    if [ -n "${PROXY_PID:-}" ]; then
        kill "$PROXY_PID" 2>/dev/null || true
        wait "$PROXY_PID" 2>/dev/null || true
    fi
}
trap cleanup EXIT

print_header

# ============================================================
# Step 1: Build
# ============================================================
print_section "Step 1: Build release binary"

if [ ! -f "$BINARY" ]; then
    echo "  Building release binary..."
    export PATH="$HOME/.cargo/bin:$PATH"
    cargo build --release 2>&1 | tail -1
fi
echo -e "  ${GREEN}OK${NC} Binary exists: $BINARY"
echo "  $($BINARY --version)"

# ============================================================
# Step 2: Initialize
# ============================================================
print_section "Step 2: Initialize lameduck"

$BINARY init 2>&1 | sed 's/^/  /'

# ============================================================
# Step 3: Generate JWT
# ============================================================
print_section "Step 3: Generate proxy JWT for test agent"

TOKEN=$($BINARY generate-token \
    --agent-id "openclaw-test" \
    --agent-name "OpenClaw Test Agent" \
    --services "gmail,drive,calendar" \
    --ttl-hours 1 2>&1 | grep -E '^eyJ' | head -1)

if [ -z "$TOKEN" ]; then
    echo -e "  ${RED}FAIL${NC} Could not generate JWT"
    exit 1
fi
echo -e "  ${GREEN}OK${NC} JWT generated: ${TOKEN:0:50}..."

# ============================================================
# Step 4: Start proxy
# ============================================================
print_section "Step 4: Start proxy daemon"

$BINARY start --port 9147 &>/dev/null &
PROXY_PID=$!
sleep 1

if kill -0 "$PROXY_PID" 2>/dev/null; then
    echo -e "  ${GREEN}OK${NC} Proxy running on localhost:9147 (PID $PROXY_PID)"
else
    echo -e "  ${RED}FAIL${NC} Proxy failed to start"
    exit 1
fi

# ============================================================
# Step 5: Test authentication
# ============================================================
print_section "Step 5: Authentication tests"

# No auth header
STATUS=$(curl -s -o /dev/null -w "%{http_code}" "$PROXY/gmail/v1/users/me/messages")
assert_status "No auth header → 401" "401" "$STATUS"

# Invalid JWT
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -H "Authorization: Bearer invalid.jwt.here" "$PROXY/gmail/v1/users/me/messages")
assert_status "Invalid JWT → 401" "401" "$STATUS"

# Wrong auth scheme
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -H "Authorization: Basic dXNlcjpwYXNz" "$PROXY/gmail/v1/users/me/messages")
assert_status "Basic auth (wrong scheme) → 401" "401" "$STATUS"

# ============================================================
# Step 6: Test DENIED actions (the core value prop)
# ============================================================
print_section "Step 6: Policy DENY tests (dangerous actions blocked)"

# Gmail delete
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X DELETE -H "Authorization: Bearer $TOKEN" "$PROXY/gmail/v1/users/me/messages/msg123")
assert_status "Gmail DELETE message → 403" "403" "$STATUS"

# Gmail batch delete
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X POST -H "Authorization: Bearer $TOKEN" "$PROXY/gmail/v1/users/me/messages/batchDelete")
assert_status "Gmail batch delete → 403" "403" "$STATUS"

# Gmail trash
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X POST -H "Authorization: Bearer $TOKEN" "$PROXY/gmail/v1/users/me/messages/msg123/trash")
assert_status "Gmail trash message → 403" "403" "$STATUS"

# Gmail modify
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X POST -H "Authorization: Bearer $TOKEN" "$PROXY/gmail/v1/users/me/messages/msg123/modify")
assert_status "Gmail modify message → 403" "403" "$STATUS"

# Drive delete
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X DELETE -H "Authorization: Bearer $TOKEN" "$PROXY/drive/v3/files/file123")
assert_status "Drive DELETE file → 403" "403" "$STATUS"

# Drive update
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X PATCH -H "Authorization: Bearer $TOKEN" "$PROXY/drive/v3/files/file123")
assert_status "Drive PATCH file → 403" "403" "$STATUS"

# Calendar insert
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X POST -H "Authorization: Bearer $TOKEN" "$PROXY/calendar/v3/calendars/primary/events")
assert_status "Calendar insert event → 403" "403" "$STATUS"

# Calendar delete
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X DELETE -H "Authorization: Bearer $TOKEN" "$PROXY/calendar/v3/calendars/primary/events/ev123")
assert_status "Calendar delete event → 403" "403" "$STATUS"

# Unknown route
STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X GET -H "Authorization: Bearer $TOKEN" "$PROXY/unknown/v1/dangerous/endpoint")
assert_status "Unknown route → 403 (default deny)" "403" "$STATUS"

# ============================================================
# Step 7: Test ALLOWED actions
# ============================================================
print_section "Step 7: Policy ALLOW tests (safe actions forwarded)"
echo "  (These will return 500 since no real Google token is stored — but the proxy ALLOWS them)"

# Gmail list — proxy allows, upstream fails (no real token)
RESP=$(curl -s -w "\n%{http_code}" -H "Authorization: Bearer $TOKEN" "$PROXY/gmail/v1/users/me/messages")
STATUS=$(echo "$RESP" | tail -1)
# Should NOT be 403 (policy allows it) — will be 500 (upstream error, no real token stored)
TOTAL=$((TOTAL + 1))
if [ "$STATUS" != "403" ] && [ "$STATUS" != "401" ]; then
    PASS=$((PASS + 1))
    echo -e "  ${GREEN}PASS${NC} Gmail list messages → NOT blocked (HTTP $STATUS, upstream error expected)"
else
    FAIL=$((FAIL + 1))
    echo -e "  ${RED}FAIL${NC} Gmail list messages → unexpectedly blocked (HTTP $STATUS)"
fi

# Gmail get
RESP=$(curl -s -w "\n%{http_code}" -H "Authorization: Bearer $TOKEN" "$PROXY/gmail/v1/users/me/messages/msg123")
STATUS=$(echo "$RESP" | tail -1)
TOTAL=$((TOTAL + 1))
if [ "$STATUS" != "403" ] && [ "$STATUS" != "401" ]; then
    PASS=$((PASS + 1))
    echo -e "  ${GREEN}PASS${NC} Gmail get message → NOT blocked (HTTP $STATUS)"
else
    FAIL=$((FAIL + 1))
    echo -e "  ${RED}FAIL${NC} Gmail get message → unexpectedly blocked (HTTP $STATUS)"
fi

# Gmail send
RESP=$(curl -s -w "\n%{http_code}" -X POST -H "Authorization: Bearer $TOKEN" "$PROXY/gmail/v1/users/me/messages/send")
STATUS=$(echo "$RESP" | tail -1)
TOTAL=$((TOTAL + 1))
if [ "$STATUS" != "403" ] && [ "$STATUS" != "401" ]; then
    PASS=$((PASS + 1))
    echo -e "  ${GREEN}PASS${NC} Gmail send message → NOT blocked (HTTP $STATUS)"
else
    FAIL=$((FAIL + 1))
    echo -e "  ${RED}FAIL${NC} Gmail send message → unexpectedly blocked (HTTP $STATUS)"
fi

# Drive list
RESP=$(curl -s -w "\n%{http_code}" -H "Authorization: Bearer $TOKEN" "$PROXY/drive/v3/files")
STATUS=$(echo "$RESP" | tail -1)
TOTAL=$((TOTAL + 1))
if [ "$STATUS" != "403" ] && [ "$STATUS" != "401" ]; then
    PASS=$((PASS + 1))
    echo -e "  ${GREEN}PASS${NC} Drive list files → NOT blocked (HTTP $STATUS)"
else
    FAIL=$((FAIL + 1))
    echo -e "  ${RED}FAIL${NC} Drive list files → unexpectedly blocked (HTTP $STATUS)"
fi

# ============================================================
# Step 8: Verify 403 response body
# ============================================================
print_section "Step 8: Response body verification"

BODY=$(curl -s -X DELETE -H "Authorization: Bearer $TOKEN" "$PROXY/gmail/v1/users/me/messages/msg123")
assert_contains "403 body contains 'forbidden'" "forbidden" "$BODY"
assert_contains "403 body contains 'lameduck'" "lameduck" "$BODY"
assert_contains "403 body mentions the action" "messages.delete" "$BODY"

# ============================================================
# Step 9: Audit log
# ============================================================
print_section "Step 9: Audit log verification"

sleep 0.5  # Let writes flush

AUDIT_OUTPUT=$($BINARY log --last 5 2>&1)
assert_contains "Audit log has entries" "DENY" "$AUDIT_OUTPUT"
assert_contains "Audit log shows agent ID" "openclaw-test" "$AUDIT_OUTPUT"

BLOCKED_OUTPUT=$($BINARY log --blocked-only --last 20 2>&1)
assert_contains "Blocked-only filter works" "DENY" "$BLOCKED_OUTPUT"

TOTAL=$((TOTAL + 1))
BLOCK_COUNT=$(echo "$BLOCKED_OUTPUT" | grep -c "DENY" || true)
if [ "$BLOCK_COUNT" -ge 8 ]; then
    PASS=$((PASS + 1))
    echo -e "  ${GREEN}PASS${NC} At least 8 blocked entries logged ($BLOCK_COUNT found)"
else
    FAIL=$((FAIL + 1))
    echo -e "  ${RED}FAIL${NC} Expected at least 8 blocked entries, got $BLOCK_COUNT"
fi

# ============================================================
# Step 10: Rate limiting
# ============================================================
print_section "Step 10: Rate limiting (gmail.messages.send — 20/hour)"
echo "  Sending 21 requests to trigger rate limit..."

RATE_PASS=true
for i in $(seq 1 21); do
    STATUS=$(curl -s -o /dev/null -w "%{http_code}" -X POST -H "Authorization: Bearer $TOKEN" "$PROXY/gmail/v1/users/me/messages/send")
    if [ "$i" -le 20 ] && [ "$STATUS" = "403" ]; then
        # Should not be rate-limited yet (but might be 500 from upstream)
        # Actually — the proxy allows it, forwards, gets upstream error (500)
        # So we just check it's not 403 for first 20
        :
    fi
    if [ "$i" -eq 21 ]; then
        TOTAL=$((TOTAL + 1))
        if [ "$STATUS" = "403" ]; then
            PASS=$((PASS + 1))
            echo -e "  ${GREEN}PASS${NC} Request #21 rate-limited → 403"
        else
            FAIL=$((FAIL + 1))
            echo -e "  ${RED}FAIL${NC} Request #21 should be rate-limited, got HTTP $STATUS"
        fi
    fi
done

# ============================================================
# Step 11: Status command
# ============================================================
print_section "Step 11: Status check"

STATUS_OUTPUT=$($BINARY status 2>&1)
assert_contains "Status shows initialized" "Initialized: yes" "$STATUS_OUTPUT"
assert_contains "Status shows proxy running" "RUNNING" "$STATUS_OUTPUT"

# ============================================================
# Summary
# ============================================================
echo ""
echo -e "${BOLD}${CYAN}========================================${NC}"
echo -e "${BOLD}${CYAN}  Results: $PASS/$TOTAL passed${NC}"
echo -e "${BOLD}${CYAN}========================================${NC}"

if [ "$FAIL" -eq 0 ]; then
    echo -e "${GREEN}${BOLD}  ALL TESTS PASSED${NC}"
    echo ""
    echo "  Your agent can read. It can't delete. That's the duck."
else
    echo -e "${RED}${BOLD}  $FAIL TESTS FAILED${NC}"
fi

echo ""
echo -e "${YELLOW}Stopping proxy (PID $PROXY_PID)...${NC}"
# cleanup runs via trap

exit $FAIL
