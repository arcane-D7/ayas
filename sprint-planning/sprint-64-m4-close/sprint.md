# Sprint 64: P0 M4 close

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | M4 close |
| **Sprint Goal** | Record M4 completion: ADR D-21, README native section and limits, PLAN-M4 statuses, CHANGELOG, final gate `artifacts/m4/sprint-64.json`, verify reports 56-64 and clean tree pushed |
| **Duration Estimate** | ~0.25 day |
| **Priority** | P0 |
| **Sprint Type** | Docs / DevOps |
| **Primary Owner** | Hermes orchestrator |
| **Source** | PLAN-M4 exit criterion |
| **Depends On** | Sprints 56 to 63 |
| **Status** | ✅ Complete, commit ba8701c |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m4/sprint-64.json`.

## Tickets

### S64-001: M4 documentation and evidence

| Field | Value |
| --- | --- |
| **Ticket ID** | S64-001 |
| **Title** | ADR D-21 (native stack layers, Docker verification, deny ignores, exemplar), README status/quick start/limits, PLAN-M4 statuses, CHANGELOG |
| **Priority** | P0 |
| **Type** | Docs |
| **Effective Effort** | XS |
| **Source Finding** | PLAN-M4 close |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `docs/decisions.md` D-21 records layers, executors, verification rules, deny ignores, exemplar.
- [x] README says M4 complete, links PLAN-M4 and tools/m4-vm, lists M4 features and measured evidence, limits updated.
- [x] PLAN-M4 rows 56-64 carry hashes; CHANGELOG entry.

### S64-002: Final gate, reports, nextest and push

| Field | Value |
| --- | --- |
| **Ticket ID** | S64-002 |
| **Title** | `cargo xtask ci --report artifacts/m4/sprint-64.json` green; reports 56-64 all ok; nextest count; clean tree pushed |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | PLAN-M4 exit criterion |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-64.json` exits 0 (12 gates).
- [x] `artifacts/m4/sprint-56.json` to `sprint-64.json` all ok with 12 gates.
- [x] `cargo nextest run --workspace` count recorded; working tree clean; `origin/main` pushed.

## Sprint Commit Message

```bash
git add -A
git commit -m "docs(m4): close M4 native (p0)

- S64-001: ADR D-21, README native section and limits
- S64-002: gate report artifacts/m4/sprint-64.json"
```
