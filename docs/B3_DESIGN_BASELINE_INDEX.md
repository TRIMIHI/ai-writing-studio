# B3 Design Baseline Index and Decision Record v0.1
2026-12-10 | PROPOSED OFFICIAL SYNC, valid only after owner approval of this exact file | NOT RUN | NOT IMPLEMENTATION APPROVAL

## Purpose and precedence
Records which local design documents form the proposed planning baseline, by exact SHA-256, and the decisions that control them. The documents themselves stay owner-held and local; this file does not copy them. Approved official documents (ARCHITECTURE, SPECIFICATION, ROADMAP, TECHNICAL_*, UI01–UI12) and owner decisions override everything listed here. Nothing here authorizes code, dependencies, builds, execution, Core RC1 changes, Q1 activation, `main` writes, release or cost.

## Local design artifacts (owner-held, not in this repository)
| Artifact | SHA-256 | Status |
|---|---|---|
| Original P01–P10 v0.1 design pack (ZIP, 11 members) | `628b934635dad7004469bf04e0036b7dd70c7061fef6897866c29076cd2c50bd` | Historical, preserved byte-for-byte |
| PCR06 final design integration pack v0.1 (ZIP; PCR01–PCR06 consolidation, 218 UC / 230 aliases) | `dd6a3087a44c29e508ff69b083aaa7805f121330d0cd106a7128a9ff1562a0fb` | Historical catalog, preserved; all scenarios NOT RUN |
| B1 minimal design revision pack v0.2 (ZIP; P01–P05 and P08–P10 revised to v0.2, P06/P07 retained v0.1) | `3964853cb5c02ad0478d969d32fd4b8ea81d547875deee65e6893194ca07a524` | Proposed local planning baseline per B2 |
| B2 design baseline review v0.2 | `83c3c058393d688063e25da018ece7183c20139de04e90510a791aa7a2e7020d` | Local review candidate; 20 findings OPEN |
| B4 MVP implementation boundary plan v0.1 | `f0df67f30b52f49af3e07cb9abc3cdccdb4263c1db50933f5c6a71975e3be5f8` | Inert plan, not implementation approval |
| W1 durable project contract v0.1 | `09641a3b2ea15a72bee7e068cc7d5bb5b3a7e38e505242e8ce39e33a846a3afc` | Local design candidate |
| W2 native writing studio contract v0.1 | not recorded (not received for this index) | Local design candidate |
| W3 library and knowledge contract v0.1 | `2e8293de3d9eac243da7430582f94c7b982cb5131d748d4e4f9d1429f21672f1` | Local design candidate |
| W4 optional AI and guarded proposal contract v0.1 | `db05195e50f4252ed2e4082746803dcc1e4d9887c0f514263f0c1965afbe79e2` | Local design candidate |
| W5 basic Story Bible contract v0.1 | `10ed0c24d9f72b1fdf777eaadd154441fef6031c50b001ed95522b3b9b07ca97` | Local design candidate |
| W6 local export and recovery contract v0.1 | `6f01a812355379dbcf7e6a8e1a6c6cc6f50d4a7c49c44d3d3e3a8e7d3b86587a` | Local design candidate |
| W7 MVP evidence and packaging contract v0.1 | `e4f1470e222e94f843c3644d19173f073282f366c7bdad6ae9c381a0ee06eee6` | Local design candidate |
An earlier B3 preparation note v0.1 exists outside this repository and was not reconciled into this index.

## Controlling clarifications (from B2, summarized)
1. **Export**: an unapproved snapshot is never exported, draft or final; an approved snapshot may give a labeled local draft (rights, safety, required checks) or, with separate approval and mandatory checks, a final release. The older positive draft-of-unapproved case stays CONDITIONAL / POLICY NOT APPROVED.
2. **Preauthorization**: the limited analysis/proposal/regenerable-metadata default is conservative; no automatic canon edits are authorized; any later canon rule must be explicit, separately approved and versioned.
3. **Evaluation**: P01–P10 examples are development screening, not blind evaluation. F07/F08 thresholds stay as in TECHNICAL_TEST_STANDARDS. No corpus generation, training or model call.
4. **Historical status**: older status text in P06/P07/P08 is provenance only, not authorization.
5. **Identity and data authority**: logical IDs are not a physical schema; one writable manuscript authority; approved canon separately scoped; conflicts shown, never silently resolved; derived indexes regenerable; originals preserved.

