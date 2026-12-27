# Sprint 28: P0 M2 close

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | M2 documentation and close |
| **Sprint Goal** | Record M2 completion in README and the M2 plan; run the full gate and commit `artifacts/m2/sprint-28.json`; confirm all M2 reports |
| **Duration Estimate** | ~0.25 day |
| **Priority** | P0 |
| **Sprint Type** | Docs / DevOps |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `sprint-planning/PLAN-M2.md` exit criterion |
| **Depends On** | Sprints 19 to 27 |
| **Status** | ✅ Complete, commit db211f1 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-28.json`.

## Tickets

### S28-001: M2 documentation

| Field | Value |
| --- | --- |
| **Ticket ID** | S28-001 |
| **Title** | README M2 status, quick start todo, M2 feature list and documented limits; PLAN-M2 statuses; CHANGELOG entries |
| **Priority** | P0 |
| **Type** | Docs |
| **Estimated Effort** | XS |
| **Source Finding** | PLAN-M2 close |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] README says M2 complete, quick start uses `ayas new todo --template todo`, lists M2 features (API routes, controllers, extractors, middleware, SSE/WS, cache/revalidate/ISR pages, OpenAPI, primitives v0, todo template) and the carried limits (sync handlers, PPR deferred to M3, WS bypasses middleware, primitives keyboard DOM wiring limited).
- [x] README links `sprint-planning/PLAN-M2.md`.
- [x] PLAN-M2 rows 19 to 28 carry `✅ Complete, commit <hash>`.

### S28-002: Final gate, reports and push

| Field | Value |
| --- | --- |
| **Ticket ID** | S28-002 |
| **Title** | Run `cargo xtask ci --report artifacts/m2/sprint-28.json`, verify reports 19..28 and clean tree, push |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | PLAN-M2 exit criterion |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-28.json` exits 0 (12 gates).
- [x] `artifacts/m2/sprint-19.json` to `sprint-28.json` present with `ok: true` gates.
- [x] Working tree clean, `origin/main` pushed.

## Sprint Commit Message

```bash
git add -A
git commit -m "docs(m2): close M2 (p0)

- S28-001: M2 README and plan statuses
- S28-002: gate report artifacts/m2/sprint-28.json"
```
