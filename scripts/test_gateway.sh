#!/bin/bash
# x402 Gateway Test Script
# Run this after starting all services

set -e

GATEWAY_URL="${GATEWAY_URL:-http://localhost:8080}"
SIDECAR_URL="${SIDECAR_URL:-http://localhost:3001}"
TEST_WALLET="0x1234567890abcdef1234567890abcdef12345678"

echo "============================================"
echo "  x402 Gateway Test Suite"
echo "============================================"
echo ""
echo "Gateway URL: $GATEWAY_URL"
echo "Sidecar URL: $SIDECAR_URL"
echo "Test Wallet: $TEST_WALLET"
echo ""

# Test 1: Health checks
echo "----------------------------------------"
echo "Test 1: Health Checks"
echo "----------------------------------------"

echo "1a. Gateway health..."
curl -s "$GATEWAY_URL/health" | jq . || echo "Gateway not responding"
echo ""

echo "1b. Sidecar health..."
curl -s "$SIDECAR_URL/health" | jq . || echo "Sidecar not responding"
echo ""

# Test 2: CDP Sidecar endpoints
echo "----------------------------------------"
echo "Test 2: CDP Sidecar Endpoints"
echo "----------------------------------------"

echo "2a. Get gateway address..."
curl -s "$SIDECAR_URL/gateway-address" | jq .
echo ""

echo "2b. Check balance (mock)..."
curl -s "$SIDECAR_URL/balance/$TEST_WALLET?network=base-sepolia" | jq .
echo ""

echo "2c. Check spend permission (mock)..."
curl -s "$SIDECAR_URL/permission/$TEST_WALLET" | jq .
echo ""

# Test 3: Dashboard API
echo "----------------------------------------"
echo "Test 3: Dashboard API"
echo "----------------------------------------"

echo "3a. Get policies..."
curl -s "$GATEWAY_URL/api/policies/$TEST_WALLET" | jq .
echo ""

echo "3b. Create a policy..."
curl -s -X POST "$GATEWAY_URL/api/policies/$TEST_WALLET" \
  -H "Content-Type: application/json" \
  -d '{
    "scope": {"type": "catch_all"},
    "limits": {"daily_usd": 10.0, "monthly_usd": 100.0},
    "action": "block"
  }' | jq .
echo ""

echo "3c. Get policies again..."
curl -s "$GATEWAY_URL/api/policies/$TEST_WALLET" | jq .
echo ""

echo "3d. Get transactions..."
curl -s "$GATEWAY_URL/api/transactions/$TEST_WALLET" | jq .
echo ""

echo "3e. Get spend analytics..."
curl -s "$GATEWAY_URL/api/analytics/$TEST_WALLET/spend" | jq .
echo ""

echo "3f. List known APIs..."
curl -s "$GATEWAY_URL/api/known-apis" | jq .
echo ""

# Test 4: Mock payment through sidecar
echo "----------------------------------------"
echo "Test 4: Mock Payment (Sidecar)"
echo "----------------------------------------"

echo "4a. Execute mock payment..."
curl -s -X POST "$SIDECAR_URL/pay" \
  -H "Content-Type: application/json" \
  -d "{
    \"smart_account\": \"$TEST_WALLET\",
    \"to_wallet\": \"0xrecipient1234567890abcdef1234567890abcdef\",
    \"amount_raw\": \"50000\",
    \"network\": \"base-sepolia\"
  }" | jq .
echo ""

# Test 5: Proxy endpoint (will fail with target API but tests routing)
echo "----------------------------------------"
echo "Test 5: Proxy Endpoint (Routing Test)"
echo "----------------------------------------"

echo "5a. Test proxy routing (will likely fail to reach target)..."
curl -s -w "\nHTTP Status: %{http_code}\n" \
  "$GATEWAY_URL/v1/$TEST_WALLET/httpbin.org/get" \
  -H "Accept: application/json" | head -20
echo ""

echo "============================================"
echo "  Tests Complete!"
echo "============================================"
echo ""
echo "Next steps:"
echo "1. Start MongoDB: mongod"
echo "2. Start Sidecar: cd cdp-sidecar && npm run dev"
echo "3. Start Gateway: cargo run"
echo "4. Run this script: ./scripts/test_gateway.sh"
echo ""
echo "For real x402 testing, you need an x402-enabled API."
echo "See: https://docs.cdp.coinbase.com/x402/welcome"
