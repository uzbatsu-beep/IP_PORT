# DISC-01.B — Network Context & Npcap Backend

DEC-024 approved 2026-11-29. Base 422a77bbe1e9c87b72f138f0cacdadc19eb6a381. All fourteen decisions approved; ENG-02 candidate CI before Draft PR, independent PR CI and explicit merge approval.

| ID | Approved requirement |
|---|---|
| NB-01 | Windows x64 first |
| NB-02 | Extended adapter data |
| NB-03 | Determine OS-selected route/context; distinguish observed packet egress |
| NB-04 | Dynamic Npcap runtime |
| NB-05 | Detect presence, version, availability and per-adapter capability |
| NB-06 | External installation; no driver in ZIP |
| NB-07 | TCP/UDP remains usable without Npcap |
| NB-08 | Native ARP/NDP cache |
| NB-09 | Active ARP/NDP only in approved scope |
| NB-10 | Bounded concurrency, deadlines, cancellation |
| NB-11 | Typed evidence to existing HostStore |
| NB-12 | Preserve ResultsStore, SelectionState, Performance Baseline |
| NB-13 | Mandatory ENG-02 Candidate CI |
| NB-14 | Staged B.1–B.6 |

## Work breakdown

| Stage | Deliverable | State |
|---|---|---|
| B.1.1–1.3 | Owned adapter model, Windows GetAdaptersAddresses, friendly/system names, LUID/indices, compartment, prefixes/zones, physical address, MTU, type/status/link speeds/gateways | Merged (#33) |
| B.2.1–2.3 | Route query, explicit source/adapter validation, Auto GetBestInterfaceEx then GetBestRoute2, session context registry, HostKey | Merged (#33) |
| B.3 | Dynamic Npcap presence/version, access and adapter matching, safe library search, missing/denied/unsupported capability diagnostics | Merged (#34) |
| B.4 | Read-only GetIpNetTable2 with native state, interface identity, scope/exclusions, validated MAC, typed cache evidence | Merged (#34) |
| B.5 | Scoped active ARP/NDP with verified response association, bounded tasks, deadlines and cancellation; no equipment writes | Candidate; native QA pending |
| B.6 | Windows driver present/absent/denied, multihomed route and native cache, active discovery lab acceptance | Automated tests added; manual NOT RUN |

B.1–B.2 are an isolated domain/backend library, not changes to current GUI or scanner. No new dependency, lockfile or CI change. B.3–B.4 and B.5–B.6 separate candidate increments. C owns scan sessions, scope validation and integration of response methods; D enrichment; E UI/projection/export.

## Technical policy

Use existing windows-sys IP Helper features, no packet transmission. GetAdaptersAddresses owns a bounded aligned output buffer with up to three retries. Preserve native physical address even if not a valid six-byte MAC (not vendor evidence). Scoped IPv6 link-local requires nonzero zone; current UI parser does not accept zones yet. Route lookup requires explicit source to be assigned to a unique adapter or explicitly selected adapter. Auto calls GetBestInterfaceEx then GetBestRoute2 on returned index; route/index/LUID/source validated against snapshot. Errors and stale snapshots are explicit; refresh/retry by future coordinator, never guess. This is a route snapshot, not proof of actual socket egress or host reachability. OS policy can change between queries. No network compartment switching.

ContextRegistry one instance per session; key comprises adapter LUID and compartment, OS source IP/zone, next hop (None for on-link). Destination IP in HostKey; metric not identity. Bounded monotonic IDs, resolved contexts reused, unresolved allocations distinct, no physical AssetId. Later C/E must use the same registry across methods and verify freshness; cache context association still pending. Caller supplies limit (propose existing 65,536 host scope); no silent eviction.

## Approved selector concept

Auto/manual preserved; list friendly name and IP/prefix; optional details MAC, type, MTU, send/receive link rate, gateways and interface indices. Native status separate from confirmed connectivity. Method capability indicators are independent (Windows cache, TCP/UDP, Npcap capture, active neighbor methods). No synthetic success from adapter presence. Missing Npcap is an explicit degraded mode. UI delivery coordinated with UI-05.2 and DISC-01.E.

## Acceptance

- NC-01 native adapter enumeration and owned metadata; compare on real Windows with Get-NetAdapter/Get-NetIPAddress.
- NC-02 auto/explicit route and source; compare Get-NetRoute/Find-NetRoute; route changes, disconnected NIC, VPN and multi-NIC.
- NC-03 duplicate source, explicit adapter, source mismatch, IPv6 zone and family validation; pure tests.
- NC-04 stable HostKey for equivalent context, separate contexts, unresolved IDs, capacity and HostStore compatibility; pure tests.
- NC-05 native Windows read-only adapter and IPv4 loopback route (Auto and explicit) smoke; no new network probes, no port scanner regression.
- NC-06 existing baseline, exact candidate and independent PR CI; no weakened gates.
- NC-07–09 later B.3–B.6: Npcap capabilities, cache provenance, active scope, timeout/cancel and lab proof.

Manual Windows cases NOT RUN. Local Rust toolchain absent; no local fmt, clippy, build or tests claimed. Candidate CI required.

References: https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getadaptersaddresses ; https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getbestroute2 ; https://docs.rs/windows-sys/0.61.2/windows_sys/Win32/NetworkManagement/IpHelper/index.html .

## B.3–B.4 candidate (DEC-025)

B.1–B.2 merged #33, main CI 46263747620 passed. B.3 uses absolute System32/Npcap/wpcap.dll, restricted DLL search, no global path changes or WinPcap fallback, required ABI exports, runtime version, exact NPF GUID matching, explicit worker-only diagnostic activation (non-promiscuous, snaplen 128, packet read timeout 100 ms), RAII cleanup, no frame reads or sends. Missing, loader/symbol errors, enumeration/adapter mismatch, permission denial, warnings, non-Ethernet and successful Ethernet activation are separate results. Activation success does not prove injection support. Opening may prompt elevation depending on installation; never auto-elevate. Packet read timeout is NOT a hard activation deadline. Hard cancellation/worker supervision is still required before runtime integration; B.5/C own active operations. No Npcap bundled or installed. New features only in existing windows-sys dependency, Cargo.lock unchanged.

B.4 reads native neighbor table, caps accepted table at 262,144 rows, uses owned typed observations (LUID+compartment/index, scoped IP, validated unicast MAC, reachable/stale/delay/probe/permanent). Incomplete/unreachable/unknown and invalid rows omitted with count. Native table is freed by RAII. HostStore bridge consumes existing resolved target and exclusion sets and per-target route snapshot; rejects wrong adapter, destination or routed next hop. No synthetic endpoint or active response from cache; fresh route association and session cancellation remain C. Own adapter MAC enrichment remains D. Existing binary still not wired to this backend. The UI remains unchanged until integration.

Manual Windows tests: installed/missing/access restricted Npcap, adapter mismatch, non-Ethernet, cache comparison Get-NetNeighbor, multiple NICs and routed targets. NOT RUN. No local Rust tools; exact Candidate CI required. See https://npcap.com/guide/npcap-devguide.html and https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getipnettable2 .

Native empty neighbor table (ERROR_NOT_FOUND or zero entries) is successful empty observation, not a backend error. Broadcast/multicast cache observations cannot be applied as unicast host evidence.

## B.5–B.6 candidate (DEC-026)

B.3–B.4 merged #34, candidate CI 46272925500, PR CI 46272930582 and main CI 46274163857 passed. Maintainer approved next increment. No automatic network activity in the existing binary.

| ID | Work item | State |
|---|---|---|
| B.5.1 | Validated ActiveRequest from resolved target/exclusion sets | Candidate |
| B.5.2 | ARP request and correlated reply codec | Candidate |
| B.5.3 | IPv6 Neighbor Solicitation/Advertisement codec | Candidate |
| B.5.4 | Adapter/route revalidation, strict reply correlation | Candidate |
| B.5.5 | Single outstanding probe per runtime, bounded receive wait | Candidate; session scheduler in C |
| B.5.6 | Cooperative cancellation, RAII cleanup | Candidate; hard native-call deadline not implemented |
| B.5.7 | Typed active evidence bridge to HostStore | Candidate |
| B.6.1 | Scope, codec and evidence tests without network | Added; candidate CI pending |
| B.6.2 | Windows with Npcap (ARP/NDP, permission and timeout) | NOT RUN |
| B.6.3 | Windows without Npcap, TCP/UDP unaffected | NOT RUN |
| B.6.4 | Multiple NICs, duplicate IPs, routed/IPv6 scope | NOT RUN |
| B.6.5 | Performance and stability under driver load | NOT RUN |

ActiveRequest rejects outside scope/exclusions, own address, multicast, loopback, unspecified, broadcast/network IPv4 (except /31-/32), non-on-link routes, source/interface mismatch and invalid MAC. Native probe re-reads adapter and route, compares with request and opens one exactly matched Ethernet adapter, non-promiscuous. One solicitation, no retries; receive polling uses pcap_setnonblock, 2 ms idle sleep, caller timeout >0 and <=5 seconds. No packet storage or arbitrary transmit API. The request uses existing resolved scope sets; C must supply authoritative scope and session lifetime. Reply validation checks Ethernet destination/source, ARP addresses and type, or direct IPv6 ICMPv6 NA with hop limit 255, solicited bit, target, checksum and matching link-layer option. Untagged Ethernet only; IPv6 extension headers, proxy responses with differing source, missing/ambiguous link option rejected. ARP/NDP are unauthenticated and same-source proxy responses remain possible. Not proof of physical identity. Timeout is negative evidence only; cancelled outcome creates no record. No synthetic endpoints.

No global concurrency or rate scheduler yet: mutable runtime serializes a single instance only. C must own a bounded worker and global budgets. Native DLL/adapter open, send, close and route query may block independently of receive deadline. No forced thread termination; cancellation is cooperative and may wait for driver return, and there is a check-to-send race. Before integration, validate cancellation and route changes on real Windows; reject late observations at coordinator session boundary. Npcap runtime is external; missing/unsupported leaves current TCP/UDP unchanged. No driver installation, release, changes to dependencies, scanner/UI, or gates in B.5–B.6. Local Rust toolchain unavailable. Candidate CI required before PR; native lab acceptance explicitly pending.

References: https://www.rfc-editor.org/rfc/rfc826 ; https://www.rfc-editor.org/rfc/rfc4861 ; https://npcap.com/guide/wpcap/pcap_setnonblock.html ; https://npcap.com/guide/wpcap/pcap_next_ex.html .

## B.6 Windows Backend QA Preview

Explicit `ip_port_scanner.exe --backend-qa` starts an isolated GUI in the same Windows binary. Inspect enumerates native adapters/cache and Npcap runtime/devices without active probes. Probe accepts one literal destination IP, optional source IP and 50–5000 ms receive timeout; numeric IPv6 zone supported. It uses the actual validated ActiveRequest, native probe and HostStore bridge. No automatic range scan; ordinary startup remains unchanged. Single background worker, cooperative Cancel, elapsed time and copyable report. Closing the app requests cancellation; native calls may still block until OS returns. Report includes private local addresses; redact before sharing externally. This tool is a candidate QA artifact, not a stable release or proof of acceptance. Use successful exact-SHA CI Windows build artifact first, public Preview only after merge and exact main gate.

## B.6.1 (DEC-027)

PR #35 merged, main CI 46279974896 passed. Initial manual evidence and defect registry: [qa/acceptance/windows-backend-b6.md](qa/acceptance/windows-backend-b6.md). QA-only series calls existing single-target probe unchanged, serial and bounded; stop on first backend error. No hard cancellation of native calls; measured UI cancellation to worker completion. Neighbor omission reasons preserve existing first-rejection order and total; no changes to acceptance predicate. Native Windows active backend B.7 deferred.

B.6.1 structured sample metadata preserves selected context; context changes are reported separately from same-context MAC disagreement.
