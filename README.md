<div align="center">
  <img src="public/logo.svg" width="76" height="76" alt="SpareKey logo">
  <h1>SpareKey</h1>
  <p>A Stellar smart contract vault with a post-quantum spare key for emergency recovery.</p>
  <p><a href="https://sparekey-lac.vercel.app"><strong>Open the live testnet demo →</strong></a></p>
</div>

> ⚠️ **Testnet demo only.** SpareKey is experimental, unaudited software built for Stellar Hacks: Full Orbit. Do not use real funds.

## The problem

Self-custody wallets force an all-or-nothing trade-off:

- **Instant total loss on compromise:** a stolen hot-wallet key can be used to drain the entire balance before the owner can react.
- **No true key rotation:** re-importing a leaked seed phrase does not revoke the compromised key. It becomes a race to move funds to a new address.
- **Long-term cryptographic risk:** standard elliptic-curve keys such as Ed25519 remain potentially vulnerable to future quantum attacks.

SpareKey addresses this by separating everyday spending from emergency recovery inside a Stellar Soroban smart contract.

## How it works

SpareKey uses [`contract/src/lib.rs`](contract/src/lib.rs) to separate access into two roles:

1. **Rate-limited daily key:** an Ed25519 key handles routine withdrawals up to a configured limit in each rolling time window. The demo default is **10 XLM per 5 minutes**.
2. **Delayed withdrawal queue:** withdrawals above the remaining window limit are queued automatically and cannot be released until the **5-minute delay** passes, creating a circuit breaker and a window to react.
3. **Offline post-quantum spare key:** an NIST FIPS 204 ML-DSA-65 key is stored offline and used only for emergencies. It can freeze the vault or rotate the daily key in place without moving the vault's funds. The vault verifies its signatures on chain using Protocol 30's native ML-DSA host function, not by reimplementing the algorithm in the contract.

Recovery signatures are cryptographically bound to the specific action, vault address, new owner when recovering, and a one-time nonce to prevent replay attacks.

## Key features

- **One-click testnet vault creation:** generates a Stellar testnet account, funds it with Friendbot, and deploys a live SpareKey vault.
- **Capped daily withdrawals:** spend within the configured rolling limit without touching the recovery key.
- **Time-delayed large withdrawals:** queue oversized withdrawals and give the owner time to detect and stop unauthorized activity.
- **Post-quantum freeze and key rotation:** use the offline spare key to freeze the vault or assign a new daily key if the original key is lost or compromised.
- **Activity history:** records vault actions and transaction hashes through a Neon Postgres-backed API endpoint, with verification against Stellar testnet available for on-chain activity.

## Tech stack

- **Smart contract:** Rust and Stellar Soroban (SDK 30) in [`contract/src/lib.rs`](contract/src/lib.rs), targeting **Stellar Protocol 30, "Bell"**. The spare key's ML-DSA-65 signature is verified on chain with Protocol 30's native `ml_dsa_65_verify` host function (CAP-87), the post-quantum signature check Bell added to Soroban
- **Frontend:** HTML and JavaScript in [`public/index.html`](public/index.html)
- **Backend and database:** Vercel serverless functions in [`api/`](api/) and Neon Postgres
- **CI/CD and deployment:** GitHub Actions in [`.github/workflows/contract.yml`](.github/workflows/contract.yml), Vercel
- **Network:** Stellar Testnet and Friendbot

## Try the demo

1. Open the [live SpareKey testnet app](https://sparekey-lac.vercel.app).
2. Choose **Create test vault**. The app creates a testnet account, requests test XLM from Friendbot, and deploys a vault.
3. Save the generated **ML-DSA-65 spare key** and store it offline. Never share it.
4. Test deposits and standard withdrawals within 10 XLM per 5 minutes using the daily key.
5. Test a withdrawal above the remaining limit to see the delayed-withdrawal queue.
6. Use the offline spare key to freeze the vault or recover it with a new daily key.

Vault creation requires the contract workflow to have uploaded the Wasm and recorded its hash in [`public/config.json`](public/config.json).

## Run it locally

The frontend is a static page and the activity-history endpoint is a Vercel serverless function, so the whole app runs with `vercel dev`:

```bash
npm install
npx vercel dev
```

Open the printed address (normally <http://localhost:3000>) and follow the demo steps above. Set `DATABASE_URL` as described below if you want activity history; without it, the rest of the app still works.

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

3. Push a change under `contract/` or `.github/workflows/contract.yml`, or manually run the **contract** GitHub Action. It builds and uploads the contract to Stellar testnet, then writes the hash to [`public/config.json`](public/config.json).
4. Open your deployment and create a test vault.

## Security and limitations

- **Testnet only; unaudited.** Do not use real assets or rely on this project for custody.
- The daily Ed25519 secret is stored in browser `localStorage` for demo convenience. In production, it should use a passkey or hardware signer.
- ML-DSA-65 protects vault freeze and recovery actions. Stellar transaction fees and ordinary Stellar transactions still use Ed25519, so the vault is not fully quantum-proof end to end.
- The activity feed is browser-reported, best-effort history. Stellar Testnet is the source of truth.
- Back up the spare key offline. If it is lost, it cannot be recreated.
- The contract currently has no automated test suite.

## Hackathon submission

Built for **Stellar Hacks: Full Orbit**, the open-theme year-end Stellar hackathon (submission window November 29 – December 31, 2026). Everything in this repository was built during that window.

- [Open-source repository](https://github.com/princedede/Sparekey) (required by the rules)
- [Live demo](https://sparekey-lac.vercel.app) — a demonstration video is optional for this event; the live demo walks the same flow
- Network: **Stellar Testnet**, post-Bell protocol (30) network, contracts built and deployed through the current 2026 Soroban toolchain

### 2026 Stellar integrations used

The hackathon asks each project to integrate one or two of Stellar's 2026 protocol upgrades. SpareKey integrates one of them deeply, and does it in the security path rather than as decoration:

- **Protocol 30 "Bell" — CAP-87, ML-DSA post-quantum signature verification.** Bell added Soroban host functions that verify NIST FIPS 204 ML-DSA signatures inside Stellar Core. SpareKey's vault calls `ml_dsa_65_verify` on chain ([`contract/src/lib.rs`](contract/src/lib.rs)) to authorize every spare-key action, freeze and recovery, so emergency control of the vault requires a quantum-safe signature that the network itself checks. This is the feature the project is built around: without Bell, the spare key either could not exist or would have to be verified by custom contract code that is costlier and unaudited.

Deliberately not claimed: Bell's CAP-84 muxed contract addresses and CAP-88 millisecond close times are ledger-level or addressing-level changes SpareKey does not call into, and earlier 2026 upgrades (Yardstick and later security releases) changed nothing this contract depends on. The submission states only what the code uses.

**On-chain verification for judges.** Each vault created in the demo is its own Soroban contract instance, and the app shows that vault's contract ID and transaction hashes in its activity feed and results panel. The shared contract code that every vault is instantiated from was uploaded to Testnet by the [contract workflow](.github/workflows/contract.yml), and its Wasm hash is:

```text
3c4ac5eb65dea7314752ceb029f6c2cbd6c5cc9bc4857efe63679a4e3c17f54a
```

This hash is recorded in [`public/config.json`](public/config.json) and can be checked against the Wasm entry on Stellar Testnet; every vault the demo deploys references it.
