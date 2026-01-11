# x402 Budget Gateway 🔐💰

A payment proxy that enables autonomous AI agents to consume paid APIs with full budget controls. Built for the x402 HTTP payment protocol using Coinbase Developer Platform (CDP) infrastructure.

![x402 Gateway](https://img.shields.io/badge/x402-Payment%20Protocol-blue)
![Rust](https://img.shields.io/badge/Rust-1.70+-orange)
![License](https://img.shields.io/badge/License-MIT-green)

## 🎯 The Problem

AI agents are becoming autonomous - they can browse the web, call APIs, and make decisions. But how do they **pay** for premium APIs without human intervention? And more importantly, how do you **control their spending**?

## 💡 The Solution

**x402 Budget Gateway** is a payment proxy that:
- ✅ Lets AI agents consume paid APIs **autonomously**
- ✅ Handles **x402 micropayments** automatically (USDC on Base)
- ✅ Enforces **budget limits** (daily/monthly per API)
- ✅ Provides **real-time analytics** and spend tracking
- ✅ **Blocks overspending** before it happens

## 🏗️ Architecture

```
┌─────────────────┐      ┌──────────────────┐      ┌─────────────────┐
│   AI Agent      │──────│  x402 Gateway    │──────│  x402 API       │
│                 │      │  (Rust + Node)   │      │  (Any Provider) │
└─────────────────┘      └──────────────────┘      └─────────────────┘
                                │
                    ┌───────────┴───────────┐
                    │                       │
              ┌─────┴─────┐          ┌──────┴──────┐
              │  MongoDB  │          │  CDP SDK    │
              │ (Tracking)│          │ (Payments)  │
              └───────────┘          └─────────────┘
```

### Components

| Component | Technology | Purpose |
|-----------|------------|---------|
| **Gateway** | Rust (Axum) | Request proxying, budget enforcement |
| **CDP Sidecar** | Node.js (Express) | Payment execution via Coinbase SDK |
| **Dashboard** | Next.js | Real-time analytics & policy management |
| **Database** | MongoDB Atlas | Transaction & policy storage |

## 🚀 Quick Start

### Prerequisites

- Rust 1.70+
- Node.js 18+
- MongoDB Atlas account (free tier works)
- (Optional) CDP API credentials for real payments

### 1. Clone & Setup

```bash
git clone https://github.com/YOUR_USERNAME/x402-budget-gateway.git
cd x402-budget-gateway

# Copy environment template
cp .env.example .env
# Edit .env with your MongoDB URI
```

### 2. Start All Services

**Terminal 1: Rust Gateway**
```bash
cargo run
```

**Terminal 2: CDP Sidecar**
```bash
cd cdp-sidecar
npm install
npm run dev
```

**Terminal 3: Test API Server**
```bash
cd test-server
npm install
npm start
```

**Terminal 4: Frontend Dashboard**
```bash
cd frontend
npm install
npm run dev
```

### 3. Test It!

```bash
# Make a request through the gateway
curl "http://localhost:8080/v1/0x742d35Cc6634C0532925a3b844Bc454e4438f44e/localhost:4020/weather/current"

# View the dashboard
open http://localhost:3000
```

## 📊 Demo Script

An interactive demo script is included:

```bash
./scripts/demo.sh
```

This walks through:
1. Available APIs (Weather, Data, AI, Search)
2. Making autonomous payments
3. Setting budget policies
4. Watching limits get enforced
5. Real-time dashboard updates

## 🔧 Configuration

### Environment Variables (.env)

```bash
# Server
SERVER_HOST=0.0.0.0
SERVER_PORT=8080

# MongoDB
MONGODB_URI=mongodb+srv://user:pass@cluster.mongodb.net/?appName=Cluster
MONGODB_DATABASE=x402_gateway

# CDP Sidecar
CDP_SIDECAR_URL=http://localhost:3001
CDP_SIDECAR_PORT=3001

# (Optional) Real CDP credentials
CDP_API_KEY_NAME=your-key-name
CDP_API_KEY_PRIVATE_KEY=your-private-key

# Test Server
TEST_SERVER_PORT=4020

# Logging
RUST_LOG=info
```

## 📡 API Endpoints

### Proxy Endpoint
```
ANY /v1/{wallet_address}/{target_api_url}
```
Routes requests through the gateway with automatic x402 payment handling.

### Dashboard API
```
GET  /api/policies/{wallet}           - List budget policies
POST /api/policies/{wallet}           - Create policy
PUT  /api/policies/{wallet}/{id}      - Update policy
DEL  /api/policies/{wallet}/{id}      - Delete policy

GET  /api/transactions/{wallet}       - List transactions
GET  /api/analytics/{wallet}/spend    - Spend summary

DEL  /api/reset/{wallet}              - Reset all data (demo)
```

## 🎮 Test APIs

The included test server simulates 4 x402-enabled services:

| Service | Endpoints | Price Range |
|---------|-----------|-------------|
| **WeatherAPI** | `/weather/current`, `/forecast`, `/historical` | $0.02-$0.05 |
| **DataVault** | `/data/query`, `/export`, `/stream` | $0.05-$0.10 |
| **AIInsights** | `/ai/analyze`, `/summarize`, `/generate` | $0.10-$0.20 |
| **SearchAPI** | `/search/web`, `/images`, `/news` | $0.03-$0.04 |

## 🛡️ Budget Policies

Create policies to control spending:

```json
{
  "scope": {
    "type": "domain",
    "domain": "api.example.com"
  },
  "limits": {
    "daily_usd": 10.00,
    "monthly_usd": 100.00
  },
  "action": "block"
}
```

**Scope Types:**
- `domain` - Apply to specific API domain
- `catch_all` - Apply to all APIs

**Actions:**
- `block` - Reject requests exceeding limit
- `warn` - Allow but log warning

## 🔗 x402 Protocol

[x402](https://www.x402.org) is an HTTP-native payment protocol where **payment is authentication**. When an API requires payment:

1. Server returns `402 Payment Required` with payment instructions
2. Client constructs payment proof (signed USDC transfer)
3. Client retries request with `X-PAYMENT` header
4. Server verifies payment and returns data

This gateway handles steps 2-4 automatically on behalf of AI agents.

## 🏢 Production Deployment

For production use:

1. **Configure real CDP credentials** - Get API keys from [Coinbase Developer Platform](https://portal.cdp.coinbase.com)
2. **Set up Smart Accounts** - Required for spend permissions
3. **Deploy to cloud** - The gateway can run on any cloud provider
4. **Point to real x402 APIs** - Zyte, Cal.com, Boosty Labs, etc.

## 📁 Project Structure

```
x402-proj/
├── src/                    # Rust gateway source
│   ├── api/               # Dashboard REST API
│   ├── budget/            # Budget checking logic
│   ├── db/                # MongoDB repositories
│   ├── payment/           # Payment execution
│   ├── proxy/             # Request proxying & x402
│   └── main.rs            # Entry point
├── cdp-sidecar/           # Node.js CDP SDK wrapper
├── frontend/              # Next.js dashboard
├── test-server/           # Mock x402 APIs
├── scripts/               # Demo & utility scripts
└── config/                # Configuration files
```

## 🤝 Contributing

Contributions welcome! Please open an issue or PR.

## 📄 License

MIT License - see [LICENSE](LICENSE) for details.

## 🙏 Acknowledgments

- [x402 Protocol](https://www.x402.org) - The payment protocol standard
- [Coinbase Developer Platform](https://docs.cdp.coinbase.com) - Payment infrastructure
- [Base Network](https://base.org) - L2 for low-cost transactions

---

Built with ❤️ for the future of autonomous AI agents.
