# IDirectPlayLobby Slot Catalogue (partial, corrected)

Source: shc-dplayx/source/AIO.md §15.1 measured ret imm16 table (probe9 vs native SysWOW64 dplayx.dll)

2026-12-12: AIO args count INCLUDE this (slot0=3 QI this+2; slot14 ret 0x14/5 args incl this; slot5 disasm = 5 pushes incl this). Previous catalogue generation misread as excl-this; corrected here.

| Slot | nargs excl. this | ret N |
|---|---|---|
| 0 | 2 | 12 |
| 1 | 0 | 4 |
| 2 | 0 | 4 |
| 3 | 3 | 16 |
| 4 | 6 | 28 |
| 5 | 4 | 20 |
| 6 | 4 | 20 |
| 7 | 3 | 16 |
| 8 | 3 | 16 |
| 9 | 5 | 24 |
| 10 | 4 | 20 |
| 11 | 4 | 20 |
| 12 | 3 | 16 |
| 13 | 3 | 16 |
| 14 | 4 | 20 |
| 15 | 4 | 20 |
| 16 | 2 | 12 |
| 17 | 2 | 12 |
| 18 | 1 | 8 |

Slots >= 19: UNKNOWN (not in measured table).
