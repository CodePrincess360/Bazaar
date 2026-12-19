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

## TTL policy

Persistent contract entries are subject to Soroban ledger-entry TTLs. Expiry must never lose live jobs or escrows, and must never break aggregate counters.

### Default TTL

- Newly created entries (jobs, escrows, bids, profiles) are written with the contract's default TTL, expressed in ledgers.
- The default TTL is intentionally short relative to the maximum allowed TTL so that abandoned entries can be reclaimed without manual intervention.

### Bump thresholds

- Any entry that is still live is bumped when its remaining TTL falls below the bump threshold (a fraction of the default TTL).
- Bumping extends the entry back to the default TTL; it is a no-op when the remaining TTL is already above the threshold.
- Bumps are applied lazily on the operations that touch the entry, so no keeper or cron job is required.

### Entries bumped by live operations

The following operations bump the entries they depend on, so active work never expires:

- Creating or updating a job (including status transitions such as accept, submit, and approve).
- Funding, releasing, or refunding an escrow.
- Placing, updating, or withdrawing a bid on an open job.
- Any read-modify-write of a profile or reputation record.

### Entries that may expire

- Records belonging to **finished** jobs (completed, cancelled, or expired) are not bumped and may expire once their TTL elapses.
- Aggregate counters (job counts, escrow totals, reputation scores) are stored independently of per-job records, so expiry of a finished-job record does not change any aggregate.
- Expiry of a finished-job record is therefore safe: it only removes historical detail, never live funds or in-flight work.

### Tests

- Contract tests advance the ledger past the default TTL and assert that bumped entries survive while unbumped entries are removed.
- Tests assert that finished-job records may expire without changing aggregate values.