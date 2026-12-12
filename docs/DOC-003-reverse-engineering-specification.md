# DOC-003 Reverse Engineering Specification — DPlayX Rust

Document ID: DPLAYX-SDLC-001 / DOC-003
Version: 0.1 (seeded 2026-12-12, Phase 4 in progress)
Status: Draft — inventories below are evidence-backed seeds, not a completed G4 baseline

## Execution mode (DEC-006)

All work is executed from the Linux terminal environment: REA/Ghidra static analysis, Rust implementation, cargo-xwin PE32 builds, Wine runtime smoke/differential tests, Linux unit/fuzz tests. Wine is a development test environment only; it is not the Phase 3 referee environment and Wine results are never classified OBSERVED against the original Microsoft runtime (Blueprint §6.3). Gates G3/G9/G11/G13/G14/G16 final sign-off remain blocked on a real Windows x86 environment (see DOC-020 seed in decision log DEC-006).

## Inventories (Blueprint §6.4)

| Inventory | Status | Evidence |
|---|---|---|
| Reference binaries + hashes | Done (seed) | evidence/reference-manifests/sha256sums.txt — dplayx.dll fb780f60...c8, dplaysvr.exe 532838df...eb; oracle-dplayx-inspect.json (REA inspect-artifact) |
| DLL exports | Done (seed) | evidence/exports/oracle-dplayx-exports.json (REA inspect-native-exports): ordinals 1–10 DirectPlayCreate, DirectPlayEnumerateA/W, DirectPlayEnumerate, DirectPlayLobbyCreateA/W, DllCanUnloadNow, DllGetClassObject, DllRegisterServer, DllUnregisterServer; ordinal 11 gdwDPlaySPRefCount (data). Matches IDIRECTPLAY4A_VTABLE_VERIFIED.md |
| PE imports | Captured | evidence/exports/oracle-dplayx-imports.json (REA inspect-pe-imports) |
| CLSIDs/IIDs | Generated (seed) | evidence/interfaces/clsid-iid-registry.json/.md — 34 GUIDs parsed from dplay.h+dplobby.h; IID_IDirectPlay4=0ab1c530..., IID_IDirectPlay4A=0ab1c531..., CLSID_DirectPlay=d1eb6d20..., CLSID_DirectPlayLobby=2fe8f810... all match archive game-observed tables byte-for-byte; QI whitelist EV-004 |
| Vtables & signatures | Generated + crate-verified (seed) | evidence/interfaces/vtable-catalogue.json/.md — 53 slots parsed from IDIRECTPLAY4A_VTABLE_VERIFIED.md with ret-arity verification; 2 listed-nargs typos in source table (slots 26 Send, 36 EnumGroupsInGroup) resolved against dplay.h signatures (both 5 args; ret-implied values correct). Crates/dplay-types/src/vtable.rs generated slot constants; cargo test + i686-pc-windows-msvc check pass with 0 warnings (EV-017). Lobby: evidence/interfaces/lobby-catalogue.json/.md — slots 0–18 measured arity (AIO §15.1), slots ≥19 UNKNOWN |
| Structures | Generated (seed) | evidence/interfaces/structure-catalogue.json/.md — 76 struct names parsed from dplay.h/dplobby.h; sizes sourced only where evidenced (DPCAPS 40 EV-016, DPSESSIONDESC2 80, DPNAME 16, DPADDRESS 20), remainder TBD per REQ-ABI-004 Phase 7 verification |
| HRESULTs/error codes | Completed (seed) | evidence/interfaces/hresult-catalogue.json/.md — 66/66 DPERR defines parsed (58 MAKE_DPHRESULT + 8 COM aliases resolved: GENERIC=E_FAIL, INVALIDPARAM(S)=E_INVALIDARG, NOMEMORY/OUTOFMEMORY=E_OUTOFMEMORY, PENDING, UNSUPPORTED=E_NOTIMPL, NOINTERFACE); BUFFERTOOSMALL=0x8877001e verified; Rust constants regenerated + tests green (EV-021) |
| Callbacks & memory ownership | Generated (seed) | evidence/interfaces/callback-catalogue.json/.md — 10 callback typedefs parsed from dplay.h/dplobby.h with signatures; 8 memory-ownership rules classified (MO-01 slot-18 buffer OBSERVED, MO-02 Release-returns-1 OBSERVED-archive, MO-03 QI identity OBSERVED, MO-04/06 shim COMPATIBILITY-DECISIONs, MO-05/07 INFERRED — oracle reproduction via Wine differential pending) |
| Address formats / providers | Partial | EV-003 (slot-18 chunks), EV-006 (EnumConnections order, INFERRED), EV-013 (per-provider chunk sets, partial) |
| Protocol messages & state machines | UNKNOWN | EV-011 — no native captures exist yet; plan: capture oracle-DLL traffic under Wine (two local instances), label Wine-environment evidence distinctly |
| DirectPlay 8 interfaces (documented) | Inventoried from public headers | evidence/interfaces/dp8-inventory.json/.md — 7 interfaces (Client 19, Server 31, Peer 34, ThreadPool 5, NATResolver 5, Address 19, AddressIP 6 = 119 methods parsed), 18 GUIDs incl. IID_IDirectPlay8Peer 5102dacf-...; headers archived in evidence/public-headers/reactos/ with sha256 provenance. Runtime identities/protocol/behavior still UNKNOWN (EV-012) |
| DirectPlay 8 identities/inventory | UNKNOWN | EV-012 — no DP8 binaries in archives; public headers/specs to be fetched in Phase 4 (e.g. Wine/ReactOS header sources) and inventoried |
| OS/runtime differences | UNKNOWN | Requires Phase 3 Windows environments (multiple OS/DP versions) |

## Phase 4 exit path (terminal-only)

Close G4 only when: export/CLSID/IID/vtable/structure/HRESULT inventories above are each linked to reproducible evidence records (binary hash + tool version + command), unknowns EV-011..EV-014 have owners and planned experiments, and no ABI-sensitive design assumption rests on INFERRED-only evidence without a recorded compatibility decision. Items that fundamentally require the Microsoft runtime on Windows are recorded as G4 exceptions with owners, not silently waived.
