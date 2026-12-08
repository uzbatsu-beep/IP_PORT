# DISC-01.B.6 — Windows Backend QA acceptance

## Preview 1 evidence (2026-11-29)

Tested CI artifact from run 46278994909 at SHA 5231d5e961b3693bb6c8790926629581f33a1b90, PR #35 merged as 1cefb9dec1a08ef2a7a42d12b38a5aad3a4c1b54, main CI 46279974896 success. Evidence: maintainer screenshots in project conversation; no copied raw log because clipboard failed. Npcap 1.90 / libpcap 1.10.7, Windows version not supplied; Ethernet index 12, IPv4 /24. Private addresses omitted here except test category; no public raw network inventory.

| ID | Status | Evidence / remaining action |
|---|---|---|
| B6-00 | PASS | QA GUI opened |
| B6-01 | PASS | Npcap enumerated 5 capture devices; Windows 2 adapters; 13 cache observations (11 IPv4, 2 IPv6), 282 omitted initially; 117 ms inspect |
| B6-02 | NOT RUN | Actual Windows without Npcap; ordinary TCP/UDP and explicit missing diagnostic |
| B6-03 | NOT RUN | Restricted access configuration, no auto-elevation claim |
| B6-04 | PASS | ARP gateway Reply, expected MAC, Responsive; 8 ms probe, 11 ms total |
| B6-05 | PASS | IPv6 link-local NDP Reply, interface and scope 12, same MAC, Responsive; 9 ms probe, 13 ms total |
| B6-06 | NOT RUN | Distinct active NICs, route/source association |
| B6-07 | PASS | 5000 ms timeout; Cancelled, no evidence committed; 3916 ms probe, 3920 ms total; reaction time not measured |
| B6-08 | PASS | 1000 ms configured, TimedOut, NoResponse; 1008 ms probe, 1011 ms total |
| B6-09 | PARTIAL | Preliminary user-reported repeated probes, raw log unavailable; repeat with series report |
| B6-10 | NOT RUN | Full subnet comparison deferred to coordinator/integration F; single-target observations only in B.6 |

6/11 confirmed, one partial. No hard native call deadline, no sustained scheduler/performance acceptance. Preview 2 retest clipboard, reports and B6-07/09; remaining cases need actual suitable lab environment. No manual PASS inferred from CI.

## DEC-027 approved fixes

| ID | Requirement | Priority |
|---|---|---|
| QA-DEF-01 | OS clipboard for whole GUI; verify copy/paste/cut and existing quick actions | P1 |
| QA-DEF-02 | MAC hex in QA report | P3 |
| QA-DEF-03 | TXT and JSON report, explicit save result | P2 |
| QA-DEF-04 | Counts by first exclusion reason, sum equals omitted | P3 |
| QA-ENH-01 | Explicit serial single-target series, 1–1000, 50–1000 ms gap, default 10/100 ms | P2 |
| QA-ENH-02 | Min/Avg/Max/P95 nearest rank, reply and timeout probe-call durations; cancelled/errors excluded and separately counted; distinct MAC conflict | P2 |
| QA-ENH-03 | Cancel button to worker completion duration, not hard interruption or packet RTT | P2 |

Report metadata: build version, CI SHA (unknown for unsupplied local builds), UTC Unix milliseconds, interface/Npcap diagnostics in log, structured series samples and summaries in JSON. Export local only, user chooses path. No automatic upload; reports contain local network identifiers. Stop series on first backend error; remaining samples not run. One worker at a time; existing scope and native algorithm unchanged. Limits 32 runs or 2 MB log before next run; a single run may exceed the soft log threshold. Save and clear before next run. Missing driver/access and multihomed tests remain manual.

Preview 2: use exact successful preflight CI Windows artifact; no new public tag or stable release. Independent PR CI before acceptance of code; no merge without approval. Windows Native ARP/NDP B.7 explicitly deferred. See [NETWORK_CONTEXT.md](../../NETWORK_CONTEXT.md) and [TESTING.md](../../TESTING.md).

Structured samples also include Npcap version, source/destination, adapter LUID, compartment, interface index and local MAC. A changed context is reported separately from same-context MAC conflict. JSON serialization and disk write run on the save worker. Raw log preserves per-probe route details. The summary is not a physical-identity assertion.

## Preview 2 — maintainer evidence (recorded 2026-12-05)

Exact QA build SHA `a96c88f49de9487a73a93fe65393ff429737e511`, candidate run 46292770124; PR #36 merged. This is the QA artifact, distinct from public Windows Preview 2. Maintainer confirmed IPv4/IPv6 paste and Copy report. Inspect: 6 adapters, 9 capture devices, Npcap 1.82/libpcap 1.10.5; 12 accepted cache rows, 569 omitted (512 unsupported state + 50 invalid address + 1 invalid MAC length + 6 invalid MAC). Inspect 322 ms. Ethernet index 17 explicit local source and on-link gateway: Reply, expected MAC matches cache, Responsive, 19 ms probe call / 33 ms total. Four earlier stale-source attempts returned SourceNotAssigned without a sample. No raw IP/MAC inventory retained. Multiple enumerated adapters alone do not prove multi-NIC active probe acceptance.

| ID | Status | Evidence / next |
|---|---|---|
| QA-00 | PASS | QA launch |
| QA-01 | PASS | IPv4 and IPv6 paste |
| QA-02 | NOT RUN | Next: Ctrl+C to Notepad |
| QA-03 | NOT RUN | Ctrl+X |
| QA-04 | PASS | Maintainer explicitly confirmed Copy report |
| QA-05 | PASS (prior recorded status) | TXT export; original file not re-inspected in this audit |
| QA-06 | PASS (Inspect only, prior recorded status) | JSON export; original file not re-inspected |
| QA-07 | PASS | Hex MAC in copied report |
| QA-08 | PASS (Inspect) | Build SHA, UTC, interface and Npcap metadata |
| QA-09 | PARTIAL | Clear report |
| QA-10 | NOT RUN | Main app Copy IP:Port |
| QA-11 | PASS | Omission sum 569 |
| QA-12 | NOT RUN | Save error |

8/13 PASS including scoped and previously recorded results (the raw files were not independently re-inspected); not full acceptance. Multi-NIC 1/4 PASS per prior session status; other interfaces need active evidence. Series NOT RUN; B6-02/03 still pending, B6-10 deferred. Do not infer manual acceptance from CI. No new build required solely for ENG-03; dependency updates are in main, not in the tested artifact.


**Provenance:** recovered on 2026-12-08 from the unmerged documentation commit `663b88ce2782f3e08539c7b7f65d6afeb3c4a1a5`; candidate CI and PR #36 merge verified, historical user evidence is not a new execution. C.1 merge does not change the native acceptance status.
