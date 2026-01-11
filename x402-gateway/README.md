# x402 Gateway Frontend

Next.js dashboard for the x402 payment gateway.

## Features

- 💳 **Embedded Wallet**: Deposit/withdraw USDC via Coinbase embedded wallets
- 📊 **Spend Dashboard**: Track balance, view spending trends, per-API breakdown
- ⚙️ **Policy Configuration**: Set budget limits and spending rules
- 🔔 **Alerts**: Get notified when spending thresholds are hit

## Tech Stack

- Next.js 15 (App Router)
- TypeScript
- Tailwind CSS
- Coinbase Wallet SDK (to be integrated)

## Getting Started

Install dependencies:

```bash
npm install
```

Run the development server:

```bash
npm run dev
```

Open [http://localhost:3000](http://localhost:3000) in your browser.

## Project Structure

```
x402-gateway/
├── app/
│   ├── layout.tsx          # Root layout
│   ├── page.tsx            # Home/landing page
│   └── globals.css         # Global styles
├── components/             # React components (to be added)
├── lib/                    # Utilities and API clients (to be added)
└── public/                 # Static assets
```

## Environment Variables

Create a `.env.local` file:

```env
NEXT_PUBLIC_BACKEND_URL=http://localhost:8080
NEXT_PUBLIC_COINBASE_PROJECT_ID=your_project_id
```

## Deployment

This app is optimized for deployment on Vercel:

```bash
npm run build
```

Deploy via Vercel CLI or connect your GitHub repo to Vercel.
