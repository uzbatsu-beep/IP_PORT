# DISC-01 — Multi-Method Host Discovery

DEC-022, maintainer approval 2026-11-29. Base d529161f5cdcc2d1a10bbfd3a35e78c20c4e4051. Separate PRs A–F; no merge until review and explicit approval.

## Approved requirements

| ID | Decision |
|---|---|
| HD-01 | IP + NetworkContext, distinct network namespaces, never equate physical devices |
| HD-02 | Independent HostStore; ResultsStore remains single endpoint owner |
| HD-03 | Typed aggregated evidence |
| HD-04 | Combined default, independent Hosts and Ports modes |
| HD-05 | All targets by default; detected-only explicit opt-in |
| HD-06 | Windows native APIs + mandatory Npcap for full Discovery; external installation subject to license |
| HD-07 | Neighbor/MAC, PTR and OUI enabled by default in Discovery |
| HD-08 | Official IEEE MA-L/MA-M/MA-S, initial download, manual import/refresh and configurable automatic refresh, offline cache |
| HD-09 | Preserve conflicting observations, not last-write-wins |
| HD-10 | Host(HostId), preserve EndpointId and selection semantics |
| HD-11 | Preserve existing Performance Baseline and gates; HD-P01–10 additional |
| HD-12 | Defer persistent physical AssetId |

Scope is scanning and protocol identification only: no equipment control, configuration, management or protocol writes. Additional NetBIOS/mDNS/SSDP/SNMP/LLDP/DCP/EtherNet/IP/BACnet/OPC UA/Modbus capabilities are detection candidates only, not approved implementations or generic client features. Service name inferred by port is a candidate; validated response is protocol evidence. Active methods must use the approved resolved scope/exclusions and distinguish multicast/broadcast behavior; no implicit probes in A.

## Identity and ownership

SessionId is allocated uniquely by the future coordinator; HostKey is NetworkContextId + IpAddr. Resolved context includes adapter/route/IPv6 scope identity; unresolved contexts must have distinct provenance and never auto-merge with resolved or unrelated unresolved contexts. Source IP binding is not proof of egress adapter. HostId is session/index, stable across sorting/filtering. EndpointId stays session-generation/index in ResultsStore; logical EndpointKey (HostId, transport, port) and association index are E, not implemented in A. No fake port 0. Physical AssetId deferred.

A adds a pure library under src/hosts/ with an independent bounded store, monotonic session-relative timestamps, observation aggregation and settings contract. Binary not wired yet. Later coordinator owns cancellation/session lifecycle, validates resolved targets and supplies typed observations; no competing scope validator. HostInfoWorker/OuiRegistry remain existing components, migrate ownership intentionally in D/E. HostStore revision changes on accepted observations (including count/timestamp); later stage-specific projection revisions must not rebuild unrelated tables. A does not change current SelectionState or ResultsProjection.

Initial limits chosen for review: 65,536 candidate host records (existing scope limit), 64 distinct evidence keys per host, 262,144 distinct keys per session, bounded PTR name 1024 bytes. No new timing gates; measure memory and revise only with evidence. Duplicate observations update aggregate first/last/count even at capacity; invalid/overflow input rejected and counted explicitly, no partial record. No silent eviction. Distinguish candidate records with negative/name-only observations from discovered nodes. A presence is session summary, not live reachability. On subsequent integration display truncated evidence and dropped counts, do not present incomplete evidence as complete.

## Evidence rules

EF-01 ARP/NDP reply: active response plus MAC. EF-02 cache: observed only with valid unicast MAC and cache state, not fresh active response. EF-03 ICMP reply: positive. EF-04 TCP open: positive plus endpoint in existing ResultsStore later. EF-05 TCP refused: positive response evidence (potential intermediary), not open endpoint. EF-06 UDP response: positive, not automatic service/physical-device identification. EF-07 UDP timeout/open-filtered: no positive evidence, no RTT. EF-08 PTR: name only, not presence. EF-09 OUI: derived prefix owner, not presence or final equipment vendor (D). EF-10 differing MACs same key: preserve observations and flag discrepancy. EF-11 same MAC across IPs: do not merge. EF-12 same IP across contexts: separate IDs. Aggregate by typed evidence key with first/last/count, order-independent timestamps. Positive > cache > unreachable > no response > not tested; retain negative evidence and show method/timestamp, conflict independent. No "offline" conclusion from silence. LAA valid MAC but no authoritative vendor attribution.

## UI status and settings

Informative RU/EN labels: "Ответ получен / Response observed" with source and age; "В кэше соседей / Neighbor cache" with state; "Нет ответа / No response" with attempted methods; "Недоступен по сообщению сети / Unreachable reported"; "Не проверен / Not tested". Separate MAC discrepancy indicator and identity evidence. Distinguish confirmed open, refused, open-filtered and untested ports; no port count presented as zero if not scanned. Visible method settings: local ARP/NDP cache, active ARP/NDP, ICMP echo, port response evidence. Combined port scope all targets / detected only (warning: may miss silent hosts). Defaults represented in A, controls wired in C/E; existing UI presets independent. Diagnostics only; no active detection enabled by this PR.

## Windows backend and external data

