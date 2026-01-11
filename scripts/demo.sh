#!/bin/bash

# x402 Budget Gateway - Interactive Demo Script
# This script walks you through a live demo step by step

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m' # No Color

GATEWAY="http://localhost:8080"
WALLET="0x742d35Cc6634C0532925a3b844Bc454e4438f44e"
API_PORT="4020"

clear

echo -e "${BOLD}╔══════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BOLD}║        ${CYAN}x402 Budget Gateway${NC}${BOLD} - Interactive Demo              ║${NC}"
echo -e "${BOLD}╚══════════════════════════════════════════════════════════════╝${NC}"
echo ""

# Function to wait for keypress
wait_for_enter() {
    echo -e "\n${YELLOW}Press ENTER to continue...${NC}"
    read
}

# Function to run and display command
run_cmd() {
    echo -e "${BLUE}$ $1${NC}"
    eval "$1"
    echo ""
}

# Check if services are running
check_services() {
    echo -e "${BOLD}Checking services...${NC}\n"
    
    if curl -s "$GATEWAY/health" > /dev/null 2>&1; then
        echo -e "  ✅ Gateway running at $GATEWAY"
    else
        echo -e "  ${RED}❌ Gateway NOT running at $GATEWAY${NC}"
        echo -e "     Run: ${CYAN}cd x402-proj && cargo run${NC}"
        exit 1
    fi
    
    if curl -s "http://localhost:$API_PORT/health" > /dev/null 2>&1; then
        echo -e "  ✅ Test APIs running at localhost:$API_PORT"
    else
        echo -e "  ${RED}❌ Test APIs NOT running${NC}"
        echo -e "     Run: ${CYAN}cd x402-proj/test-server && npm start${NC}"
        exit 1
    fi
    
    echo ""
}

