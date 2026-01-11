/**
 * Mock x402 API Server - Multi-Service Simulator
 * 
 * Simulates multiple x402-enabled API services:
 * - WeatherAPI ($0.02/request) - Weather data
 * - DataVault ($0.05/request) - Generic data API  
 * - AIInsights ($0.15/request) - Premium AI analytics
 * - SearchAPI ($0.03/request) - Web search results
 */

const path = require('path');
require('dotenv').config({ path: path.resolve(__dirname, '../.env') });

const express = require('express');
const crypto = require('crypto');

const app = express();
app.use(express.json());

const PORT = process.env.TEST_SERVER_PORT || 4020;

// Different "services" with their own pricing
const SERVICES = {
  // WeatherAPI - cheap, high volume
  weather: {
    name: 'WeatherAPI',
    recipient: '0x1111111111111111111111111111111111111111',
    endpoints: {
      '/weather/current': { price: 20000, desc: 'Current weather' },      // $0.02
      '/weather/forecast': { price: 30000, desc: '7-day forecast' },      // $0.03
      '/weather/historical': { price: 50000, desc: 'Historical data' },   // $0.05
    }
  },
  // DataVault - medium tier
  data: {
    name: 'DataVault API',
    recipient: '0x2222222222222222222222222222222222222222',
    endpoints: {
      '/data/query': { price: 50000, desc: 'Data query' },                // $0.05
      '/data/export': { price: 100000, desc: 'Data export' },             // $0.10
      '/data/stream': { price: 80000, desc: 'Real-time stream' },         // $0.08
    }
  },
  // AIInsights - premium, expensive
  ai: {
    name: 'AIInsights Pro',
    recipient: '0x3333333333333333333333333333333333333333',
    endpoints: {
      '/ai/analyze': { price: 150000, desc: 'AI analysis' },              // $0.15
      '/ai/summarize': { price: 100000, desc: 'Text summarization' },     // $0.10
      '/ai/generate': { price: 200000, desc: 'Content generation' },      // $0.20
    }
  },
  // SearchAPI - utility
  search: {
    name: 'SearchAPI',
    recipient: '0x4444444444444444444444444444444444444444',
    endpoints: {
      '/search/web': { price: 30000, desc: 'Web search' },                // $0.03
      '/search/images': { price: 40000, desc: 'Image search' },           // $0.04
      '/search/news': { price: 25000, desc: 'News search' },              // $0.025
    }
  }
};

// Build flat endpoint map
const ENDPOINTS = {};
Object.entries(SERVICES).forEach(([serviceKey, service]) => {
  Object.entries(service.endpoints).forEach(([path, info]) => {
    ENDPOINTS[path] = {
      ...info,
      service: serviceKey,
      serviceName: service.name,
      recipient: service.recipient
    };
  });
});

const usedNonces = new Set();

function x402Middleware(req, res, next) {
  const paymentHeader = req.headers['x-payment'];
  const endpoint = ENDPOINTS[req.path];
  
  if (!endpoint) {
    return next(); // Not a paid endpoint
  }

  const { price, recipient, serviceName } = endpoint;

  if (!paymentHeader) {
    const paymentRequired = {
      x402Version: 1,
      scheme: 'exact',
      network: 'base-sepolia',
      maxAmountRequired: price.toString(),
      asset: '0x036CbD53842c5426634e7929541eC2318f3dCF7e',
      payTo: recipient,
      extra: {
        description: `${serviceName}: ${endpoint.desc}`,
        name: serviceName
      }
    };

    const encoded = Buffer.from(JSON.stringify(paymentRequired)).toString('base64');
    
    return res.status(402)
      .set('X-PAYMENT-REQUIRED', encoded)
      .json({
        error: 'payment_required',
        service: serviceName,
        endpoint: req.path,
        price_usdc: price / 1_000_000,
        price_raw: price.toString()
      });
  }

  try {
    const decoded = JSON.parse(Buffer.from(paymentHeader, 'base64').toString());
    const nonce = decoded.payload?.authorization?.nonce;
    
    if (nonce && usedNonces.has(nonce)) {
      return res.status(400).json({ error: 'replay_attack' });
    }
    
    if (!decoded.payload) {
      return res.status(400).json({ error: 'invalid_payment' });
    }

    if (nonce) usedNonces.add(nonce);
    
    req.paymentInfo = {
      from: decoded.payload.authorization?.from,
      amount: decoded.payload.authorization?.value,
      service: serviceName,
      verified: true
    };
    
    next();
  } catch (error) {
    res.status(400).json({ error: 'invalid_payment', details: error.message });
  }
}

