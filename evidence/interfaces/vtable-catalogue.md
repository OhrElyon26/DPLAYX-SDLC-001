# IDirectPlay4A Vtable Catalogue (53 slots)

Source: IDIRECTPLAY4A_VTABLE_VERIFIED.md — layout proof (pointer table RVA 0x34000) + ret-N arity proof against native dplayx.dll fb780f60... Generated 2026-12-12.

| Slot | Offset | Method | nargs (listed) | ret N | nargs implied by ret | Function VA |
|---|---|---|---|---|---|---|
| 0 | 0x00 | QueryInterface | 2 | 0x0C | 2 | 0x5e08a440 |
| 1 | 0x04 | AddRef | 0 | 0x04 | 0 | 0x5e08a600 |
| 2 | 0x08 | Release | 0 | 0x04 | 0 | 0x5e08a9b0 |
| 3 | 0x0C | AddPlayerToGroup | 2 | 0x0C | 2 | 0x5e08b210 |
| 4 | 0x10 | Close | 0 | 0x04 | 0 | 0x5e08b4f0 |
| 5 | 0x14 | CreateGroup | 5 | 0x18 | 5 | 0x5e08c270 |
| 6 | 0x18 | CreatePlayer | 6 | 0x1C | 6 | 0x5e08c200 |
| 7 | 0x1C | DeletePlayerFromGroup | 2 | 0x0C | 2 | 0x5e08ca60 |
| 8 | 0x20 | DestroyGroup | 1 | 0x08 | 1 | 0x5e08d2c0 |
| 9 | 0x24 | DestroyPlayer | 1 | 0x08 | 1 | 0x5e08cee0 |
| 10 | 0x28 | EnumGroupPlayers | 5 | 0x18 | 5 | 0x5e091be0 |
| 11 | 0x2C | EnumGroups | 4 | 0x14 | 4 | 0x5e091e40 |
| 12 | 0x30 | EnumPlayers | 4 | 0x14 | 4 | 0x5e0920e0 |
| 13 | 0x34 | EnumSessions | 5 | 0x18 | 5 | 0x5e0925e0 |
| 14 | 0x38 | GetCaps | 2 | 0x0C | 2 | 0x5e08d790 |
| 15 | 0x3C | GetGroupData | 4 | 0x14 | 4 | 0x5e08dce0 |
| 16 | 0x40 | GetGroupName | 3 | 0x10 | 3 | 0x5e08df80 |
| 17 | 0x44 | GetMessageCount | 2 | 0x0C | 2 | 0x5e08d7d0 |
| 18 | 0x48 | GetPlayerAddress | 3 | 0x10 | 3 | 0x5e08d900 |
| 19 | 0x4C | GetPlayerCaps | 3 | 0x10 | 3 | 0x5e08dab0 |
| 20 | 0x50 | GetPlayerData | 4 | 0x14 | 4 | 0x5e08dd30 |
| 21 | 0x54 | GetPlayerName | 3 | 0x10 | 3 | 0x5e08dfd0 |
| 22 | 0x58 | GetSessionDesc | 2 | 0x0C | 2 | 0x5e08e380 |
| 23 | 0x5C | Initialize | 1 | 0x08 | 1 | 0x5e08e3c0 |
| 24 | 0x60 | Open | 2 | 0x0C | 2 | 0x5e08f210 |
| 25 | 0x64 | Receive | 5 | 0x18 | 5 | 0x5e08f6a0 |
| 26 | 0x68 | Send | 4 | 0x18 | 5 | 0x5e08f8e0 |
| 27 | 0x6C | SetGroupData | 4 | 0x14 | 4 | 0x5e090610 |
| 28 | 0x70 | SetGroupName | 3 | 0x10 | 3 | 0x5e090880 |
| 29 | 0x74 | SetPlayerData | 4 | 0x14 | 4 | 0x5e090660 |
| 30 | 0x78 | SetPlayerName | 3 | 0x10 | 3 | 0x5e0908d0 |
| 31 | 0x7C | SetSessionDesc | 2 | 0x0C | 2 | 0x5e090c40 |
| 32 | 0x80 | AddGroupToGroup | 2 | 0x0C | 2 | 0x5e08ad30 |
| 33 | 0x84 | CreateGroupInGroup | 6 | 0x1C | 6 | 0x5e08c2e0 |
| 34 | 0x88 | DeleteGroupFromGroup | 2 | 0x0C | 2 | 0x5e08c620 |
| 35 | 0x8C | EnumConnections | 4 | 0x14 | 4 | 0x5e084460 |
| 36 | 0x90 | EnumGroupsInGroup | 6 | 0x18 | 5 | 0x5e091900 |
| 37 | 0x94 | GetGroupConnectionSettings | 4 | 0x14 | 4 | 0x5e0a2060 |
| 38 | 0x98 | InitializeConnection | 2 | 0x0C | 2 | 0x5e0845c0 |
| 39 | 0x9C | SecureOpen | 4 | 0x14 | 4 | 0x5e090d10 |
| 40 | 0xA0 | SendChatMessage | 4 | 0x14 | 4 | 0x5e0910f0 |
| 41 | 0xA4 | SetGroupConnectionSettings | 3 | 0x10 | 3 | 0x5e0a2480 |
| 42 | 0xA8 | StartSession | 2 | 0x0C | 2 | 0x5e0a2980 |
| 43 | 0xAC | GetGroupFlags | 2 | 0x0C | 2 | 0x5e08e140 |
| 44 | 0xB0 | GetGroupParent | 2 | 0x0C | 2 | 0x5e0912d0 |
| 45 | 0xB4 | GetPlayerAccount | 4 | 0x14 | 4 | 0x5e0910a0 |
| 46 | 0xB8 | GetPlayerFlags | 2 | 0x0C | 2 | 0x5e08e100 |
| 47 | 0xBC | GetGroupOwner | 2 | 0x0C | 2 | 0x5e0a21c0 |
| 48 | 0xC0 | SetGroupOwner | 2 | 0x0C | 2 | 0x5e0a2700 |
| 49 | 0xC4 | SendEx | 9 | 0x28 | 9 | 0x5e08fc30 |
| 50 | 0xC8 | GetMessageQueue | 5 | 0x18 | 5 | 0x5e090170 |
| 51 | 0xCC | CancelMessage | 2 | 0x0C | 2 | 0x5e08fef0 |
| 52 | 0xD0 | CancelPriority | 3 | 0x10 | 3 | 0x5e090060 |

## Arity anomalies

- 26 | Send | listed=4 | ret=0x18 | implied=5
- 36 | EnumGroupsInGroup | listed=6 | ret=0x18 | implied=5

ret N is the measured ground truth (4*(nargs+1)); listed nargs for these slots disagrees with the source table and must be re-verified against dplay.h signatures in Phase 7.
