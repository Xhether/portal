export default function Home() {
  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-900 via-purple-900 to-slate-900">
      <main className="container mx-auto px-4 py-16">
        <div className="max-w-4xl mx-auto">
          {/* Header */}
          <div className="text-center mb-16">
            <h1 className="text-6xl font-bold text-white mb-4">
              x402 Gateway
            </h1>
            <p className="text-xl text-purple-200">
              Budget-controlled payment gateway for x402 APIs
            </p>
          </div>

          {/* Feature Cards */}
          <div className="grid md:grid-cols-3 gap-8 mb-16">
            <div className="bg-white/10 backdrop-blur-lg rounded-lg p-6 border border-purple-500/20">
              <div className="text-3xl mb-4">💳</div>
              <h3 className="text-xl font-semibold text-white mb-2">
                Automatic Payments
              </h3>
              <p className="text-purple-200">
                Proxy layer intercepts 402 responses and handles payments seamlessly
              </p>
            </div>

            <div className="bg-white/10 backdrop-blur-lg rounded-lg p-6 border border-purple-500/20">
              <div className="text-3xl mb-4">🛡️</div>
              <h3 className="text-xl font-semibold text-white mb-2">
                Budget Control
              </h3>
              <p className="text-purple-200">
                Set spending limits and policies to stay in control of API costs
              </p>
            </div>

            <div className="bg-white/10 backdrop-blur-lg rounded-lg p-6 border border-purple-500/20">
              <div className="text-3xl mb-4">📊</div>
              <h3 className="text-xl font-semibold text-white mb-2">
                Analytics Dashboard
              </h3>
              <p className="text-purple-200">
                Track spending per API, visualize usage trends, get alerts
              </p>
            </div>
          </div>

          {/* Architecture Overview */}
          <div className="bg-white/5 backdrop-blur-lg rounded-lg p-8 border border-purple-500/20">
            <h2 className="text-2xl font-bold text-white mb-4">
              Stack Overview
            </h2>
            <div className="space-y-3 text-purple-100">
              <div className="flex items-start">
                <span className="font-mono text-purple-400 mr-3">→</span>
                <span><strong className="text-white">Frontend:</strong> Next.js + Coinbase Embedded Wallets (USDC deposits)</span>
              </div>
              <div className="flex items-start">
                <span className="font-mono text-purple-400 mr-3">→</span>
                <span><strong className="text-white">Backend:</strong> Rust proxy for x402 payment handling</span>
              </div>
              <div className="flex items-start">
                <span className="font-mono text-purple-400 mr-3">→</span>
                <span><strong className="text-white">Database:</strong> MongoDB for policies, transactions, and analytics</span>
              </div>
            </div>
          </div>

          {/* CTA */}
          <div className="text-center mt-16">
            <button className="bg-purple-600 hover:bg-purple-700 text-white font-semibold px-8 py-3 rounded-lg transition-colors">
              Get Started
            </button>
          </div>
        </div>
      </main>
    </div>
  );
}