app.use(x402Middleware);

// Health & Info
app.get('/health', (req, res) => res.json({ status: 'ok', services: Object.keys(SERVICES).length }));

app.get('/info', (req, res) => {
  const services = {};
  Object.entries(SERVICES).forEach(([key, service]) => {
    services[key] = {
      name: service.name,
      endpoints: Object.entries(service.endpoints).map(([path, info]) => ({
        path,
        price: `$${(info.price / 1_000_000).toFixed(2)}`,
        description: info.desc
      }))
    };
  });
  res.json({ services });
});

// ===== WEATHER API =====
app.get('/weather/current', (req, res) => {
  const cities = ['New York', 'London', 'Tokyo', 'Sydney', 'Paris'];
  res.json({
    success: true,
    service: 'WeatherAPI',
    data: {
      city: cities[Math.floor(Math.random() * cities.length)],
      temperature: Math.round(50 + Math.random() * 40),
      unit: 'F',
      conditions: ['Sunny', 'Cloudy', 'Rainy', 'Windy'][Math.floor(Math.random() * 4)],
      humidity: Math.round(30 + Math.random() * 50) + '%',
      timestamp: new Date().toISOString()
    },
    payment: req.paymentInfo
  });
});

app.get('/weather/forecast', (req, res) => {
  const forecast = [];
  for (let i = 0; i < 7; i++) {
    const date = new Date();
    date.setDate(date.getDate() + i);
    forecast.push({
      date: date.toISOString().split('T')[0],
      high: Math.round(60 + Math.random() * 30),
      low: Math.round(40 + Math.random() * 20),
      conditions: ['Sunny', 'Cloudy', 'Rainy'][Math.floor(Math.random() * 3)]
    });
  }
  res.json({ success: true, service: 'WeatherAPI', forecast, payment: req.paymentInfo });
});

app.get('/weather/historical', (req, res) => {
  res.json({
    success: true,
    service: 'WeatherAPI',
    data: {
      period: 'Last 30 days',
      avgTemp: Math.round(55 + Math.random() * 15),
      rainfall: (Math.random() * 5).toFixed(2) + ' inches',
      sunnyDays: Math.round(15 + Math.random() * 10)
    },
    payment: req.paymentInfo
  });
});

// ===== DATA API =====
app.get('/data/query', (req, res) => {
  res.json({
    success: true,
    service: 'DataVault API',
    data: {
      records: Math.round(100 + Math.random() * 900),
      fields: ['id', 'name', 'value', 'timestamp'],
      sample: [
        { id: 1, name: 'Record A', value: Math.random().toFixed(4) },
        { id: 2, name: 'Record B', value: Math.random().toFixed(4) },
        { id: 3, name: 'Record C', value: Math.random().toFixed(4) }
      ]
    },
    payment: req.paymentInfo
  });
});

app.get('/data/export', (req, res) => {
  res.json({
    success: true,
    service: 'DataVault API',
    export: {
      format: 'JSON',
      size: Math.round(1000 + Math.random() * 9000) + ' KB',
      records: Math.round(10000 + Math.random() * 50000),
      downloadUrl: 'https://example.com/export/' + crypto.randomBytes(8).toString('hex')
    },
    payment: req.paymentInfo
  });
});

