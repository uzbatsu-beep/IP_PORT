# UI-03 — Engineering Workspace

## Approved decisions (2026-11-26)

- Variant C: Engineering Workbench, narrow vertical icon navigation, contextual left panel, central results, right device inspector, top global area and bottom status.
- Devices is the default view, Ports is an alternative; switchable Russian and English UI.
- Only actual functions are exposed. Future history, topology and protocol adapters are not empty navigation entries.
- Preserve UI-01 appearance settings and UI-02 shared components. No new GUI framework or dependencies.

## UI-03.1 scope

The existing IP-grouped results are the transitional Devices view, not a verified physical Asset or persistent inventory. Native startup selects Devices with Discovery controls visible. Discovery displays existing scan settings, Devices expands results by hiding the context panel, Settings displays the existing persistent appearance controls. Returning to Discovery retains inputs and scan state. Ports remains the flat result table. The internal App::default_state keeps the preexisting flat test baseline; App::new selects the agreed startup view.

The inspector reads the currently selected result and its cached hostname, MAC and OUI owner, if present. It reports absent/ambiguous observations and never infers device model from port number. Full card tabs, physical identity, evidence, components and history are UI-03.6 and subsequent functional stages.

At 1100 logical points or wider, the inspector is a right panel; below it, the same selected-host details are available in a collapsible region above the center results. Left panel resizing remains supported. More comprehensive docking and layout persistence belong to UI-04/UI-07.

RU/EN currently covers shell labels, not existing scanner controls, diagnostic messages, or exports; language selection is session-only until localization/preferences work is completed. English is the initial fallback. Icon glyph visibility and actual layout at Windows DPI settings require manual review.

## Acceptance

- CI: formatting, Markdown links, Clippy, MSRV, tests and optimized build on Windows; Linux/macOS acceptance before stable release.
- Headless tests: initial view, navigation preserves input/results/selection, rendering at 880, 1180 and 1920 points in both shell languages.
- Manual Windows acceptance: start and stop scans, select Devices/Ports, change appearance from Settings, return to Discovery, verify filter/sort/keyboard shortcuts and export. Check selection, narrow inspector, language labels and icon rendering in both themes and at 100–200% DPI.
- Existing grouped view is not virtualized for very large datasets; Ports retains the optimized table. Device-view virtualization is UI-03.5. No new network I/O or identities are introduced by the shell.
- UI-03.1 is not a finished redesign. Global action toolbar, full localization, full inspector and status detail follow the agreed stage sequence.


## UI-03.2 — Navigation

Six functional routes; Discovery at startup, grouped results by default. Navigation only changes route, never scanner state, view mode, filter or selection. Compact/expanded original line icons use egui painter. Non-result routes suppress result-specific keyboard commands; stop remains available while scanning. Full global toolbar follows UI-03.3. Language preference stored separately in workspace-language.json (schema 1), restored at startup; existing appearance.json unaffected. Shell and new route labels bilingual; full legacy translation follows UI-03.7. Expansion is session-only. Knowledge contains current OUI functions (disabled during active scan, as in Discovery) and the offline [industrial protocol catalog](INDUSTRIAL_PROTOCOLS.md). No network activity on route change.


## UI-03.3 — Global Toolbar

Approved two-level global toolbar and typed AppCommand dispatch. Start/Stop, profile load/save, CSV/JSON/HTML export, Settings and theme toggle share availability checks; toolbar and keyboard handlers use the same dispatch. Reports retains export shortcuts through dispatch. Discovery no longer duplicates these commands. Start requires valid input and no active scan; Stop requires active non-cancelled scan; profile commands are disabled while scanning or stopping; exports require results and no active export. Context labels distinguish active input snapshot from the next draft. Bind IP is the configured source address, not a guessed NIC name. Active scan status comes from the scan handle, not the status of an unrelated export. Ctrl/Cmd+O and Ctrl/Cmd+S respect text-field focus; other existing shortcuts remain. Quick-action changes of scan targets are disabled during active scans. No Pause/Resume, new network methods or changes to profile/export formats. Full localization and custom shortcuts remain later stages.

