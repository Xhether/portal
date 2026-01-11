'use client';

import { useState, useEffect } from 'react';

// Demo wallet address
const DEMO_WALLET = '0x742d35Cc6634C0532925a3b844Bc454e4438f44e';
const GATEWAY_URL = 'http://localhost:8080';

interface SpendData {
  today: number;
  week: number;
  month: number;
  total: number;
}

interface Transaction {
  id: string;
  api_domain: string;
  endpoint: string;
  cost_usd: number;
  timestamp: string;
  tx_hash: string;
}

interface Policy {
  id: string;
  scope: { type: string; domain?: string };
  limits: { daily_usd?: number; monthly_usd?: number };
  action: string;
}

interface PolicySpend {
  daily: number;
  monthly: number;
}

export default function Dashboard() {
  const [wallet] = useState(DEMO_WALLET);
  const [spend, setSpend] = useState<SpendData>({ today: 0, week: 0, month: 0, total: 0 });
  const [transactions, setTransactions] = useState<Transaction[]>([]);
  const [policies, setPolicies] = useState<Policy[]>([]);
  const [loading, setLoading] = useState(true);
  const [domainSpend, setDomainSpend] = useState<Record<string, PolicySpend>>({});
  const [copied, setCopied] = useState(false);

  // Policy modal state
  const [showPolicyModal, setShowPolicyModal] = useState(false);
  const [editingPolicyId, setEditingPolicyId] = useState<string | null>(null);
  const [policyDomain, setPolicyDomain] = useState('');
  const [policyDailyLimit, setPolicyDailyLimit] = useState('');
  const [policyMonthlyLimit, setPolicyMonthlyLimit] = useState('');
  const [policyAction, setPolicyAction] = useState('block');
  const [savingPolicy, setSavingPolicy] = useState(false);

  const gatewayEndpoint = `${GATEWAY_URL}/v1/${wallet}/`;

  useEffect(() => {
    fetchData();
    // Auto-refresh every 5 seconds
    const interval = setInterval(fetchData, 5000);
    return () => clearInterval(interval);
  }, [wallet]);

  async function fetchData() {
    try {
      // Fetch transactions
      const txRes = await fetch(`${GATEWAY_URL}/api/transactions/${wallet}?limit=50`);
      if (txRes.ok) {
        const data = await txRes.json();
        const txList = data.transactions || [];
        setTransactions(txList);

        // Calculate spend from transactions
        const now = new Date();
        const todayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate());
        const weekStart = new Date(todayStart.getTime() - 7 * 24 * 60 * 60 * 1000);
        const monthStart = new Date(now.getFullYear(), now.getMonth(), 1);

        let todaySpend = 0, weekSpend = 0, monthSpend = 0, totalSpend = 0;

        txList.forEach((tx: Transaction) => {
          const txDate = new Date(tx.timestamp);
          const amount = tx.cost_usd || 0;
          totalSpend += amount;

          if (txDate >= monthStart) monthSpend += amount;
          if (txDate >= weekStart) weekSpend += amount;
          if (txDate >= todayStart) todaySpend += amount;
        });

        setSpend({
          today: todaySpend,
          week: weekSpend,
          month: monthSpend,
          total: totalSpend,
        });

        // Calculate spend per domain for policy limit tracking
        const domainSpendMap: Record<string, PolicySpend> = {};
        txList.forEach((tx: Transaction) => {
          const txDate = new Date(tx.timestamp);
          const amount = tx.cost_usd || 0;
          const domain = tx.api_domain;

          if (!domainSpendMap[domain]) {
            domainSpendMap[domain] = { daily: 0, monthly: 0 };
          }

          if (txDate >= todayStart) {
            domainSpendMap[domain].daily += amount;
          }
          if (txDate >= monthStart) {
            domainSpendMap[domain].monthly += amount;
          }
        });
        setDomainSpend(domainSpendMap);
      }

      // Fetch policies
      const polRes = await fetch(`${GATEWAY_URL}/api/policies/${wallet}`);
      if (polRes.ok) {
        const data = await polRes.json();
        setPolicies(data.policies || []);
      }
    } catch (error) {
      console.error('Failed to fetch data:', error);
    }
    setLoading(false);
  }

  function copyEndpoint() {
    navigator.clipboard.writeText(gatewayEndpoint);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  }

  function formatUSD(amount: number): string {
    return new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: 'USD',
      minimumFractionDigits: 2,
    }).format(amount);
  }

  function truncateHash(hash: string): string {
    if (!hash) return '';
    return `${hash.slice(0, 6)}...${hash.slice(-4)}`;
  }

  function timeAgo(timestamp: string): string {
    const now = new Date();
    const then = new Date(timestamp);
    const seconds = Math.floor((now.getTime() - then.getTime()) / 1000);

    if (seconds < 60) return 'just now';
    if (seconds < 3600) return `${Math.floor(seconds / 60)}m ago`;
    if (seconds < 86400) return `${Math.floor(seconds / 3600)}h ago`;
    return `${Math.floor(seconds / 86400)}d ago`;
  }

  function openAddPolicyModal() {
    setEditingPolicyId(null);
    setPolicyDomain('');
    setPolicyDailyLimit('');
    setPolicyMonthlyLimit('');
    setPolicyAction('block');
    setShowPolicyModal(true);
  }

  function openEditPolicyModal(policy: Policy) {
    setEditingPolicyId(policy.id);
    setPolicyDomain(policy.scope.domain || '');
    setPolicyDailyLimit(policy.limits.daily_usd?.toString() || '');
    setPolicyMonthlyLimit(policy.limits.monthly_usd?.toString() || '');
    setPolicyAction(policy.action);
    setShowPolicyModal(true);
  }

  async function savePolicy() {
    setSavingPolicy(true);
    try {
      const scope = policyDomain.trim()
        ? { type: 'domain', domain: policyDomain.trim() }
        : { type: 'catch_all' };

      const limits: { daily_usd?: number; monthly_usd?: number } = {};
      if (policyDailyLimit) limits.daily_usd = parseFloat(policyDailyLimit);
      if (policyMonthlyLimit) limits.monthly_usd = parseFloat(policyMonthlyLimit);

      const isEdit = editingPolicyId !== null;
      const url = isEdit
        ? `${GATEWAY_URL}/api/policies/${wallet}/${editingPolicyId}`
        : `${GATEWAY_URL}/api/policies/${wallet}`;

      const res = await fetch(url, {
        method: isEdit ? 'PUT' : 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ scope, limits, action: policyAction }),
      });

      if (res.ok) {
        setShowPolicyModal(false);
        setEditingPolicyId(null);
        setPolicyDomain('');
        setPolicyDailyLimit('');
        setPolicyMonthlyLimit('');
        fetchData();
      } else {
        const err = await res.json();
        alert(`Failed to ${isEdit ? 'update' : 'create'} policy: ${err.message || 'Unknown error'}`);
      }
    } catch (error) {
      console.error('Failed to save policy:', error);
      alert('Failed to save policy');
    }
    setSavingPolicy(false);
  }

  async function deletePolicy(policyId: string) {
    if (!confirm('Delete this policy?')) return;
    try {
      await fetch(`${GATEWAY_URL}/api/policies/${wallet}/${policyId}`, {
        method: 'DELETE',
      });
      fetchData();
    } catch (error) {
      console.error('Failed to delete policy:', error);
    }
  }

  async function resetDemo() {
    if (!confirm('Reset all data for this wallet? This will delete all transactions, policies, and analytics.')) return;
    try {
      const res = await fetch(`${GATEWAY_URL}/api/reset/${wallet}`, {
        method: 'DELETE',
      });
      if (res.ok) {
        const data = await res.json();
        alert(`Reset complete!\n\nDeleted:\n- ${data.deleted.transactions} transactions\n- ${data.deleted.policies} policies\n- ${data.deleted.aggregates} aggregates\n- ${data.deleted.denials} denials`);
        fetchData();
      } else {
        alert('Failed to reset demo');
      }
    } catch (error) {
      console.error('Failed to reset demo:', error);
      alert('Failed to reset demo');
    }
  }

  return (
    <div className="min-h-screen p-6 md:p-10">
      {/* Header */}
      <header className="mb-10">
        <div className="flex items-center gap-3 mb-2">
          <div className="w-3 h-3 rounded-full bg-[var(--accent)] pulse"></div>
          <h1 className="text-2xl font-bold tracking-tight">x402 Budget Gateway</h1>
        </div>
        <p className="text-[var(--text-secondary)] text-sm">
          Autonomous API payments with budget controls
        </p>
      </header>

      {/* Wallet & Gateway URL */}
      <section className="mb-8 p-5 rounded-xl bg-[var(--bg-card)] border border-[var(--border)]">
        <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
          <div>
            <p className="text-xs text-[var(--text-secondary)] uppercase tracking-wider mb-1">
              Smart Account
            </p>
            <p className="font-mono text-sm text-[var(--accent)]">{wallet}</p>
          </div>
          <div className="flex-1 md:max-w-md">
            <p className="text-xs text-[var(--text-secondary)] uppercase tracking-wider mb-1">
              Gateway Endpoint
            </p>
            <div className="flex items-center gap-2">
              <code className="flex-1 px-3 py-2 rounded-lg bg-[var(--bg-secondary)] text-xs truncate">
                {gatewayEndpoint}
              </code>
              <button
                onClick={copyEndpoint}
                className="px-3 py-2 rounded-lg bg-[var(--accent)] text-black text-xs font-medium hover:opacity-90 transition-opacity"
              >
                {copied ? '✓ Copied' : 'Copy'}
              </button>
            </div>
          </div>
        </div>
      </section>

      {/* Spend Analytics */}
      <section className="mb-8">
        <h2 className="text-lg font-semibold mb-4 flex items-center gap-2">
          <span className="text-[var(--accent)]">◈</span> Spend Analytics
        </h2>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
          <SpendCard label="Today" amount={spend.today} />
          <SpendCard label="This Week" amount={spend.week} />
          <SpendCard label="This Month" amount={spend.month} />
          <SpendCard label="All Time" amount={spend.total} accent />
        </div>
      </section>

      {/* Budget Policies */}
      <section className="mb-8">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-lg font-semibold flex items-center gap-2">
            <span className="text-[var(--warning)]">◈</span> Budget Policies
          </h2>
          <button
            onClick={openAddPolicyModal}
            className="text-xs px-3 py-1.5 rounded-lg border border-[var(--border)] hover:border-[var(--accent)] transition-colors"
          >
            + Add Policy
          </button>
        </div>
        <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border)] overflow-hidden">
          {policies.length === 0 ? (
            <div className="p-8 text-center text-[var(--text-secondary)] text-sm">
              No policies configured. Add a policy to set spending limits.
            </div>
          ) : (
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-[var(--border)] text-[var(--text-secondary)]">
                  <th className="text-left p-4 font-medium">Scope</th>
                  <th className="text-left p-4 font-medium w-48">Daily Spend</th>
                  <th className="text-left p-4 font-medium w-48">Monthly Spend</th>
                  <th className="text-left p-4 font-medium">Action</th>
                  <th className="text-left p-4 font-medium"></th>
                </tr>
              </thead>
              <tbody>
                {policies.map((policy) => {
                  const domain = policy.scope.domain || '*';
                  // For catch_all policies, sum all domains
                  let spend: PolicySpend;
                  if (policy.scope.type === 'catch_all' || !policy.scope.domain) {
                    const allSpend = Object.values(domainSpend);
                    spend = {
                      daily: allSpend.reduce((sum, s) => sum + s.daily, 0),
                      monthly: allSpend.reduce((sum, s) => sum + s.monthly, 0),
                    };
                  } else {
                    spend = domainSpend[domain] || { daily: 0, monthly: 0 };
                  }

                  const dailyLimit = policy.limits.daily_usd;
                  const monthlyLimit = policy.limits.monthly_usd;

                  const dailyExceeded = dailyLimit && spend.daily >= dailyLimit;
                  const monthlyExceeded = monthlyLimit && spend.monthly >= monthlyLimit;
                  const dailyPercent = dailyLimit ? Math.min(100, (spend.daily / dailyLimit) * 100) : 0;
                  const monthlyPercent = monthlyLimit ? Math.min(100, (spend.monthly / monthlyLimit) * 100) : 0;

                  return (
                    <tr key={policy.id} className="border-b border-[var(--border)] last:border-0">
                      <td className="p-4 font-mono text-xs">
                        {policy.scope.type === 'domain' ? policy.scope.domain : 'All APIs'}
                      </td>
                      <td className="p-4">
                        {dailyLimit ? (
                          <div className="space-y-1">
                            <div className="flex items-center justify-between text-xs">
                              <span>{formatUSD(spend.daily)} / {formatUSD(dailyLimit)}</span>
                              {dailyExceeded && (
                                <span className="text-red-400 font-medium">EXCEEDED</span>
                              )}
                            </div>
                            <div className="w-full h-1.5 bg-[var(--bg-secondary)] rounded-full overflow-hidden">
                              <div
                                className={`h-full transition-all ${dailyExceeded ? 'bg-red-500' : dailyPercent > 80 ? 'bg-yellow-500' : 'bg-[var(--success)]'}`}
                                style={{ width: `${dailyPercent}%` }}
                              />
                            </div>
                          </div>
                        ) : '—'}
                      </td>
                      <td className="p-4">
                        {monthlyLimit ? (
                          <div className="space-y-1">
                            <div className="flex items-center justify-between text-xs">
                              <span>{formatUSD(spend.monthly)} / {formatUSD(monthlyLimit)}</span>
                              {monthlyExceeded && (
                                <span className="text-red-400 font-medium">EXCEEDED</span>
                              )}
                            </div>
                            <div className="w-full h-1.5 bg-[var(--bg-secondary)] rounded-full overflow-hidden">
                              <div
                                className={`h-full transition-all ${monthlyExceeded ? 'bg-red-500' : monthlyPercent > 80 ? 'bg-yellow-500' : 'bg-[var(--success)]'}`}
                                style={{ width: `${monthlyPercent}%` }}
                              />
                            </div>
                          </div>
                        ) : '—'}
                      </td>
                      <td className="p-4">
                        <span className={`px-2 py-1 rounded text-xs ${policy.action === 'block'
                          ? 'bg-red-500/20 text-red-400'
                          : 'bg-yellow-500/20 text-yellow-400'
                          }`}>
                          {policy.action}
                        </span>
                      </td>
                      <td className="p-4 flex gap-2">
                        <button
                          onClick={() => openEditPolicyModal(policy)}
                          className="text-xs text-[var(--accent)] hover:text-[var(--accent-hover)]"
                        >
                          Edit
                        </button>
                        <button
                          onClick={() => deletePolicy(policy.id)}
                          className="text-xs text-red-400 hover:text-red-300"
                        >
                          Delete
                        </button>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </div>
      </section>

      {/* Recent Transactions */}
      <section>
        <h2 className="text-lg font-semibold mb-4 flex items-center gap-2">
          <span className="text-[var(--success)]">◈</span> Recent Transactions
        </h2>
        <div className="rounded-xl bg-[var(--bg-card)] border border-[var(--border)] overflow-hidden">
          {loading ? (
            <div className="p-8 text-center text-[var(--text-secondary)] text-sm">
              Loading...
            </div>
          ) : transactions.length === 0 ? (
            <div className="p-8 text-center text-[var(--text-secondary)] text-sm">
              No transactions yet. Use the gateway to make your first x402 payment!
            </div>
          ) : (
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-[var(--border)] text-[var(--text-secondary)]">
                  <th className="text-left p-4 font-medium">API</th>
                  <th className="text-left p-4 font-medium">Endpoint</th>
                  <th className="text-left p-4 font-medium">Amount</th>
                  <th className="text-left p-4 font-medium">Tx Hash</th>
                  <th className="text-left p-4 font-medium">Time</th>
                </tr>
              </thead>
              <tbody>
                {transactions.map((tx) => (
                  <tr key={tx.id} className="border-b border-[var(--border)] last:border-0 hover:bg-[var(--bg-secondary)] transition-colors">
                    <td className="p-4 font-mono text-xs text-[var(--accent)]">{tx.api_domain}</td>
                    <td className="p-4 font-mono text-xs truncate max-w-[150px]">{tx.endpoint}</td>
                    <td className="p-4 font-medium">{formatUSD(tx.cost_usd)}</td>
                    <td className="p-4 font-mono text-xs text-[var(--text-secondary)]">
                      {truncateHash(tx.tx_hash)}
                    </td>
                    <td className="p-4 text-[var(--text-secondary)]">{timeAgo(tx.timestamp)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      </section>

      {/* Demo Instructions */}
      <section className="mt-10 p-5 rounded-xl bg-[var(--bg-secondary)] border border-[var(--border)]">
        <div className="flex items-center justify-between mb-3">
          <h3 className="text-sm font-semibold text-[var(--accent)]">🚀 Quick Demo</h3>
          <button
            onClick={resetDemo}
            className="text-xs px-3 py-1.5 rounded-lg border border-red-500/50 text-red-400 hover:bg-red-500/10 transition-colors"
          >
            🔄 Reset Demo
          </button>
        </div>
        <p className="text-xs text-[var(--text-secondary)] mb-3">
          Test the gateway with our mock x402 APIs:
        </p>
        <div className="space-y-2">
          <code className="block p-2 rounded-lg bg-[var(--bg-primary)] text-xs font-mono overflow-x-auto">
            curl &quot;{gatewayEndpoint}localhost:4020/weather/current&quot;  # $0.02
          </code>
          <code className="block p-2 rounded-lg bg-[var(--bg-primary)] text-xs font-mono overflow-x-auto">
            curl &quot;{gatewayEndpoint}localhost:4020/ai/analyze&quot;  # $0.15
          </code>
        </div>
      </section>

      {/* Policy Modal */}
      {showPolicyModal && (
        <div className="fixed inset-0 bg-black/70 flex items-center justify-center z-50">
          <div className="bg-[var(--bg-card)] border border-[var(--border)] rounded-xl p-6 w-full max-w-md mx-4">
            <h3 className="text-lg font-semibold mb-4">
              {editingPolicyId ? 'Edit Budget Policy' : 'Add Budget Policy'}
            </h3>

            <div className="space-y-4">
              <div>
                <label className="block text-xs text-[var(--text-secondary)] mb-1">
                  API Domain (leave empty for all APIs)
                </label>
                <input
                  type="text"
                  value={policyDomain}
                  onChange={(e) => setPolicyDomain(e.target.value)}
                  placeholder="e.g., api.example.com"
                  className="w-full px-3 py-2 rounded-lg bg-[var(--bg-secondary)] border border-[var(--border)] text-sm focus:border-[var(--accent)] outline-none"
                />
              </div>

              <div className="grid grid-cols-2 gap-4">
                <div>
                  <label className="block text-xs text-[var(--text-secondary)] mb-1">
                    Daily Limit ($)
                  </label>
                  <input
                    type="number"
                    value={policyDailyLimit}
                    onChange={(e) => setPolicyDailyLimit(e.target.value)}
                    placeholder="e.g., 5.00"
                    className="w-full px-3 py-2 rounded-lg bg-[var(--bg-secondary)] border border-[var(--border)] text-sm focus:border-[var(--accent)] outline-none"
                  />
                </div>
                <div>
                  <label className="block text-xs text-[var(--text-secondary)] mb-1">
                    Monthly Limit ($)
                  </label>
                  <input
                    type="number"
                    value={policyMonthlyLimit}
                    onChange={(e) => setPolicyMonthlyLimit(e.target.value)}
                    placeholder="e.g., 100.00"
                    className="w-full px-3 py-2 rounded-lg bg-[var(--bg-secondary)] border border-[var(--border)] text-sm focus:border-[var(--accent)] outline-none"
                  />
                </div>
              </div>

              <div>
                <label className="block text-xs text-[var(--text-secondary)] mb-1">
                  When limit is reached
                </label>
                <select
                  value={policyAction}
                  onChange={(e) => setPolicyAction(e.target.value)}
                  className="w-full px-3 py-2 rounded-lg bg-[var(--bg-secondary)] border border-[var(--border)] text-sm focus:border-[var(--accent)] outline-none"
                >
                  <option value="block">Block payments</option>
                  <option value="warn">Warn only</option>
                </select>
              </div>
            </div>

            <div className="flex gap-3 mt-6">
              <button
                onClick={() => setShowPolicyModal(false)}
                className="flex-1 px-4 py-2 rounded-lg border border-[var(--border)] text-sm hover:bg-[var(--bg-secondary)] transition-colors"
              >
                Cancel
              </button>
              <button
                onClick={savePolicy}
                disabled={savingPolicy}
                className="flex-1 px-4 py-2 rounded-lg bg-[var(--accent)] text-black text-sm font-medium hover:opacity-90 transition-opacity disabled:opacity-50"
              >
                {savingPolicy ? 'Saving...' : (editingPolicyId ? 'Update Policy' : 'Create Policy')}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function SpendCard({ label, amount, accent = false }: { label: string; amount: number; accent?: boolean }) {
  return (
    <div className={`p-5 rounded-xl border ${accent
      ? 'bg-[var(--accent)]/10 border-[var(--accent)]/30'
      : 'bg-[var(--bg-card)] border-[var(--border)]'
      }`}>
      <p className="text-xs text-[var(--text-secondary)] uppercase tracking-wider mb-2">{label}</p>
      <p className={`text-2xl font-bold ${accent ? 'text-[var(--accent)] glow-text' : ''}`}>
        ${amount.toFixed(2)}
      </p>
    </div>
  );
}
