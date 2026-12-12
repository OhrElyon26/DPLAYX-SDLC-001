# DirectPlay 8 Interface Inventory (documented headers only)

Provenance: ReactOS master SDK headers fetched 2026-12-12 (see evidence/public-headers/reactos/PROVENANCE.txt).

- dplay8.h: 60531 bytes, sha256 9c7537661ece752fe1b64ab5820a21a2d8347dde84374a7253dccb298db05c06
- dpaddr.h: 17870 bytes, sha256 9794532393091222164e8a55860a7f17b4221ee2b9f68609468967942632f099

| Interface | File | Methods (parsed) |
|---|---|---|
| IDirectPlay8Client | dplay8.h | 19 |
| IDirectPlay8Server | dplay8.h | 31 |
| IDirectPlay8Peer | dplay8.h | 34 |
| IDirectPlay8ThreadPool | dplay8.h | 5 |
| IDirectPlay8NATResolver | dplay8.h | 5 |
| IDirectPlay8Address | dpaddr.h | 19 |
| IDirectPlay8AddressIP | dpaddr.h | 6 |

## GUIDs

| Name | GUID | Source |
|---|---|---|
| CLSID_DirectPlay8Peer | 286f484d-375e-4458-a272-b138e2f80a6a | dplay8.h |
| CLSID_DirectPlay8Client | 743f1dc6-5aba-429f-8bdf-c54d03253dc2 | dplay8.h |
| CLSID_DirectPlay8Server | da825e1b-6830-43d7-835d-0b5ad82956a2 | dplay8.h |
| CLSID_DirectPlay8ThreadPool | fc47060e-6153-4b34-b975-8e4121eb7f3c | dplay8.h |
| CLSID_DirectPlay8NATResolver | e4c1d9a2-cbf7-48bd-9a69-34a55e0d8941 | dplay8.h |
| IID_IDirectPlay8Peer | 5102dacf-241b-11d3-aea7-006097b01411 | dplay8.h |
| IID_IDirectPlay8Client | 5102dacd-241b-11d3-aea7-006097b01411 | dplay8.h |
| IID_IDirectPlay8Server | 5102dace-241b-11d3-aea7-006097b01411 | dplay8.h |
| IID_IDirectPlay8ThreadPool | 0d22ee73-4a46-4a0d-89b2-045b4d666425 | dplay8.h |
| IID_IDirectPlay8NATResolver | a9e213f2-9a60-486f-bf3b-53408b6d1cbb | dplay8.h |
| CLSID_DP8SP_IPX | 53934290-628d-11d2-ae0f-006097b01411 | dplay8.h |
| CLSID_DP8SP_TCPIP | ebfe7ba0-628d-11d2-ae0f-006097b01411 | dplay8.h |
| CLSID_DP8SP_SERIAL | 743b5d60-628d-11d2-ae0f-006097b01411 | dplay8.h |
| CLSID_DP8SP_MODEM | 6d4a3650-628d-11d2-ae0f-006097b01411 | dplay8.h |
| CLSID_DP8SP_BLUETOOTH | 995513af-3027-4b9a-956e-c772b3f78006 | dplay8.h |
| CLSID_DirectPlay8Address | 934a9523-a3ca-4bc5-ada0-d6d95d979421 | dpaddr.h |
| IID_IDirectPlay8Address | 83783300-4063-4c8a-9db3-82830a7feb31 | dpaddr.h |
| IID_IDirectPlay8AddressIP | e5a0e990-2bad-430b-87da-a142cf75de58 | dpaddr.h |

UNKNOWN (no binaries): runtime DLL identities/exports, activation/registration, protocol wire format, provider/NAT behaviour, voice runtime. See EV-012.
