# DOC-002 Software Requirements Specification — DPlayX Rust

Document ID: DPLAYX-SDLC-001 / DOC-002
Version: 0.1 (draft for G2)
Status: Draft — seeded verbatim from Blueprint §5.2; derived NET/PERF/OPS/DOC/TEST items marked DERIVED
Traceability: DOC-012 | Evidence: DOC-018 | Risks: DOC-016

Categories (§5.1): REQ-F functional, REQ-NF non-functional, REQ-ABI, REQ-COM, REQ-PROTO, REQ-NET networking, REQ-SEC security, REQ-PERF performance, REQ-OPS build/operations, REQ-DOC documentation, REQ-TEST verification.

## Functional (§5.2)

- REQ-F-001: Implement the approved DirectPlay legacy interface inventory.
- REQ-F-002: Implement applicable DirectPlay Lobby interfaces.
- REQ-F-003: Implement the approved DirectPlay 8 interface inventory as a separate subsystem.
- REQ-F-004: Support session creation and destruction.
- REQ-F-005: Support session enumeration.
- REQ-F-006: Support connection and joining operations.
- REQ-F-007: Support player creation, enumeration and destruction.
- REQ-F-008: Support groups and membership operations where provided by the relevant interface.
- REQ-F-009: Implement supported message transmission and reception semantics.
- REQ-F-010: Implement applicable reliable and unreliable delivery behavior.
- REQ-F-011: Implement approved address and provider enumeration behavior.
- REQ-F-012: Implement applicable asynchronous operations, callbacks and event notification.
- REQ-F-013: Reproduce documented and experimentally verified error behavior.

## ABI (§5.2)

- REQ-ABI-001: Expose the required x86 Windows DLL interface.
- REQ-ABI-002: Use the verified calling convention and parameter layout for every export.
- REQ-ABI-003: Use the correct interface identifier and vtable ordering for every COM interface.
- REQ-ABI-004: Verify size, alignment and field offsets for every ABI-visible structure.
- REQ-ABI-005: Prevent Rust panics from unwinding across external ABI boundaries.
- REQ-ABI-006: Match buffer ownership and memory release semantics.

## COM (§5.2)

- REQ-COM-001: Implement required class factory behavior.
- REQ-COM-002: Implement correct `IUnknown` behavior.
- REQ-COM-003: Implement correct `QueryInterface` semantics.
- REQ-COM-004: Implement correct reference counting.
- REQ-COM-005: Implement correct COM object identity behavior.
- REQ-COM-006: Implement approved activation and registration behavior.
- REQ-COM-007: Preserve expected callback and object lifetime semantics.

## Protocol (§5.2)

- REQ-PROTO-001: Maintain an independent protocol specification for each supported protocol family.
- REQ-PROTO-002: Provide test vectors for every implemented packet format.
- REQ-PROTO-003: Safely reject malformed and invalid protocol input.
- REQ-PROTO-004: Explicitly model session state transitions.
- REQ-PROTO-005: Document version negotiation and compatibility behavior.
- REQ-PROTO-006: Verify reliable delivery semantics against reference behavior.

## Security (§5.2)

- REQ-SEC-001: Treat network input as untrusted.
- REQ-SEC-002: Validate packet lengths and bounds.
- REQ-SEC-003: Apply explicit limits to externally controlled allocations.
- REQ-SEC-004: Use checked arithmetic for network lengths and offsets.
- REQ-SEC-005: Fuzz protocol parsers.
- REQ-SEC-006: Prevent unsafe lock reentrancy during callback execution.
- REQ-SEC-007: Track and resolve security defects using defined severity criteria (§12.3 of Blueprint).

## Non-functional (§5.2)

- REQ-NF-001: Write the implementation in Rust.
- REQ-NF-002: Target Windows x86 for the initial release.
- REQ-NF-003: Support reproducible builds.
- REQ-NF-004: Provide diagnostic logging.
- REQ-NF-005: Separate API adapters, session state, protocol codecs and transports.
- REQ-NF-006: Support deterministic automated testing.
- REQ-NF-007: Document compatibility status for every supported feature.
- REQ-NF-008: Maintain backward regression tests.

## Derived requirements (from Blueprint §3.1, §11, §13, §14, §21 — draft, for G2 approval)

- REQ-NET-001 (DERIVED §3.1): A provider is implemented only with functional evidence; enumeration entries or address structures alone do not satisfy provider requirements.
- REQ-NET-002 (DERIVED §3.1/§11): Declare, per provider/transport, network mode (local/LAN/Internet), session mode, and reference-interoperability test status in DOC-019.
- REQ-PERF-001 (DERIVED §5.3/§13): Performance thresholds are established from original-runtime measurements with defined workloads before being baselined; no performance claim is published without measurements and conditions.
- REQ-PERF-002 (DERIVED §13): Measure DLL initialization, COM activation, session creation, discovery, connection establishment, message latency/throughput, CPU/memory, queue occupancy, cleanup and disconnect recovery.
- REQ-OPS-001 (DERIVED §14.2): Each release records source revision, Rust toolchain, target triple, dependency lockfile, build flags, build environment, build scripts and artifact hashes.
- REQ-OPS-002 (DERIVED §14.3/§15): Release pipeline runs review, static analysis, automated/integration/security/regression tests, clean build, binary verification, packaging, approval, publication; install/uninstall/rollback are validated on a clean machine.
- REQ-DOC-001 (DERIVED §21): Maintain DOC-001..DOC-020; documentation must match the shipped binaries at release (§17).
- REQ-TEST-001 (DERIVED §11.4): Every ABI-visible function has signature verification; every public method has normal and error-path tests; every protocol message has serialization/parsing tests; every supported state transition has a test; every fixed defect has a regression test.
- REQ-TEST-002 (DERIVED §11.2): Differential testing against the original runtime compares HRESULTs, output structures, buffer lengths/contents, callback order/arguments, lifetimes, state transitions, timing and traffic, with differences classified per §11.2.

## Acceptance linkage

Project-level acceptance (§18.1, 16 items) and release blockers (§18.3) are the G2-exit contract; every requirement above must have a test result (pass/fail/blocked/not run) in DOC-012 before its release is declared. Compatibility statuses (§18.2) are reported per feature in DOC-019; "Implemented" (code exists) is never reported as compatible.