Acceptance: command guards, immutable snapshot, navigation and live result streaming, existing keyboard tests, all-platform CI; manually check toolbar layouts, file dialogs, profile round trip, export during active scan, and theme/palette preservation on Windows. The existing industrial knowledge catalog stays offline and unchanged (52 records, research backlog in [INDUSTRIAL_PROTOCOLS.md](INDUSTRIAL_PROTOCOLS.md)).


## UI-03.4 — Discovery Panel

General preserves existing presets; Industrial selects manufacturer, exact catalog family or protocol group and previews transport-specific port candidates; Custom exposes the editable port list. Switching modes, family or transport does not automatically replace ports or start a scan. Explicit Replace/Append actions apply the candidate list; no implicit protocol switching or new adapters. Loading JSON v1 selects Custom while preserving profile data; mode/category are session-only, not part of the profile format. Advanced settings are collapsible; source-IP selector, targets, exclusions, host enrichment and tuning remain supported. OUI and services management move to Knowledge Base, disabled during active scans.

Existing InputCache/ScopePreview is the only scope validator. Preview shows planned targets, names, excluded IPs, ports and probes separately from actual last/active counters. Timeout-only estimate is illustrative, not a guarantee; DNS, banners and overhead excluded. Active scan disables editing as before. The Knowledge Service shares the bundled catalog and read-only source summary; scanner behavior remains unchanged. Explicit reviewed allowlist excludes uncertain, configurable, L2, cyclic IO, trap destinations and ambiguous endpoints; UDP candidates use the existing generic probe, not a verified protocol adapter. See [INDUSTRIAL_PROTOCOLS.md](INDUSTRIAL_PROTOCOLS.md).

Version 0.5.0 is prepared in Cargo.toml and Cargo.lock. Windows Preview 1 and 2 are published prereleases; no stable v0.5.0 release yet. Test exact green CI artifacts for newer development changes; stable publication requires the existing SemVer tag workflow and acceptance.


## UI-03.5 — Results Workspace

Virtualized fixed-height host/endpoint rows, initially collapsed; separate host sort and existing port sort, horizontal scroll for narrow windows, AND filters, explicit reset, matching host and endpoint counts. Selected host/endpoint shares the existing stable result index; host-only selection suppresses endpoint actions. Expansion cached by IP; raw results and export remain unchanged. State/evidence labels distinguish UDP silence from Open and service verification from identity. OUI owner is not necessarily device manufacturer. RTT plot collapsed by default; Diagnostics still available. Density deferred to UI-05. Headless 100k endpoint/10k host stress checks bounded draw output and cache stability; existing 20k latency budget retained. Manual Windows DPI and UI acceptance required.

## UI-05.2.A — Layout Engine

The original 1100-point heuristic and fixed 240-point right inspector are superseded by the staged width policy in [UI_ARCHITECTURE.md](UI_ARCHITECTURE.md). Read actual available width after navigation and discovery. Preserve user resizing within current bounds; provide inline inspector when the right panel would consume preferred table space; no inspector without selection. Layout persistence is F, not A.

## DEC-029 / Stage 1 — scope & impact

The global toolbar adds an always-visible expandable planned scope line with hosts after explicit exclusions, ports, probes, timeout-based estimate and text/semantic impact. Invalid inputs retain placeholders rather than claiming Low. DNS names are counted provisionally and indicated in the summary and details. Original IPv4 /16 metadata is cached on target edits; the existing parser, cached exclusions and sorted port list remain authoritative. At stage 1 UDP/161 always had the existing SNMP payload; stage 4 replaces that behavior with explicit opt-in. Discovery shares the same estimate. The current plan assumes every probe consumes its timeout plus configured TCP banner wait (including optional extra bounded title read), grouped by effective concurrency; DNS, socket writes, scheduler and queue overhead are excluded. This is not a time guarantee or assertion of OT safety.

High impact opens a modal via the existing shared dispatcher for Start and Ctrl/Cmd+Enter; all applicable reasons are listed. Cancel, Escape or backdrop dismiss without starting or clearing results. Confirmation is one-shot and revalidates the exact draft snapshot; a changed draft must be reviewed again. Active toolbar uses an immutable plan snapshot, distinct from actual progress after DNS. No scanner, profile format or table changes. RU/EN, both themes and all palettes remain supported. Native 880×560 and DPI verification pending.

