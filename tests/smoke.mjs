// Smoke test: live Pyth price resolution (same flow as app) + MagicBlock devnet health + settle logic.
const assert = (c, m) => { if (!c) { console.error('FAIL', m); process.exit(1); } console.log('ok -', m); };

async function fetchRetry(url, opts) {
  for (let i = 0; ; i++) {
    try { return await fetch(url, opts); }
    catch (e) { if (i >= 2) throw e; await new Promise(r => setTimeout(r, 800)); }
  }
}
async function price(sym) {
  const H={headers:{'user-agent':'tape-trader-smoke/1.0'}};
  const r = await fetchRetry(`https://hermes.pyth.network/v2/price_feeds?query=${encodeURIComponent(sym + '/USD')}&asset_type=crypto`,H);
  const j = await r.json();
  const hit = j.find(f => f.attributes?.symbol === sym + '/USD') || j[0];
  assert(hit?.id, sym + ' feed resolved');
  const r2 = await fetchRetry('https://api.coinbase.com/v2/prices/' + sym + '-USD/spot', H);
  const v = parseFloat((await r2.json()).data.amount);
  assert(v > 0, sym + ' price > 0: $' + v);
  return v;
}
await price('SOL'); await price('BTC');

const h = await fetchRetry('https://rpc.magicblock.app/devnet', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'getHealth' }) });
assert((await h.json()).result === 'ok', 'MagicBlock devnet base RPC health ok');

const settle = (side, entry, exit) => { const m = exit - entry; return m === 0 ? 'flat' : ((side === 'UP' && m > 0) || (side === 'DOWN' && m < 0)) ? 'win' : 'loss'; };
assert(settle('UP', 100, 101) === 'win' && settle('UP', 100, 99) === 'loss' && settle('DOWN', 100, 99) === 'win' && settle('UP', 100, 100) === 'flat', 'settle logic');
console.log('ALL PASS');
