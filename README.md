<div align="center">
  <img src="public/logo.svg" width="76" height="76" alt="SpareKey logo">
  <h1>SpareKey</h1>
  <p>A Stellar vault with a post-quantum spare key for recovery.</p>
  <p><a href="https://sparekey-lac.vercel.app"><strong>Open the live testnet demo →</strong></a></p>
</div>

> **Testnet demo only. Do not use real funds.** SpareKey is experimental, unaudited software.

SpareKey separates everyday access from emergency recovery. A daily Stellar key can make withdrawals within a limit; an offline ML-DSA-65 spare key can freeze the vault or authorize a new daily key if the original is lost or compromised.

## How it works

- **Daily key:** Withdraws up to the configured limit in each time window. The default demo limit is 10 XLM per five minutes.
- **Delayed withdrawals:** A withdrawal above the remaining limit is queued and can be released after the five-minute delay.
- **Offline spare:** A NIST FIPS 204 ML-DSA-65 key can freeze the vault or replace its daily key. Its signature is bound to the requested action, vault, new owner (when recovering), and a one-time nonce.

The contract is in [`contract/src/lib.rs`](contract/src/lib.rs). The web app is in [`public/index.html`](public/index.html).

## Try the demo

1. Open the [SpareKey testnet app](https://sparekey-lac.vercel.app).
2. Choose **Create test vault**. The app creates a testnet account, requests test XLM from Stellar Friendbot, and deploys a vault.
3. **Write down the spare key and store it offline.** It is shown when the vault is created; never share it.
4. Use the daily key to deposit or withdraw test XLM. Use the spare key only to freeze or recover the vault.

Vault creation requires the contract workflow to have uploaded the Wasm and recorded its hash in [`public/config.json`](public/config.json).

## Deploy your own

1. Deploy the repository on Vercel.
2. To enable the activity-history endpoint, set `DATABASE_URL` to a Neon database and create its table:

   ```sql
   create table events (
     id serial primary key,
     vault text not null,
     action text not null,
     tx text not null unique,
     at timestamptz not null default now()
   );
   ```

3. Push a change under `contract/` or `.github/workflows/contract.yml`, or manually run the **contract** GitHub Action. It builds and uploads the contract to Stellar testnet, then records the Wasm hash in `public/config.json`.
4. Open your deployment and create a test vault.

The activity feed is best-effort browser-reported history, not an authoritative audit log. Verify transactions on the Stellar network.

## Security and limitations

- **Testnet only; unaudited.** Do not use real assets or rely on this project for custody.
- The daily Ed25519 secret is stored in browser `localStorage`. Anyone with access to that browser profile may be able to use it.
- The ML-DSA-65 spare protects the vault's recovery actions; Stellar transaction fees and ordinary account signatures still use Ed25519. This does **not** make Stellar or the vault quantum-proof.
- Back up the spare key offline. If it is lost, it cannot be recreated.
- The contract currently has no automated test suite.

## Project

Built for Stellar Hacks: Full Orbit (December 2026). The repository's GitHub Homepage links to the [live demo](https://sparekey-lac.vercel.app).
