# Callback & Memory-Ownership Catalogue (Phase 4 seed)

Sources: dplay.h/dplobby.h typedefs (10 callbacks parsed 2026-12-12); ownership rules classified per Blueprint §6.3.

## Callbacks

| Name | Params | Source |
|---|---|---|
| LPDPENUMDPCALLBACKW | LPGUID lpguidSP, LPWSTR lpSPName, DWORD dwMajorVersion, DWORD dwMinorVersion, LPVOID lpContext | SHC_DirectPlay_Analysis_v2/analysis/dplay.h:373 |
| LPDPENUMDPCALLBACKA | LPGUID lpguidSP, LPSTR lpSPName, /* ptr to str w/ driver description */ DWORD dwMajorVersion, /* Major # of driver spec in lpguidSP */ DWORD dwMinorVersion, /* Minor # of driver spec in lpguidSP */ LPVOID lpContext | SHC_DirectPlay_Analysis_v2/analysis/dplay.h:380 |
| LPDPENUMCONNECTIONSCALLBACK | LPCGUID lpguidSP, LPVOID lpConnection, DWORD dwConnectionSize, LPCDPNAME lpName, DWORD dwFlags, LPVOID lpContext | SHC_DirectPlay_Analysis_v2/analysis/dplay.h:394 |
| LPDPENUMSESSIONSCALLBACK | LPDPSESSIONDESC lpDPSessionDesc, LPVOID lpContext, LPDWORD lpdwTimeOut, DWORD dwFlags | SHC_DirectPlay_Analysis_v2/analysis/dplay.h:402 |
| LPDPENUMPLAYERSCALLBACK | DPID dpId, LPSTR lpFriendlyName, LPSTR lpFormalName, DWORD dwFlags, LPVOID lpContext | SHC_DirectPlay_Analysis_v2/analysis/dplay.h:413 |
| LPDPENUMPLAYERSCALLBACK2 | DPID dpId, DWORD dwPlayerType, LPCDPNAME lpName, DWORD dwFlags, LPVOID lpContext | SHC_DirectPlay_Analysis_v2/analysis/dplay.h:420 |
| LPDPENUMSESSIONSCALLBACK2 | LPCDPSESSIONDESC2 lpThisSD, LPDWORD lpdwTimeOut, DWORD dwFlags, LPVOID lpContext | SHC_DirectPlay_Analysis_v2/analysis/dplay.h:427 |
| LPDPENUMADDRESSCALLBACK | REFGUID guidDataType, DWORD dwDataSize, LPCVOID lpData, LPVOID lpContext | SHC_DirectPlay_Analysis_v2/analysis/dplobby.h:352 |
| LPDPLENUMADDRESSTYPESCALLBACK | REFGUID guidDataType, LPVOID lpContext, DWORD dwFlags | SHC_DirectPlay_Analysis_v2/analysis/dplobby.h:358 |
| LPDPLENUMLOCALAPPLICATIONSCALLBACK | LPCDPLAPPINFO lpAppInfo, LPVOID lpContext, DWORD dwFlags | SHC_DirectPlay_Analysis_v2/analysis/dplobby.h:363 |

## Memory ownership rules

| ID | Topic | Rule | Classification | Source |
|---|---|---|---|---|
| MO-01 | Slot 18 (GetPlayerAddress) buffer ownership | Caller allocates (GlobalAlloc GMEM_MOVEABLE|GMEM_ZEROINIT, flags 0x42); NULL/short buffer probe returns DPERR_BUFFERTOOSMALL (0x8877001e) with required size written to *lpdwDataSize; provider fills chunk list; caller frees handle. | OBSERVED | EV-003 probe evidence + REVERSE_ENGINEERING_REPORT §4/§6.1 |
| MO-02 | Object lifetime / Release semantics | Singleton process-lifetime object; Release returns 1 and never frees; object survives repeated Release (caps probe releases twice then reuses). | OBSERVED | Archive AIO §3.1 C5; SHC_DirectPlay_Analysis_v2/evidence/contract_test.txt (Release returns 1 twice, object survives). Oracle-side reproduction pending (Wine differential). |
| MO-03 | QueryInterface identity | QI returns same object for the whole 4-family (IID_IUnknown/IDirectPlay/2/2A/3/3A/4/4A) with AddRef on success; other IIDs E_NOINTERFACE (0x80004002). | OBSERVED | EV-004 (verified doc QI whitelist from 0x5e08a440; REA decompile 2026-12-12) |
| MO-04 | EnumSessions callback reentrancy | Historical shim invokes EnumSessions callback on a copy of the session list (re-entrancy protection). No oracle evidence in archives. | COMPATIBILITY-DECISION | Archive AIO §7.3 (shim behavior, not oracle-proven) |
| MO-05 | Receive DPNAME pointers | Historical shim rewrites dpnName short/long pointers to name bytes carried inline after DPMSG structs in caller buffer (pointer-fixup). | INFERRED | Archive FIXES §2.2 + AIO §7.3; oracle behavior to reproduce |
| MO-06 | SessionDesc string ownership | Historical shim does not retain caller lpszSessionNameA/lpszPasswordA pointers; name serialized after DPSESSIONDESC2 in caller buffer on GetSessionDesc. | COMPATIBILITY-DECISION | Archive FIXES §2.3 (shim fix, not oracle-proven) |
| MO-07 | Enumeration callback stop semantics | Enumeration callbacks return BOOL; FALSE stops enumeration (consumer at 0x0047E160 returns TRUE to continue). Chunk overruns must be rejected, not clamped. | INFERRED | REVERSE_ENGINEERING_REPORT §5/§6.1; SHIM_FIXES Fix 3 |
| MO-08 | Lobby EnumAddress arguments | Lobby slot 5 args are (this, callback, pAddress, dwAddressSize VALUE, dwFlags) — arg4 is a size value, never write through it (oracle rejects with 0x80070057). | OBSERVED | Archive AIO §2.2 corrected by measurement + §15.1; EV-007 context |