B tests Windows GetIpNetTable2, route selection, active ARP/NDP and Npcap adapter mapping/capture capability. Npcap required for full approved discovery; missing/unsupported driver gives explicit degraded capability, existing port scanner remains usable. No redistribution of Npcap without appropriate permission; separate user installation from https://npcap.com/; verify license limits for enterprise deployment. No driver installation or package changes in A. Native ICMP in C. No Linux/macOS acceptance expansion.

IEEE public sources: https://standards-oui.ieee.org/oui/oui.csv ; https://standards-oui.ieee.org/oui28/mam.csv ; https://standards-oui.ieee.org/oui36/oui36.csv . Existing cache/import/longest-prefix lookup retained. A stages verified-format files via user-run helper; app automatic/manual refresh and first-use download in D. No CSV downloaded in authoring environment (DNS failure / web rejection); no bundled database or claims of fresh data. Before bundling, establish redistribution terms. Proposed refresh interval 7 days configurable/offline switch; no host data transmitted; retain valid cache on failure.

## Acceptance

A: unit/integration tests for context and session IDs, no synthetic endpoints, presence precedence, negative/name-only evidence, duplicate/chronological aggregation, MAC discrepancy/LAA, distinct contexts/IP, capacity and error counts, settings defaults; offline IEEE staging tests. Later: HD-P01 1k host-only; P02 10k host-only; P03 10k hosts + 100k endpoints; P04 concurrent ARP/ICMP/TCP; P05 metadata bursts; P06 duplicates; P07 conflicts; P08 cancellation; P09 view changes; P10 capacity. Existing exact-head CI, 20k mean <16 ms/P95 <25 ms, 100k virtualization, LIVE-01–11 and immutable historical baseline unchanged. Native Windows/driver/bench tests NOT RUN in A. No local Rust toolchain; CI required.

## DISC-01.B approved (DEC-024)

[NETWORK_CONTEXT.md](NETWORK_CONTEXT.md) records all NB-01–14, B.1–B.6, interface selector concept and acceptance. B.1–B.2 introduce a read-only library for Windows adapter snapshots and route queries, and a bounded session-local context registry using adapter LUID/compartment, source address including IPv6 zone, and next hop. Route lookup is OS evidence, not observed packet egress. No UI or scan lifecycle wiring, Npcap or new active requests in this candidate. Full Discovery still depends on B.3–E; no false host presence from route metadata.

## DEC-025 preview findings

See [ROADMAP.md](ROADMAP.md). D must enrich own adapter MAC, preserve source provenance, distinguish typed text protocol summaries from binary responses (HEX fallback), and confirm only supported validated protocol responses. No generic control or writes. E exact IP/CIDR/range filter alongside text. B.3–B.4 isolated capability/cache bridge described in [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md).

## DEC-026 — active neighbor backend

[NETWORK_CONTEXT.md](NETWORK_CONTEXT.md): single-target ActiveRequest, Npcap solicitation and strict reply parsing, typed active outcome and HostStore bridge. C must provide global scheduling, authoritative scope, session cancellation, route refresh and late-result rejection; B.6 native lab tests pending. No automatic activation in current binary.


## DEC-030 — C.1 coordinator foundation

`DiscoveryCoordinator` is the single owner of a session's immutable settings, resolved targets, context registry and host store. It allocates process-unique checked SessionIds. The existing scanner target parser/DNS resolver and exclusions are exposed through shared library modules (binary re-exports preserve imports); both paths call `scope::resolve_scan_targets`. Scope is resolved once before Running; exclusions apply after DNS. The shared function preserves deliberate repeated programmatic targets for the existing scanner. Only the coordinator deduplicates its own ordered host scope, preserving the first occurrence. Existing parsed IP scope is unchanged; explicit scoped IPv6 input is not added here. A per-session membership index is held by the coordinator only.

```mermaid
flowchart TD
    A[Preparing] -->|scope accepted| B[Running]
    A -->|resolution error| D[Failed]
    A -->|cancel| E[Cancelled]
    B -->|complete| C[Completed]
    B -->|failure| D
    B -->|cancel| E
```

Route snapshots for admitted IPs are validated by existing ContextRegistry and registered as opaque ObservationTarget tickets; unresolved allocations are distinct. Only the owner commits evidence through its HostStore. Wrong-session, outside-scope and inactive admissions fail before mutation; registering a target creates no host or endpoint. The context count uses the existing scope limit; HostStore retains its existing bounds and errors. Terminal outcomes preserve collected evidence. Completion/failure/drop signal outstanding workers; state distinguishes cancellation from completion even if the token is signalled. Cancellation is cooperative: the owner checks it at each admission boundary, not an atomic interrupt across a synchronous commit. Worker-provided freshness, route-change detection, per-method budgets, cancellation timing and protocol-specific admission are later work. No actual workers/probes are introduced. Evidence timestamps denote receipt, not wire times. Existing ResultsStore remains authoritative for endpoints. Mode and method flags are captured but not executed by C.1. No new GUI behavior or Npcap activation; B.6 native QA remains open.

**Implementation status (2026-12-08):** C.1 merged (#50), exact candidate and independent PR CI 10/10 PASS. No discovery workers, native ICMP, new active probes, endpoint association or GUI mode execution yet. Route freshness, B.6 QA and later increments remain open. See [ROADMAP.md](ROADMAP.md).