## DEC-029 / Stage 2 — informative status bar

The global bottom bar is a single measured-width line: scan state, completed/total and percent, observed probes/s, ETA, Open, Open|Filtered, Closed (Refused), Timeout, Unreachable, Errors and Stored in descending priority. At narrower widths low-priority segments disappear from the right; hovering the state reveals every segment, the last operation message and counter/estimate caveats. Preparation is distinct from scanning: the planned total may change after DNS and percentage is unavailable until Started. Cancelled and failed retain completed counters; new successful starts reset them. No ETA before Started, after stop or terminal events, or at zero speed. The rate uses completed event deltas in a five-second trailing window, warmed up from Started, and is UI-observed, not an exact network measurement. Clearing/filtering results cannot change outcomes. Toolbar, Discovery and Diagnostics reuse the same rate/ETA. RU/EN, current themes and palette semantic colors are retained. Manual Windows acceptance pending.


### DEC-029 stage 3 — DEV-03

Differentiate host rows (strong host address, compact OUI chip) and indented child endpoint rows. Both flat and grouped views share observed port status semantics: green Open, warning Open|Filtered, neutral absent observation reserved for future use. No new stored state. Reuse existing session expansion, selection, filtering and fixed-height virtualization. OUI is registry ownership, not verified device identity.


### DEC-029 stage 4 — POL-04

The single Discovery screen has three ordered blocks: scope (interface, targets, exclusions), ports and transport (TCP/UDP and General/Industrial/Custom), policy (Safe OT, Standard, Fast IT, Manual and advanced tuning). Existing planned scope/status and independent host identification remain. Safe OT (32/1500 ms) is the initial setting; Standard (256/800 ms) and Fast IT (512/400 ms) are explicit choices. Presets disable banners and SNMP and never alter scope, transport or port selections. Manual edits and profile loads select Manual. Selecting UDP retains the existing >64 to 32 concurrency reduction and marks Manual where it changes the setting. UDP/161 opt-in is visible in the policy block, disabled for TCP; the underlying flag is preserved across transport switches. Safe OT is reduced intensity, not a safety guarantee. Fast IT requires high-impact confirmation; enabled SNMP adds a High reason when UDP/161 is selected. Native layout acceptance remains pending.


### DEC-029 stage 5 — INS-05

Host Inspector is a read-only three-tab component: Overview (observed IP, cached identity hints and retained observation summary), Ports (virtualized list of all retained observations for selected IP, independent of table filters; selected endpoint details), Evidence (sources, states and limits). Use common session selection, not a second identity. Copy IP, hostname, MAC and service only when data exists; clipboard is explicit. Keep adaptive right or bounded inline placement; shared tab state resets on clear/rescan. No scanning is initiated by an inspector action. IP, port, MAC and OUI do not establish a physical model. UDP reply does not prove application protocol. Explicit cached enrichment status uses approved launch flags rather than subsequent draft changes. Native manual acceptance confirmed by maintainer for PR #47 (7/7 PASS, 2026-12-08).

### DEC-029 stage 6 — DEN-06

Settings → Appearance adds a localized Standard / Compact control. Standard preserves the existing logical-point metrics; Compact uses centralized typography, spacing, control, navigation and fixed row metrics. egui style applies across all routes, toolbar, status and dialogs; flat/grouped results and virtualized inspector share the density row token. Adaptive pane/column widths and semantic colors are unchanged, and OS DPI remains independent. A switch updates the current context and repaints immediately, without restarting or resetting scan/session state. The existing appearance schema v1 stores only nondefault density; missing values default to Standard, and appearance reset also resets density. Stage 7 owns the unified migration. Native manual acceptance pending.


### DEC-029 stage 7 — SET-07

Settings now uses one AppSettings owner, one versioned settings.json and one localized save status. Existing appearance controls retain their behavior; language, appearance-only reset, full settings reset, retry and explicit recovery use the same write path. Initial valid legacy values migrate once, leaving both originals intact; invalid input is never silently overwritten. Background writes preserve scan/session state and normal close drains outstanding requests. This does not persist layout, scan draft, filters, selection or history. Native acceptance pending.
