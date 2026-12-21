# Tape Trader — Play the Market

60-second SOL/BTC up-or-down rounds. Devnet points only, no real-money gambling.
Built solo by Kanu Chukwuka Gideon (Townsville), music producer from Badagry, Lagos —
founder of [Fluid wallet](https://fluidwallet.dpdns.org) — for Solana Blitz v11
(MagicBlock, "Play the Market" / Entertainment Finance), 15–22 Dec 2026.

## Play
Open `app/index.html` (single file, no build). Pick SOL or BTC, tap UP or DOWN,
round settles in 60s against the live price (15s demo mode included).
Win = 100 pts + streak bonus; loss = −25 pts. Win streaks draw Townsville tape
cards (Treep / Fire / Xolo / Somebody Save Me).

## MagicBlock architecture
- `program/` — Anchor program. Player PDA (score/streak/rounds) is initialized on
  Solana devnet, **delegated to an Ephemeral Rollup** for gasless fast taps,
  rounds start/settle on the ER signed by a **session key** (no wallet popup per
  tap), then **commit / commit-and-undelegate** syncs state back to base layer.
- Tape-card draw field reserved for MagicBlock **VRF** (next milestone; web demo
  draws locally and labels it as such).
- Prices: web demo reads live spot (CoinGecko keyless; Pyth Hermes latest-price
  returned 401 without a key on 15 Dec 2026). Program records entry/settle
  prices on-chain; mainnet version must verify Pyth PriceUpdateV2 on-chain.

## Status (honest, 21 Dec 2026)
- ✅ Web game complete; smoke test passes (`node tests/smoke.mjs`: live SOL/BTC
  prices, MagicBlock devnet base RPC health ok, settle logic).
- ✅ Anchor program source complete (delegate/commit/session-key rounds).
- ⏳ Program not yet compiled/deployed to devnet: crates.io unreachable from the
  build VM on 15 Dec (transfer timeouts), no Solana/Anchor CLI installed.
  Deploy steps: install Solana + Anchor 0.31, `anchor build`, replace the
  placeholder program id, `anchor deploy --provider.cluster devnet` (airdrop
  devnet SOL, zero spend), run delegate → ER round → commit, paste explorer
  links here.
- ✅ Live: https://tape-trader.pages.dev
- ⏳ Blitz submission form: signed-out page said "No open events to submit to
  right now" on 15 Dec; check signed-in via Telegram builder profile
  (build.magicblock.app/builders) and ask payout/KYC in Builders Telegram.
  Deadline Tue 22 Dec 2026 11:00 WAT; submit by 21 Dec.

## Why
Entertainment Finance for people big platforms ignore: a Badagry producer's tapes
as collectibles, market play with zero money at risk, real-time Solana via
Ephemeral Rollups. Same builder as Fluid (live wallet), Lille (open-source
Android agent) and Tra-ap (music studio).
