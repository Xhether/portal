/**
 * CDP Sidecar Service for x402 Gateway
 * 
 * This service wraps the Coinbase SDK to handle wallet operations
 * and payment execution for x402 APIs.
 * 
 * In mock mode (no CDP credentials), it simulates all operations
 * for local development and testing.
 * 
 * References:
 * - Smart Accounts: https://docs.cdp.coinbase.com/server-wallets/v2/evm-features/smart-accounts
 * - Spend Permissions: https://docs.cdp.coinbase.com/server-wallets/v2/evm-features/spend-permissions
 */

import express, { Request, Response } from 'express';
import dotenv from 'dotenv';
import crypto from 'crypto';
import path from 'path';

// Load .env from project root (parent directory)
dotenv.config({ path: path.resolve(__dirname, '../../.env') });
// Also try local .env as fallback
dotenv.config();

const app = express();
app.use(express.json());

// Check if CDP is configured
const CDP_API_KEY_NAME = process.env.CDP_API_KEY_NAME || '';
const CDP_API_KEY_PRIVATE_KEY = process.env.CDP_API_KEY_PRIVATE_KEY || '';
const coinbaseConfigured = !!(CDP_API_KEY_NAME && CDP_API_KEY_PRIVATE_KEY);

if (coinbaseConfigured) {
  console.log('CDP credentials found - live mode enabled');
  // Note: Full CDP SDK integration would go here
  // For hackathon, we're using mock mode primarily
} else {
  console.log('CDP credentials not found - running in MOCK mode');
}

// The gateway's spender address (mock)
let gatewaySpenderAddress: string = '0xGATEWAY_' + crypto.randomBytes(18).toString('hex');

// USDC contract addresses by network
const USDC_ADDRESSES: Record<string, string> = {
  'base': '0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913',
  'base-mainnet': '0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913',
  'base-sepolia': '0x036CbD53842c5426634e7929541eC2318f3dCF7e',
  'ethereum': '0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48',
  'ethereum-mainnet': '0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48',
};

// Spend Permission Manager contract (same on all supported networks)
const SPEND_PERMISSION_MANAGER = '0xf85210B21cC50302F477BA56686d2019dC9b67Ad';

// Mock storage for permissions (in-memory for testing)
const mockPermissions: Map<string, { allowance: number; granted: boolean }> = new Map();

// Health check
app.get('/health', async (req: Request, res: Response) => {
  res.json({
    status: 'ok',
    cdp_configured: coinbaseConfigured,
    mode: coinbaseConfigured ? 'live' : 'mock',
    gateway_spender: gatewaySpenderAddress,
    spend_permission_manager: SPEND_PERMISSION_MANAGER
  });
});

// Initialize or get the gateway's spender account
app.post('/init-gateway', async (req: Request, res: Response) => {
  try {
    // In mock mode, just return a generated address
    res.json({
      success: true,
      gateway_address: gatewaySpenderAddress,
      mode: coinbaseConfigured ? 'live' : 'mock'
    });
  } catch (error: any) {
    console.error('Error initializing gateway:', error);
    res.status(500).json({ error: error.message });
  }
});

// Get the gateway's spender address (for users to grant permissions to)
app.get('/gateway-address', (req: Request, res: Response) => {
  res.json({
    gateway_address: gatewaySpenderAddress,
    spend_permission_manager: SPEND_PERMISSION_MANAGER
  });
});

// Get wallet/smart account balance
app.get('/balance/:smartAccountAddress', async (req: Request, res: Response) => {
  try {
    const { smartAccountAddress } = req.params;
    const network = (req.query.network as string) || 'base-sepolia';

    // Mock mode - return simulated balance
    res.json({
      address: smartAccountAddress,
      network,
      balance_usdc: 100.0,
      balance_raw: '100000000',
      is_smart_account: true,
      mode: 'mock'
    });
  } catch (error: any) {
    console.error('Error getting balance:', error);
    res.status(500).json({ error: error.message });
  }
});

// Check if user has granted spend permission to the gateway
app.get('/permission/:smartAccountAddress', async (req: Request, res: Response) => {
  try {
    const { smartAccountAddress } = req.params;
    const network = (req.query.network as string) || 'base-sepolia';

    // Check mock permissions or default to granted
    const perm = mockPermissions.get(smartAccountAddress.toLowerCase());
    const hasPermission = perm?.granted ?? true; // Default to granted in mock mode
    const allowance = perm?.allowance ?? 1000;

    res.json({
      smart_account: smartAccountAddress,
      spender: gatewaySpenderAddress,
      has_permission: hasPermission,
      allowance_usdc: allowance,
      allowance_raw: (allowance * 1_000_000).toString(),
      token: USDC_ADDRESSES[network] || USDC_ADDRESSES['base-sepolia'],
      network,
      mode: 'mock'
    });
  } catch (error: any) {
    console.error('Error checking permission:', error);
    res.status(500).json({ error: error.message });
  }
});