## B2 findings (all 20 OPEN)
Class W = wording disposition, C = contract accepted for planning with proof outstanding, O = outstanding work. A finding closes only through authorized adoption and, where stated, real evidence.
| ID | Pri | Class | Subject | Design coverage | Closes when |
|---|---|---|---|---|---|
| PCR01-01 | P2 | W | Fixture custody and timing wording | B1 P01/P05 v0.2 | Adoption |
| PCR01-02 | P2 | W | Fixture state after an event; alternate branch | B1 P01 v0.2; W5 (main branch only) | Adoption |
| PCR01-03 | P2 | W | Dataset partition, exposure and purpose | B1 P02/P08 v0.2; not in MVP | Adoption; F08 corpus later |
| PCR01-04 | P2 | W | Validation aggregates only, final never tunes | B1 P02/P08 v0.2; not in MVP | Adoption |
| PCR01-05 | P2 | W | Grant binds operation, resource, revision, scope, destination, expiry, revocation | W3 validity record, W4 destination consent | Adoption; F05/F07 evidence |
| PCR01-06 | P3 | W | Author decision as canon provenance | W5 | Adoption; V04 evidence |
| PCR01-07 | P3 | W | Approved-only export | W6 | Adoption; V06/F10 evidence |
| PCR01-08 | P3 | W | Qualified names, not global labels | W1/W3/W5 scoped IDs | Adoption |
| PCR01-09 | P3 | W | No forced split ratios or inflated samples | B1 P02/P08 v0.2; not in MVP | Adoption |
| PCR01-10 | P3 | W | Transfer denial is not evidence of later holder | B1 P08 v0.2; not in MVP | Adoption |
| AA01 | P2 | W | MVP scope limits advanced features | B4; W7 scope table | Adoption |
| AA02 | P2 | W | Approved snapshot required for export | W6 | Adoption; draft policy stays owner decision |
| AA03 | P2 | C | Persistent IDs separate from process-local Core scope | W1; W7 reopen/restore check | F04 and integration evidence |
| AA04 | P2 | C | Rights-aware metadata: filter before ranking and display | W3 | F07/V03 integration evidence |
| AA05 | P2 | C | Proposal lineage and durable acknowledgement | W4; W6 rights via lineage | V02/V03 integration evidence |
| AA06 | P3 | W | Keep registry-wide stale invalidation | W4 | Adoption |
| AA07 | P2 | W | Interaction modes share the same grants | W4/W5: every AI output is a proposal, no automation in MVP | Adoption |
| AA08 | P3 | O | Independent sealed final evaluation corpus | None possible without creating data | Owner-approved corpus work; F07/F08 |
| AA09 | P3 | O | Record Q1-only reviewer waiver accurately | ROADMAP note added with this index | Owner approval of this write and readback |
| AA10 | P3 | W | 218 UC / 230 aliases verified, all NOT RUN | W3–W7 subcases are planning aids only | Adoption; tests remain NOT RUN |

## Owner decisions recorded
- MR02B: external AI validator evidence accepted conditionally; the human reviewer requirement is waived **for Q1 only**, not for technical gates, release, security review or model evaluation. A past tool-acquisition exception does not authorize new downloads.
- 2026-12-10: Claude continues both tracks; every earlier decision and approval gate is retained.
- 2026-12-10: W3 library search stays accent-sensitive by default, with an ignore-diacritics option.

## Open owner decisions (not decided here)
Adoption of this index; draft export of unapproved snapshots (AA02); minimum checks before a final release (W6-D1); MVP preview channel name and recipients (W7-D1, W7-D2); which AI connection kind to qualify first (W4); project license; final evaluation corpus (AA08).

## Boundaries
Core RC1 FROZEN at `bf0c72767d2214b17482062977a0b8f9007c79ba`. Q1 LOCKED / NOT RUN / NO PASS. F01–F14 NOT RUN; 218 UC NOT RUN. ZERO-COST, Rust-only, Windows-first, local-first. No secrets, manuscripts or private datasets in this repository.
