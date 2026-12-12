# DOC-016 Risk Register — DPlayX Rust

Document ID: DPLAYX-SDLC-001 / DOC-016
Version: 0.1 (seeded at G1 from Blueprint §17.2; scoring per §17.1: Score = Probability x Impact, 1–5 each; 1–4 Low, 5–9 Moderate, 10–16 High, 17–25 Critical)
Status: Draft — Probability scores are not yet assigned; they are set at the G1/G2 review with Phase 3/4 evidence, not invented here.

| ID | Risk | Impact (§17.2) | Mitigation (§17.2) | Owner role | Status |
|---|---|---|---|---|---|
| R-001 | Incomplete knowledge of undocumented behavior | High | Controlled experiments and evidence tracking | RE lead | Open |
| R-002 | Incorrect x86 COM ABI | Critical | Independent ABI verification and native tests | Rust lead | Open |
| R-003 | Incorrect interface/vtable mapping | Critical | Inventory and regression tests | RE lead | Open |
| R-004 | Protocol assumptions prove incorrect | Critical | Packet capture, differential tests and vectors | Protocol lead | Open |
| R-005 | Provider behavior differs across Windows versions | High | Multiple reference environments | RE lead | Open |
| R-006 | DirectPlay 8 scope underestimated | High | Separate interface/protocol inventory | Technical lead | Open |
| R-007 | Legacy transport unavailable in modern environments | High | Provider-specific feasibility assessment | Protocol lead | Open |
| R-008 | Reference behavior cannot be reproduced | High | Repeated experiments and confidence classification | RE lead | Open |
| R-009 | Memory ownership mismatch | Critical | Explicit allocator and lifetime specifications | Rust lead | Open |
| R-010 | Callback reentrancy causes deadlocks | High | Locking rules and concurrency tests | Rust lead | Open |
| R-011 | Queue exhaustion causes message loss | High | Defined limits, error behavior and stress tests | Technical lead | Open |
| R-012 | Dependency vulnerabilities | High | Dependency audit and update process | Security reviewer | Open |
| R-013 | Incomplete application compatibility | High | Broad test corpus and published matrix | QA lead | Open |
| R-014 | Build environment cannot be reproduced | High | Pinned toolchain and clean-build validation | Release manager | Open — no Rust toolchain installed yet (Phase 8) |
| R-015 | Scope expansion delays release | High | Phase gates and change control | Project owner | Open |
| R-016 | DLL deployment conflicts with Windows | High | Activation, search-path and clean-machine tests | Release manager | Open |
| R-017 | Security defect in packet parsing | Critical | Fuzzing, bounds validation and review | Security reviewer | Open |
| R-018 | DirectPlay generations incorrectly unified | High | Separate version-specific adapters and protocol engines | Technical lead | Open |

Review at every phase gate, before release candidates, after critical defects or major architecture changes, and when new evidence changes assumptions (§17.2). Current environment risks additionally tracked: no Windows reference VM (blocks G3, runtime differential testing) and no Rust toolchain (blocks G8) — both are Phase 3/8 deliverables, owned as above.