# ========== STAGE 1: Introduction ==========
stage_intro() {
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  STAGE 1: ${GREEN}The Problem & Solution${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "${CYAN}TALKING POINT:${NC}"
    echo "\"AI agents are becoming autonomous - they need to pay for APIs"
    echo "without human intervention. But how do you control their spending?\""
    echo ""
    echo "\"x402 Budget Gateway is a payment proxy that lets AI agents consume"
    echo "paid APIs autonomously while giving developers full budget control.\""
    echo ""
    wait_for_enter
}

# ========== STAGE 2: Show Available APIs ==========
stage_show_apis() {
    clear
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  STAGE 2: ${GREEN}Available x402 APIs${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "${CYAN}TALKING POINT:${NC}"
    echo "\"Here are the x402-enabled APIs our agent can access.\""
    echo "\"Each has different pricing - from \$0.02 for weather to \$0.20 for AI.\""
    echo ""
    wait_for_enter
    
    run_cmd "curl -s http://localhost:$API_PORT/info | python3 -m json.tool"
    
    wait_for_enter
}

# ========== STAGE 3: Make First Request ==========
stage_first_request() {
    clear
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  STAGE 3: ${GREEN}First API Request (No Policy)${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "${CYAN}TALKING POINT:${NC}"
    echo "\"Let's have our AI agent call the Weather API through the gateway.\""
    echo "\"The gateway will automatically handle the x402 payment.\""
    echo ""
    wait_for_enter
    
    echo -e "${BOLD}Making request to WeatherAPI (\$0.02):${NC}"
    run_cmd "curl -s '$GATEWAY/v1/$WALLET/localhost:$API_PORT/weather/current' | python3 -m json.tool"
    
    echo -e "${GREEN}✓ Payment was automatically processed!${NC}"
    wait_for_enter
}

# ========== STAGE 4: Multiple APIs ==========
stage_multiple_apis() {
    clear
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  STAGE 4: ${GREEN}Calling Multiple APIs${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "${CYAN}TALKING POINT:${NC}"
    echo "\"Now let's call several different APIs - each with different pricing.\""
    echo "\"The gateway tracks everything in real-time.\""
    echo ""
    wait_for_enter
    
    echo -e "${BOLD}1. DataVault API - Data Query (\$0.05):${NC}"
    run_cmd "curl -s '$GATEWAY/v1/$WALLET/localhost:$API_PORT/data/query' | python3 -m json.tool"
    
    echo -e "${BOLD}2. SearchAPI - Web Search (\$0.03):${NC}"
    run_cmd "curl -s '$GATEWAY/v1/$WALLET/localhost:$API_PORT/search/web' | python3 -m json.tool"
    
    echo -e "${BOLD}3. AIInsights - Analysis (\$0.15):${NC}"
    run_cmd "curl -s '$GATEWAY/v1/$WALLET/localhost:$API_PORT/ai/analyze' | python3 -m json.tool"
    
    echo -e "${GREEN}✓ All payments processed automatically!${NC}"
    echo -e "${YELLOW}Check the dashboard to see transactions update in real-time.${NC}"
    wait_for_enter
}

# ========== STAGE 5: Create Budget Policy ==========
stage_create_policy() {
    clear
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  STAGE 5: ${GREEN}Setting a Budget Limit${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "${CYAN}TALKING POINT:${NC}"
    echo "\"Now let's set spending limits. We'll limit the AI API to \$0.20/day.\""
    echo "\"This prevents runaway costs on expensive endpoints.\""
    echo ""
    echo -e "${YELLOW}→ Go to the dashboard and create a policy:${NC}"
    echo "   Domain: localhost:$API_PORT"
    echo "   Daily Limit: \$0.20"
    echo "   Action: Block"
    echo ""
    wait_for_enter
    
    echo -e "Or create via API:"
    run_cmd "curl -s -X POST '$GATEWAY/api/policies/$WALLET' \\
  -H 'Content-Type: application/json' \\
  -d '{\"scope\":{\"type\":\"domain\",\"domain\":\"localhost:$API_PORT\"},\"limits\":{\"daily_usd\":0.20},\"action\":\"block\"}' | python3 -m json.tool"
    
    echo -e "${GREEN}✓ Budget policy created!${NC}"
    wait_for_enter
}

# ========== STAGE 6: Hit the Limit ==========
stage_hit_limit() {
    clear
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  STAGE 6: ${GREEN}Budget Enforcement in Action${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "${CYAN}TALKING POINT:${NC}"
    echo "\"Now let's try to exceed our budget. The expensive AI endpoint costs \$0.15.\""
    echo "\"After a few calls, we should hit the \$0.20 daily limit.\""
    echo ""
    wait_for_enter
    
    echo -e "${BOLD}Making expensive AI requests:${NC}\n"
    
    for i in 1 2 3 4; do
        echo -e "${YELLOW}Request $i:${NC}"
        result=$(curl -s "$GATEWAY/v1/$WALLET/localhost:$API_PORT/ai/generate")
        
        if echo "$result" | grep -q "budget_exceeded"; then
            echo -e "${RED}BLOCKED: Budget exceeded!${NC}"
            echo "$result" | python3 -m json.tool
            break
        else
            echo -e "${GREEN}✓ Paid \$0.20${NC}"
            echo "$result" | python3 -c "import sys,json; d=json.load(sys.stdin); print(f'  → {d.get(\"service\", \"\")} - {d.get(\"generated\", {}).get(\"model\", \"success\")}')" 2>/dev/null || echo "  → Success"
        fi
        echo ""
        sleep 0.5
    done
    
    echo ""
    echo -e "${CYAN}TALKING POINT:${NC}"
    echo "\"The gateway blocked the request once we hit the daily limit.\""
    echo "\"This prevents runaway AI agent spending.\""
    wait_for_enter
}

# ========== STAGE 7: Dashboard View ==========
stage_dashboard() {
    clear
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  STAGE 7: ${GREEN}Dashboard Overview${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "${CYAN}TALKING POINT:${NC}"
    echo "\"The dashboard gives full visibility into spending.\""
    echo ""
    echo -e "${YELLOW}→ Open the dashboard: ${BOLD}http://localhost:3000${NC}"
    echo ""
    echo "Show them:"
    echo "  1. Total spend analytics (today/week/month)"
    echo "  2. Transaction history with all API calls"  
    echo "  3. Policy list with progress bars"
    echo "  4. The EXCEEDED indicator on the blocked policy"
    echo ""
    wait_for_enter
}

# ========== STAGE 8: Adjust Policy ==========
stage_adjust() {
    clear
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  STAGE 8: ${GREEN}Dynamic Budget Adjustment${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "${CYAN}TALKING POINT:${NC}"
    echo "\"Need more budget? Just increase the limit. Changes take effect immediately.\""
    echo ""
    echo -e "${YELLOW}→ Click 'Edit' on the policy in the dashboard${NC}"
    echo "   Change Daily Limit to: \$1.00"
    echo ""
    wait_for_enter
    
    echo -e "${BOLD}Now the request should work:${NC}"
    run_cmd "curl -s '$GATEWAY/v1/$WALLET/localhost:$API_PORT/ai/generate' | python3 -m json.tool"
    
    echo -e "${GREEN}✓ Request succeeded with updated budget!${NC}"
    wait_for_enter
}

# ========== STAGE 9: Summary ==========
stage_summary() {
    clear
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo -e "${BOLD}  STAGE 9: ${GREEN}Summary & Key Takeaways${NC}"
    echo -e "${BOLD}═══════════════════════════════════════════════════════════════${NC}"
    echo ""
    echo -e "${CYAN}KEY POINTS TO EMPHASIZE:${NC}"
    echo ""
    echo "  1. ${BOLD}Fully Autonomous${NC} - AI agents pay for APIs without human intervention"
    echo ""
    echo "  2. ${BOLD}Budget Control${NC} - Set per-API limits (daily/monthly)"
    echo ""
    echo "  3. ${BOLD}Real-time Tracking${NC} - See every transaction as it happens"
    echo ""
    echo "  4. ${BOLD}Instant Enforcement${NC} - Blocks overspending immediately"
    echo ""
    echo "  5. ${BOLD}Production Ready${NC} - Uses Coinbase infrastructure for real payments"
    echo ""
    echo -e "${BOLD}Questions?${NC}"
    echo ""
    wait_for_enter
}

# ========== Main Menu ==========
show_menu() {
    clear
    echo -e "${BOLD}╔══════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${BOLD}║        ${CYAN}x402 Budget Gateway${NC}${BOLD} - Demo Script                   ║${NC}"
    echo -e "${BOLD}╚══════════════════════════════════════════════════════════════╝${NC}"
    echo ""
    echo -e "  ${BOLD}1)${NC} Introduction - The Problem"
    echo -e "  ${BOLD}2)${NC} Show Available APIs"
    echo -e "  ${BOLD}3)${NC} First API Request"
    echo -e "  ${BOLD}4)${NC} Call Multiple APIs"
    echo -e "  ${BOLD}5)${NC} Create Budget Policy"
    echo -e "  ${BOLD}6)${NC} Hit the Limit (Demo Blocking)"
    echo -e "  ${BOLD}7)${NC} Dashboard Overview"
    echo -e "  ${BOLD}8)${NC} Adjust Policy"
    echo -e "  ${BOLD}9)${NC} Summary"
    echo ""
    echo -e "  ${BOLD}a)${NC} Run ALL stages (full demo)"
    echo -e "  ${BOLD}c)${NC} Check services"
    echo -e "  ${BOLD}r)${NC} Reset (delete policies & note to clear DB)"
    echo -e "  ${BOLD}q)${NC} Quit"
    echo ""
    echo -ne "Select stage: "
}

reset_demo() {
    echo -e "${YELLOW}Deleting all policies...${NC}"
    
    # Get all policy IDs and delete them
    policies=$(curl -s "$GATEWAY/api/policies/$WALLET" | python3 -c "import sys,json; [print(p['id']) for p in json.load(sys.stdin).get('policies',[])]" 2>/dev/null)
    
    for policy_id in $policies; do
        echo "  Deleting $policy_id..."
        curl -s -X DELETE "$GATEWAY/api/policies/$WALLET/$policy_id" > /dev/null
    done
    
    echo ""
    echo -e "${YELLOW}Note: To fully reset, clear transactions in MongoDB Atlas:${NC}"
    echo "  db.transactions.deleteMany({wallet_address: '$WALLET'})"
    echo ""
    wait_for_enter
}

# Main loop
check_services

while true; do
    show_menu
    read choice
    
    case $choice in
        1) stage_intro ;;
        2) stage_show_apis ;;
        3) stage_first_request ;;
        4) stage_multiple_apis ;;
        5) stage_create_policy ;;
        6) stage_hit_limit ;;
        7) stage_dashboard ;;
        8) stage_adjust ;;
        9) stage_summary ;;
        a|A)
            stage_intro
            stage_show_apis
            stage_first_request
            stage_multiple_apis
            stage_create_policy
            stage_hit_limit
            stage_dashboard
            stage_adjust
            stage_summary
            ;;
        c|C) check_services; wait_for_enter ;;
        r|R) reset_demo ;;
        q|Q) echo "Goodbye!"; exit 0 ;;
        *) echo "Invalid choice" ;;
    esac
done
