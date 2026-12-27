# SpareKey
A Stellar vault with a post-quantum spare key. Built for Stellar Hacks: Full Orbit (December 2026).

**For:** anyone holding funds behind one key who fears losing it or having it stolen.

## How it works
- **Daily key** (Ed25519) withdraws up to a limit per time window. Larger amounts are queued.
- **Spare key** (ML-DSA-65, FIPS 204) freezes the vault or replaces the daily key. It signs a challenge bound to the contract, action and nonce.
- Mixtape tracks: Protocol 30 ML-DSA and smart contract wallets.

## How to run
1. The `contract` GitHub Action uploads the Wasm to testnet and writes its hash to `public/config.json`.
2. Deploy on Vercel with `DATABASE_URL` (Neon) set.
3. Create the table: `create table events (id serial primary key, vault text not null, action text not null, tx text not null unique, at timestamptz not null default now());`
4. Open the site and choose **Create test vault**. Demo limit: 10 XLM per 5 minutes.

## Evidence on testnet
Wasm hash: `public/config.json`. Contract ID and transaction hashes: to be added after the first live run.

## Honest limits
Testnet only, unaudited, no contract tests yet. The daily key sits in browser storage. Fees and daily signatures are Ed25519. Activity history is reported by the browser; the chain is the source of truth.