app.get('/data/stream', (req, res) => {
  res.json({
    success: true,
    service: 'DataVault API',
    stream: {
      status: 'active',
      eventsPerSecond: Math.round(10 + Math.random() * 90),
      latency: Math.round(5 + Math.random() * 20) + 'ms'
    },
    payment: req.paymentInfo
  });
});

// ===== AI API =====
app.get('/ai/analyze', (req, res) => {
  res.json({
    success: true,
    service: 'AIInsights Pro',
    analysis: {
      sentiment: ['positive', 'neutral', 'negative'][Math.floor(Math.random() * 3)],
      confidence: (0.7 + Math.random() * 0.29).toFixed(2),
      topics: ['technology', 'finance', 'health'].slice(0, 1 + Math.floor(Math.random() * 3)),
      entities: Math.round(5 + Math.random() * 15),
      processingTime: Math.round(100 + Math.random() * 400) + 'ms'
    },
    payment: req.paymentInfo
  });
});

app.get('/ai/summarize', (req, res) => {
  res.json({
    success: true,
    service: 'AIInsights Pro',
    summary: {
      original_length: Math.round(1000 + Math.random() * 4000),
      summary_length: Math.round(100 + Math.random() * 200),
      key_points: [
        'First key insight from the content',
        'Second important finding',
        'Third notable conclusion'
      ],
      compression_ratio: (0.1 + Math.random() * 0.15).toFixed(2)
    },
    payment: req.paymentInfo
  });
});

app.get('/ai/generate', (req, res) => {
  res.json({
    success: true,
    service: 'AIInsights Pro',
    generated: {
      content: 'AI-generated content based on your prompt...',
      tokens: Math.round(100 + Math.random() * 400),
      model: 'gpt-4-turbo',
      finishReason: 'complete'
    },
    payment: req.paymentInfo
  });
});

// ===== SEARCH API =====
app.get('/search/web', (req, res) => {
  res.json({
    success: true,
    service: 'SearchAPI',
    results: {
      total: Math.round(10000 + Math.random() * 90000),
      items: [
        { title: 'Result 1', url: 'https://example.com/1', snippet: 'First search result...' },
        { title: 'Result 2', url: 'https://example.com/2', snippet: 'Second search result...' },
        { title: 'Result 3', url: 'https://example.com/3', snippet: 'Third search result...' }
      ],
      searchTime: Math.round(50 + Math.random() * 150) + 'ms'
    },
    payment: req.paymentInfo
  });
});

app.get('/search/images', (req, res) => {
  res.json({
    success: true,
    service: 'SearchAPI',
    images: {
      total: Math.round(1000 + Math.random() * 9000),
      items: [
        { url: 'https://example.com/img1.jpg', width: 1920, height: 1080 },
        { url: 'https://example.com/img2.jpg', width: 1280, height: 720 },
        { url: 'https://example.com/img3.jpg', width: 800, height: 600 }
      ]
    },
    payment: req.paymentInfo
  });
});

app.get('/search/news', (req, res) => {
  res.json({
    success: true,
    service: 'SearchAPI',
    news: {
      articles: [
        { headline: 'Breaking News Story', source: 'TechNews', published: '2 hours ago' },
        { headline: 'Market Update', source: 'Finance Daily', published: '4 hours ago' },
        { headline: 'Science Discovery', source: 'ScienceToday', published: '6 hours ago' }
      ]
    },
    payment: req.paymentInfo
  });
});

app.listen(PORT, () => {
  console.log(`\n🚀 x402 Multi-Service API Server running on http://localhost:${PORT}\n`);
  console.log('Available Services:');
  console.log('─────────────────────────────────────────────────────────────');
  Object.entries(SERVICES).forEach(([key, service]) => {
    console.log(`\n📦 ${service.name}`);
    Object.entries(service.endpoints).forEach(([path, info]) => {
      console.log(`   ${path.padEnd(22)} $${(info.price / 1_000_000).toFixed(2).padStart(5)} - ${info.desc}`);
    });
  });
  console.log('\n─────────────────────────────────────────────────────────────');
  console.log('Free endpoints: GET /health, GET /info\n');
});
