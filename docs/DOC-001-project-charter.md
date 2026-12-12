# DOC-001 Project Charter — DPlayX Rust

Document ID: DPLAYX-SDLC-001 / DOC-001
Version: 1.0
Status: Approved (owner approval recorded at G1, 2026-12-12)
Governing baseline: docs/DPLAYX-SDLC-001-blueprint-v1.0.md (Blueprint sections cited as §)

## Approval record

- 2026-12-12: Project owner approved Blueprint v1.0 as the project baseline. Blueprint status line updated accordingly (DEC-001 in docs/decision-log.md).
- Approval authorizes formal project initiation and requirements baselining (Blueprint §24). It does not establish that reverse engineering is complete or that any implementation exists (§0 rule 2).

## Mission

Develop a reliable, secure, maintainable, reproducible clean-room Rust implementation of the supported Microsoft DirectPlay runtime interfaces and associated communication behavior (§2.1): documented conformance plus experimentally observed behavioral compatibility (§1). The implementation is application-independent; no game-specific names, assumptions, patches, or acceptance criteria in the core (§0 rule 1).

## Scope statement (adopted baseline, amendable via change control §4.3)

In scope (§3.1), phased as follows:

- Initial release core: DirectPlay 4 and DirectPlay Lobby on the legacy x86 `dplayx.dll` identity (exports, COM activation, session/player/group/messaging, address handling, enumeration, async/callbacks, HRESULT semantics).
- DirectPlay 2/3: interface inventory in Phase 2/4; adapters implemented for the approved inventory, preserving generation-specific semantics (§7.1, Phase 10).
- DirectPlay 8: separate subsystem with its own API adapters, protocol, object model, runtime identities and tests (§3.1, Phase 12). Sequenced after the legacy protocol baseline gate G11 per phase order; it remains in project scope and is governed by its own gate G12. It does not block the first legacy stable release unless the owner declares otherwise by change record.
- Providers/transports: TCP/IP is the first functional provider path. IPX, serial, and modem are subject to Phase 4 feasibility evidence and modern-environment availability (risk R-007); an enumeration entry alone never counts as implementation (§3.1).
- Windows runtime integration: x86 DLL generation, exports, class factories, registration/activation, Rust FFI to Windows APIs, diagnostics/logging, install/uninstall/rollback (§3.1, Phases 9/16).

Out of scope unless separately approved (§3.2): unrelated Windows networking APIs/system DLLs; undocumented third-party extensions without evidence; non-x86 architectures initially; guaranteed compatibility with every historical application; interoperability between fundamentally incompatible protocol families.

## Stakeholders and roles (§4.1)

| Role | Holder | Authority (§4.2) |
|---|---|---|
| Project owner | Repository owner (OhrElyon26) | Scope, priorities, final approval; final release approval |
| Technical lead | Hermes Agent (acting) | Architecture changes |
| Reverse-engineering lead | Hermes Agent (acting) | Evidence classifications |
| Rust implementation lead | Hermes Agent (acting) | Coding standards enforcement |
| Protocol engineering lead | Hermes Agent (acting) | Protocol specifications |
| QA lead | Hermes Agent (acting) | Test results and acceptance evidence |
| Security reviewer | Hermes Agent (acting) | Security exceptions |
| Release manager | Hermes Agent (acting) | Release packaging |

One person/agent may hold multiple roles; responsibilities remain explicit (§4.1). Gate approvals that require owner authority are reserved to the project owner and are recorded in docs/decision-log.md.

## Governance (§4.2–4.4)

- Decision authority as tabled above; final release requires project-owner approval.
- Material changes require a change ID with reason, affected requirements/components, evidence, risk, test impact, approval, implementation and verification references (§4.3). No material compatibility behavior changes without regression analysis.
- Maintained registers: backlog, requirements (DOC-002), WBS (this charter §WBS), milestones (§20 of Blueprint), risk (DOC-016), decisions (docs/decision-log.md), defects, evidence (DOC-018), tests (DOC-010/011 when created), releases, compatibility (DOC-019 when created).

## Clean-room and archives ruling (§6.2, §0 rules 7–8)

- The two historical zip archives in this repository (`SHC_DirectPlay_Analysis_v2.zip`, `shc-dplayx-COMPLETE.zip`, extracted as untracked directories) are designated reference evidence and independent behavioral references only. They are not the current source of truth and their C++ code is not copied into the Rust implementation.
- Every finding taken from them enters DOC-018 with provenance (researcher/source document, binary identity, tool, date) and an evidence classification; undocumented behavior is OBSERVED only with a repeatable experiment (§6.3).

## Constraints known at G1

- Development host is a Linux container (GitHub Codespaces): REA/Ghidra static analysis works here; Windows COM activation, registration, and differential runtime testing do not. Phase 3 referee environment (Windows x86 VMs) is a tracked blocker for gates G3/G9/G11+ (see DOC-016 R-014/R-008 and decision-log open questions).
- Rust toolchain 1.100.1 is installed and pinned (rust-toolchain.toml, DEC-004); `cargo check` passes for host and i686-pc-windows-msvc and `cargo xwin build` links a PE32 i386 dplayx.dll from this Linux host (cargo-xwin 0.24.2, MSVC CRT/SDK via xwin). The reproducible release build environment (pinned MSVC-vs-xwin choice, §14.2) is still to be baselined in Phase 8 — Phase 8 exit remains partial (CI, coding-standard enforcement, branch protection outstanding).
- `gh` CLI is not authenticated on this host; GitHub branch protection/CI configuration is owner-assisted Phase 8 work.

## Work breakdown structure (summary of Blueprint §10)

1. Initiation/Charter (G1) — this document. 2. Requirements (G2 — DOC-002 draft). 3. Reference environment (G3). 4. Reverse engineering/discovery (G4). 5. Evidence/specification mgmt (G5 — DOC-018 seeded). 6. Architecture (G6). 7. Detailed design (G7). 8. Dev environment/standards (G8). 9. COM/Win32 ABI implementation (G9 blocker gate). 10. DP2/3/4+Lobby API (G10). 11. Protocol/networking (G11). 12. DP8 (G12). 13. Integration/interoperability (G13). 14. Verification & validation (G14). 15. Hardening (G15). 16. Release engineering (G16). 17. Documentation readiness (G17). 18. Maintenance (G18).

Milestones M1–M17 and completion conditions: Blueprint §20. Dates/estimates are set only after requirements baselining and initial research (§20) — none are invented here.

## Gate G1 recommendation

Deliverables: this charter, DOC-002/012/016/018 seeds, decision log DEC-001. Evidence: owner approval 2026-12-12. Unresolved: scope phasing defaults above are amendable by change record; Windows reference environment and Rust toolchain are Phase 3/8 blockers, not G1 blockers. Recommendation: G1 PASS (owner-approved).
