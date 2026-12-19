# Mainnet launch roadmap

Phased rollout for real-funds USDC on the AI Agent Marketplace.

## Phase 0 — Audit & threat review

**Owners:** security + contract leads  
**Exit criteria**

- [ ] External audit complete with no open critical findings
- [ ] [`docs/threat-model.md`](../contracts/../docs/threat-model.md) and [`THREAT_MODEL.md`](./THREAT_MODEL.md) reviewed
- [ ] Issues labelled `mainnet` (#155–#164, #176) merged or tracked

## Phase 1 — Canary (capped exposure)

**Owners:** ops + admin multisig (#164)  
**Exit criteria**

- [ ] `max_job_budget` and `max_total_escrow` set to conservative caps
- [ ] Treasury separate from admin (#163)
- [ ] Network badge + wallet network checks enabled (#156–#158)
- [ ] USDC token verified on deploy (#160)

## Phase 2 — Public launch

**Owners:** product + ops  
**Exit criteria**

- [ ] `SECURITY.md` published and contact monitored (#176)
- [ ] Fee cap governance documented (#162)
- [ ] Monitoring and escrow reconciliation jobs green for 30 days
- [ ] Go/no-go checklist signed by admin multisig

## Reproducible WASM build & release hash verification

Every tagged release publishes a deterministic WASM artifact and its SHA-256 hash so
users can confirm that the deployed bytecode matches the tagged source (#270).

**Pinned toolchain**

- Rust `1.81.0` (with the `wasm32-unknown-unknown` target)
- `binaryen` `version_115` (provides `wasm-opt`)

**Build commands**

```bash
rustup toolchain install 1.81.0 --profile minimal
rustup target add wasm32-unknown-unknown --toolchain 1.81.0

cargo +1.81.0 build --locked --release --target wasm32-unknown-unknown
wasm-opt -Oz \
  target/wasm32-unknown-unknown/release/<contract>.wasm \
  -o <contract>.optimized.wasm
sha256sum <contract>.optimized.wasm
```

The same steps run inside the containerised build in CI, so the resulting hash is
stable across machines.

**Where the hash is published**

Each GitHub Release lists the optimized `.wasm` artifact and its SHA-256 hash in the
release assets and release notes.

**Verifying a deployment**

1. Check out the release tag: `git checkout <tag>`.
2. Rebuild using the pinned toolchain and commands above.
3. Compute the hash of your local artifact: `sha256sum <contract>.optimized.wasm`.
4. Compare it with the hash published in the GitHub Release notes/assets.
5. Fetch the on-chain WASM for the deployed contract and hash it:
   `stellar contract fetch --id <contract-id> --out deployed.wasm && sha256sum deployed.wasm`.
6. All three hashes (local build, release notes, on-chain) must match. Any mismatch
   means the deployed bytecode does not correspond to the tagged source.

## Mainnet issue checklist

| Issue | Topic |
|-------|--------|
| #155 | This roadmap |
| #156 | Per-network frontend config |
| #157 | Wallet network verification |
| #158 | Network badge / real-funds warning |
| #159 | USDC trustline preflight |
| #160 | Canonical USDC on init |
| #161 | Decimal-aware formatting |
| #162 | Configurable platform fee cap |
| #163 | Treasury address |
| #164 | Admin multisig |
| #176 | Security disclosure policy |
| #270 | Reproducible WASM build & published release hash (see above) |