// Mock: Grant spend permission (for testing)
app.post('/grant-permission', async (req: Request, res: Response) => {
  try {
    const { smart_account, allowance_usdc = 1000 } = req.body;
    
    mockPermissions.set(smart_account.toLowerCase(), {
      allowance: allowance_usdc,
      granted: true
    });

    res.json({
      success: true,
      smart_account,
      allowance_usdc,
      message: 'Mock permission granted'
    });
  } catch (error: any) {
    console.error('Error granting permission:', error);
    res.status(500).json({ error: error.message });
  }
});

// Execute x402 payment using spend permission
app.post('/pay', async (req: Request, res: Response) => {
  try {
    const {
      smart_account,
      to_wallet,
      amount_raw,
      network = 'base-sepolia'
    } = req.body;

    console.log(`Processing x402 payment: ${smart_account} -> ${to_wallet}, amount: ${amount_raw}`);

    // Generate mock payment result
    const mockTxHash = `0x${crypto.randomBytes(32).toString('hex')}`;
    const mockSignature = `0x${crypto.randomBytes(65).toString('hex')}`;
    const nonce = crypto.randomBytes(32).toString('hex');
    const now = Math.floor(Date.now() / 1000);

    // Build x402 payment proof structure
    const paymentProof = {
      x402Version: 1,
      scheme: 'exact',
      network: network,
      payload: {
        signature: mockSignature,
        authorization: {
          from: smart_account,
          to: to_wallet,
          value: amount_raw,
          validAfter: now - 60,
          validBefore: now + 3600,
          nonce: nonce
        }
      }
    };

    res.json({
      success: true,
      tx_hash: mockTxHash,
      signature: mockSignature,
      nonce: nonce,
      payment_header: Buffer.from(JSON.stringify(paymentProof)).toString('base64'),
      from: smart_account,
      to: to_wallet,
      amount: amount_raw,
      network,
      mode: 'mock'
    });

  } catch (error: any) {
    console.error('Error executing payment:', error);
    res.status(500).json({ error: error.message });
  }
});

// Create a spend permission request for the user to sign
app.post('/create-permission-request', async (req: Request, res: Response) => {
  try {
    const {
      smart_account,
      allowance_usdc = 100,
      period_seconds = 86400,
      network = 'base-sepolia'
    } = req.body;

    const now = Math.floor(Date.now() / 1000);
    const allowanceRaw = Math.floor(allowance_usdc * 1_000_000).toString();

    const permissionRequest = {
      spender: gatewaySpenderAddress,
      token: USDC_ADDRESSES[network] || USDC_ADDRESSES['base-sepolia'],
      allowance: allowanceRaw,
      period: period_seconds,
      start: now,
      end: now + (365 * 24 * 60 * 60),
      salt: `0x${crypto.randomBytes(32).toString('hex')}`,
      extraData: '0x'
    };

    res.json({
      permission_request: permissionRequest,
      spend_permission_manager: SPEND_PERMISSION_MANAGER,
      network,
      instructions: 'User must call approveSpendPermission() on their smart account with this data'
    });

  } catch (error: any) {
    console.error('Error creating permission request:', error);
    res.status(500).json({ error: error.message });
  }
});

const PORT = process.env.CDP_SIDECAR_PORT || 3001;

app.listen(PORT, () => {
  console.log('');
  console.log('========================================');
  console.log(`  CDP Sidecar running on port ${PORT}`);
  console.log('========================================');
  console.log(`Mode: ${coinbaseConfigured ? 'LIVE' : 'MOCK'}`);
  console.log(`Gateway Address: ${gatewaySpenderAddress}`);
  console.log('');
  console.log('Endpoints:');
  console.log('  GET  /health              - Health check');
  console.log('  POST /init-gateway        - Initialize gateway');
  console.log('  GET  /gateway-address     - Get gateway address');
  console.log('  GET  /balance/:addr       - Get balance');
  console.log('  GET  /permission/:addr    - Check permission');
  console.log('  POST /grant-permission    - Grant mock permission');
  console.log('  POST /pay                 - Execute payment');
  console.log('  POST /create-permission-request');
  console.log('');
});
