# IP_PORT — принятые и отложенные проектные решения

Дата фиксации: **2026-11-21**. Статус: **продуктовое и архитектурное согласование**, а не завершённая реализация. Текущий стабильный выпуск — [v0.4.0](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/v0.4.0).

Этот реестр сохраняет явно согласованные решения и вопросы для следующего обсуждения. Не считайте запись в таблице задачей, автоматически разрешённой к разработке или слиянию.

## Утверждено

| ID | Решение | Практическое следствие |
|---|---|---|
| DEC-001 | IP_PORT — компактное кроссплатформенное приложение с локальным хранением, быстрым сканированием, инженерной идентификацией, историей изменений и контролируемыми методами проверки IT/OT-инфраструктуры | Не превращать IP_PORT в тяжёлую SCADA, облачный сервис или агрессивный массовый сканер |
| DEC-002 | **Универсальная карточка устройства утверждена** как центральный объект UI | Разделы: обзор, интерфейсы/протоколы, компоненты, история, диагностика/источники; отраслевые расширения без новых несвязанных экранов |
| DEC-003 | **Модель данных нового поколения утверждена** на концептуальном уровне | `Asset`, `DeviceIdentity`, `NetworkInterface`, `LogicalDevice`, `ServiceEndpoint`, `Observation`, `DeviceRelationship`, `ScanSession`, `DeviceProfile`, `IndustrialProtocol`; конкретная SQL-схема отдельно |
| DEC-004 | **Многоканальная идентификация устройств** — ключевое направление, особенно для АСУ ТП | Разделять импортированные описания, наблюдения, сведения мастера/шлюза, подтверждение протоколом и ручную верификацию; не считать порт доказательством модели |
| DEC-005 | **Модульная архитектура следующего поколения согласована** | UI/egui → контроль области/диспетчер задач → discovery/enrichment/passive import → локальное хранилище активов → отчёты/интеграции |
| DEC-006 | **Обновлённый концептуальный roadmap v0.4.1–v0.8.x согласован** | Этапы: стабилизация; история/карточки/diff; расширенное обнаружение; промышленная идентификация; расширяемость. Очерёдность отдельных PR ещё не согласована |
| DEC-007 | **Сейчас не разрабатывать отдельный большой OT Safety Policy Engine** | Сохранять уже имеющиеся scope/exclusions, управляемую нагрузку и явную границу read-only vs управление; вводить локальные ограничения по мере появления активных адаптеров |
| DEC-008 | Не фокусироваться на raw-SYN/массовых сканерах, автономных управляющих AI-командах, автоматическом исполнении потенциально опасных скриптов и тяжёлой инфраструктуре | Не включать в ближайший backlog без отдельного запроса |
| DEC-009 | Все распространённые промышленные семейства должны **представляться каталогом**, но «известен протокол» ≠ «реализован/испытан драйвер» | Обозначать уровни: Catalogued / Offline / Passive / Active-ID / Validated; не заявлять универсальный активный доступ к любому устройству |
| DEC-010 | 2026-11-26: UI-03, вариант C (Engineering Workbench) утверждён | Верхняя и нижняя панели, узкая вертикальная навигация с иконками, контекстная рабочая панель, центр Devices по умолчанию (Ports доступен), карточка справа; переключаемый RU/EN. Детализация — [UI_WORKSPACE.md](UI_WORKSPACE.md) |
| DEC-011 | 2026-11-26: UI-03.2 утверждён | Сворачиваемая векторная навигация: Discovery, Devices, Diagnostics, Knowledge Base, Reports, Settings; старт Discovery с Devices; сохранение языка; состояние сканера общее и не зависит от разделов. Начальный офлайн-каталог промышленной связи — [INDUSTRIAL_PROTOCOLS.md](INDUSTRIAL_PROTOCOLS.md) |
| DEC-012 | 2026-11-26: UI-03.3 утверждён | Двухуровневая Global Toolbar, общий типизированный диспетчер, профиль и экспорт, контекст активной сессии, смена темы, Ctrl/Cmd+O и Ctrl/Cmd+S; убрать дубли команд Discovery. |
| DEC-013 | 2026-11-26: UI-03.4 утверждён | General / Industrial / Custom; каталог пресетов по производителям, семействам и протоколам, единый Knowledge Service; существующий ScopePreview/InputCache — единственный валидатор; совместимость JSON v1; подготовка Windows v0.5.0. Пресеты не запускают сканирование и не подтверждают идентичность. |

| DEC-014 | 2026-11-26: UI-03.5 утверждён | Свёрнутые по умолчанию группы, виртуализация Devices/Ports, AND-фильтры, расширенные столбцы, единый выбор узла/порта, явная достоверность, нагрузочный тест 100000 результатов, плотность UI-05; аудит целостности каталога. |
| DEC-015 | 2026-11-26: ENG-01 утверждён | Rust 1.100.0 / MSRV 1.95.0, locked builds, preflight, CI/Performance QA, Cargo Audit/Deny, Dependabot, AGENTS.md, Quality Gate/Rulesets; выделить ResultsStore, ResultsProjection, SelectionState; этапы A–D перед UI-03.6. [ENGINEERING.md](ENGINEERING.md) |
| DEC-016 | 2026-11-26: ENG-01.C утверждён | C1–C4: инкапсулированное хранилище, staged projection, типизированный выбор и стабильные EndpointId, Live Performance QA; замена get_if_addrs отдельным PR. Windows-first CI; Linux/macOS сборки отложены до финальной приёмки и релиза. |
| DEC-017 | 2026-11-26: ENG-01.C2 утверждён | Вариант B, revision-based cache, поэтапная инвалидация, метрики и тесты эквивалентности; устранение повторных проверок поиска; UX preserve, Windows-first CI. C3 selection и C4 live QA отдельно. |
| DEC-018 | 2026-11-27: ENG-01.C3 утверждён | Typed SelectionState: None / Host(IpAddr) / Endpoint(EndpointId); сохранить выбор вне фильтра и при сворачивании, типизированные ограничения команд, Ports boundary navigation, регрессионные тесты и Performance QA, Windows-first, без редизайна. |
| DEC-019 | 2026-11-27: ENG-01.C4 утверждён | Вариант B, LIVE-01–11, расширенные JSON-метрики, baseline без новых временных барьеров, C4.1+C4.2 одним PR, C4.3 по измерениям. Windows-first и прежний Quality Gate. Запрошен Windows-релиз текущей версии 0.5.0 из проверенного main; существующая политика публикации не обходится. |
| DEC-020 | 2026-11-27: ENG-01.D утверждён | D1/D2/D3 preparation one PR, D4 after manual evidence; all Markdown and architecture audit, permanent baseline, mandatory Quality Gate ruleset verification, TECHNICAL_DEBT, sequential Windows acceptance D-01–20 with UDP diagnosis, no open P0/P1 at closure. Windows-first; no new timing barriers; Linux/macOS deferred until stable release. C4.3 discussion after D; no merge before approval. |
| DEC-021 | 2026-11-29: UI-05.2 approved | Keep Rust/egui/eframe; centralized layout; layered components; tokens and compact/standard density; separate GUI/application state; typed RU/EN; persistent layout; preserve 100k virtualization, Windows-first CI and performance baseline; A–G separate PRs. [UI architecture](UI_ARCHITECTURE.md). |
| DEC-022 | 2026-11-29: DISC-01 approved | HD-01–12; independent HostStore, context-aware host identity, bounded evidence, combined mode/all targets, native Windows + required external Npcap for full discovery, MAC/PTR/OUI default, manual and automatic IEEE updates/offline cache, retain conflicts/EndpointId/baseline, defer AssetId. Protocol detection only, no control or management. [DISCOVERY_ARCHITECTURE.md](DISCOVERY_ARCHITECTURE.md). |
| DEC-023 | 2026-11-29: ENG-02 merged (#32); candidate and PR CI passed | Preserve existing gates and Windows-first baseline; pinned local setup where available, explicit format repair, full candidate CI before Draft PR and exact-SHA evidence; no local execution claims or automatic merge. [Development workflow](DEVELOPMENT_WORKFLOW.md). |
| DEC-024 | 2026-11-29: DISC-01.B approved | NB-01–14: Windows x64; adapter/context/route; external dynamic Npcap with capability detection and degraded port scanner; cache and scoped active ARP/NDP; bounds/cancellation; HostStore; preserve results/selection/baseline; ENG-02; B.1–B.6 staged. Approved interface concept and cross-track sequence. [Network context plan](NETWORK_CONTEXT.md). |

## Windows Preview (реализовано PR #27, опубликован Preview 1)

По запросу выпуска Windows 0.5.0 подготовлен отдельный ручной prerelease workflow. Предложение требует проверки и согласования PR. Стабильный мультиплатформенный релиз и его барьеры не меняются.

## Изучить до внедрения

| ID | Предмет | Объяснение / решение для следующего обсуждения |
|---|---|---|
| STUDY-01 | Стандартные файлы устройств | GSDML/GSD, EDS (разные экосистемы), ESI, IODD; извлечение идентификаторов и характеристик офлайн с последующей корреляцией с фактическими наблюдениями. [Подробнее](DEVICE_DESCRIPTIONS.md) |
| STUDY-02 | Технологический вектор 2026 | OPC UA FX, PA-DIM, VDA 5050 v3 и Asset Administration Shell; разделять готовые стандарты, стадии внедрения и будущие возможности IP_PORT. [Подробнее](INDUSTRY_TRENDS_2026.md) |

## Открытые решения — специально отложены

**Ниже ни один вариант не утверждён; не задавать вопросы повторно до возвращения к планированию первого практического этапа.**

| ID | Вопрос, который предстоит согласовать |
|---|---|
| OPEN-01 | Что является единицей инвентаризации: физическое оборудование, логический узел, компонент и как их связывать с постоянным AssetID |
| OPEN-02 | Правила подтверждения типа и модели: что наблюдается, что предполагается, что подтверждено протоколом и оператором |
| OPEN-03 | Какие методы идентификации внедрять первыми: офлайн-каталог/парсеры, пассивные данные или адресные read-only запросы |
| OPEN-04 | Представление топологии: сетевые интерфейсы, L2-соединения, производственная иерархия, связь через шлюз/мастер |
| OPEN-05 | Физическая схема SQLite, миграции, политика хранения истории и объёмы данных |
| OPEN-06 | Структура каталога производителей/серий/протоколов, обновления и источники описаний |
| OPEN-07 | Порядок конкретных PR и версии для первых промышленных адаптеров |
| OPEN-08 | Детальная приоритизация пяти практических направлений: Scan History, Scan Diff, Device Identity, расширенное Discovery и SNMP/Topology |

## Что это не означает

Согласование концепции **не разрешает автоматически запускать активные запросы** в производственной сети, объявлять неизвестное устройство подтверждённым PLC, менять код без отдельного плана или публиковать релиз. Сведения из офлайн-файлов — описание *типа*, а не доказательство физического присутствия конкретной единицы оборудования. Все будущие изменения проходят обычный PR и CI.

Связанные документы: [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](ARCHITECTURE.md), [DEVICE_DESCRIPTIONS.md](DEVICE_DESCRIPTIONS.md), [INDUSTRY_TRENDS_2026.md](INDUSTRY_TRENDS_2026.md).

## DEC-025 — 2026-11-29 preview findings and B.3–B.4 approval

Maintainer approved all nine ROADMAP findings, one embedded vector icon library without runtime internet, typed protocol responses in D, existing cross-track sequence, and B.3–B.4 under ENG-02. See [ROADMAP.md](ROADMAP.md) and [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md). No scope extension to equipment control; no merge before review.

## DEC-026 — DISC-01.B.5–B.6 authorization

2026-11-29: maintainer approved active ARP/NDP and Windows backend QA per DEC-022/024/025 under ENG-02. Detailed B.5.1–7 and B.6.1–5 in [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md). Candidate design: one outstanding target per runtime, non-promiscuous capture, one request, strict scope and reply association, cooperative cancellation. Global scheduling/hard native-call limitations remain open; no release or merge without approval.

## DEC-027 — DISC-01.B.6.1 QA Tooling & Acceptance Improvements

Maintainer approved QA-DEF-01–04, QA-ENH-01–03, report build metadata and recording existing B.6 evidence, Windows QA Preview 2, unchanged network algorithms and ENG-02, no merge before review. See [qa/acceptance/windows-backend-b6.md](qa/acceptance/windows-backend-b6.md). Native ARP/NDP alternative B.7 deferred; no Npcap redistribution. Candidate artifact only, no public release.

## DEC-028 — ENG-03 targeted infrastructure improvement

2026-11-30: maintainer explicitly limited ENG-03 to one targeted infrastructure PR and directed future work toward product functionality rather than tooling for its own sake. Reuse current CI; early pinned Rustfmt/locked metadata diagnostics and review-only repairs; existing Windows compiler checks, all gates and release constraints unchanged. Repository cleanup completed, auto-delete merged head branches enabled. No new standalone workflow, local setup requirement, dependency updates, performance gate changes or app code. Next: QA Tooling Acceptance, Multi-NIC Acceptance, serial tests, then discuss DISC-01.C. See [DEVELOPMENT_WORKFLOW.md](DEVELOPMENT_WORKFLOW.md). No merge without explicit authorization.

## DEC-029 — 2026-12-07 prioritized engineering workspace

Maintainer approved seven sequential UI PRs (scope/impact, status, host rows, three-step Discovery/policies, inspector, tokens, unified settings). This supersedes the UI execution ordering of DEC-024/028 only; outstanding native QA and DISC-01.C–F obligations are retained, not marked complete. Each stage requires separate review and CI, no automatic merge or advance. Preserve scanner logic except the explicitly approved UDP/161 SNMP payload flag in stage 4; no new dependencies without approval, preserve virtualized 100k results, 880×560 layout, RU/EN, both themes and all palettes, minimum 4.5:1 text contrast, locked Clippy/tests and existing gates.

Stage 1 semantics: existing validated planned scope after explicit IP exclusions; DNS may change the final count and impact. Original IPv4 /16 is a high-impact reason before exclusions (not inferred from equivalent ranges). High if concurrency >256, UDP/161 SNMP payload, original /16, or planned probes >10,000; otherwise Low only for TCP, concurrency ≤32, banners off and ≤256 planned targets; Medium otherwise. High requires one-shot confirmation of the exact draft through the shared UI command, including keyboard. Estimate uses timeout waves, TCP banner read timeout including optional extra bounded HTTP title read; excludes DNS, socket writes and scheduling, not a hard upper bound. Active summary preserves the approved input snapshot; no network activity in classifier or additional safety engine. Low is not a guarantee of safe OT operation.

Stage 2 semantics: status reflects UI-observed scan lifecycle (including preparing before Started, cancelled, failed and completed), actual resolved total after Started, percentage, rolling five-second completion throughput and ETA only while scanning with a positive rate. Warm-up uses time since Started, capped at five seconds; samples are event-drain deltas, not socket timestamps or stored rows. Closed maps to Refused only; Open|Filtered, timeout, unreachable and errors are distinct. Single-line segments are removed from the right by measured width; full details and last operation message remain on the state tooltip. No scanner changes.


### Stage 3 approval — DEV-D01–D05 (2026-12-07)

- DEV-D01: hierarchical host → ports.
- DEV-D02: compact OUI chip, full owner in tooltip; no manufacturer inference.
- DEV-D03: unchanged result membership; neutral gray presentation reserved for absent observation, not a new stored state.
- DEV-D04: initially collapsed hosts; expansion persists within the current session.
- DEV-D05: DEV-03.1–03.7 in one PR. No additions; no merge before review.


### Stage 4 approval — POL-D01–D06 (2026-12-07)

- POL-D01: Three blocks on one Discovery screen: scope (interface, targets, exclusions); ports and transport (TCP/UDP, General/Industrial/Custom, presets and ports); policy and settings. Retain scope/status summary and host identification.
- POL-D02: Presets change only concurrency, connection timeout, banners and SNMP. Manual retains values; editing any tuning control selects Manual. The existing UDP transition reduction (>64 to 32) also selects Manual if it changes a value. Presets never change scope, ports, transport or exclusions.

| Policy | Concurrency | Timeout (ms) | Banners | SNMP |
|---|---:|---:|---|---|
| Safe OT | 32 | 1500 | Off | Off |
| Standard | 256 | 800 | Off | Off |
| Fast IT | 512 | 400 | Off | Off |
| Manual | User values | User values | User values | User values |

- POL-D03: Safe OT on fresh startup; not a guarantee of OT safety. Fast IT is High under existing impact rules.
- POL-D04: Explicit SNMP opt-in, off by default. UDP/161 off uses existing generic one-byte payload; on uses existing v2c GetRequest with community public. Other probes unchanged. High impact when the flag is on and UDP/161 is selected. Include the flag in the immutable launch/confirmation snapshot.
- POL-D05: Optional boolean `snmp_probe` in JSON profile v1; absent means false, even after an enabled profile. Preserve existing profile values and load as Manual. False omitted on save; older strict readers may reject profiles with the new true field.
- POL-D06: POL-04.1–04.7 in one PR; no additions or merge before review. Preserve result store, exports, cancellation, dependency graph and gates.


### Stage 5 approval — INS-D01–D07 (2026-12-07)

- INS-D01: Host Inspector with Overview / Ports / Evidence tabs. Overview shows observed IP, PTR, MAC, OUI owner, known cache adapter records, retained observation counts and minimum measured RTT. Ports lists all retained observations for the selected IP, including repeats; selected endpoint shows service, state, RTT and banner.
- INS-D02: All current-session retained observations, independent of main table filters. One authoritative ResultsStore; append-only IP index and counters, cleared with the store; no full scan per frame. Virtualize the inspector's port list.
- INS-D03: Explicit sources and states; distinguish TCP connect, UDP reply, silence, port dictionary, scanner service evidence, PTR, OS ARP/NDP cache and IEEE OUI. UDP replies do not validate application protocols. Missing, disabled, pending, overdue, error and ambiguous states only when supported by data; settings from the immutable scan context, not edited draft. No model or physical identity inference.
- INS-D04: Keep existing right/inline width policy and bounded inline height; tab selection shared across placement.
- INS-D05: Copy IP, MAC, hostname and service only when available; retain common endpoint selection and command guards.
- INS-D06: Read-only presentation of already collected observations and metadata. No new network traffic, dependencies, profile/export schema changes, active discovery, or Asset identity.
- INS-D07: INS-05.1–05.7 one PR, candidate CI plus independent PR CI; manual Windows acceptance before sign-off, no merge without explicit approval.

### Stage 5 acceptance — INS-05 (2026-12-08)

Maintainer confirmed merged PR #47, INS-05.1–05.7: 7/7 PASS, no remarks.

### Stage 6 approval — DEN-D01–D06 (2026-12-08)

- DEN-D01: Standard / Compact; Standard default.
- DEN-D02: Unified design tokens, preserving Standard metrics. Compact affects typography, spacing, controls and virtualized row heights, not semantic colors.
- DEN-D03: Whole workspace across routes, navigation, toolbar, status, tables, inspector and dialogs. Existing adaptive width policy and minimum column widths remain intact.
- DEN-D04: Switch in Settings → Appearance, live without restart, independent of theme/palette; no changes to scan state or stored observations.
- DEN-D05: Preserve appearance JSON schema v1; optional `density` value, missing defaults to Standard, Standard omitted, Compact persisted. Existing reset restores default. Unified settings/migration deferred to stage 7.
- DEN-D06: DEN-06.1–06.7 in one PR; no additions and no merge before review. Preserve scanner, dependencies, profiles, export and gates.

Logical-point metrics: body/heading/monospace fonts 14/20/13 → 13/18/12; table/inspector rows 22 → 18; minimum control height 26 → 24; item spacing 6×4 → 4×3; button padding 8×4 → 6×2. No DPI scaling change.

### Stage 7 approval — SET-D01–D07 (2026-12-08)

Maintainer approved SET-D01–D07 and SET-07.1–07.7, no additions, one PR and no merge before explicit review. Stage 6 PR #48 merged; exact candidate/PR CI 10/10 and main CI #218 5/5, native manual acceptance remains unconfirmed.

- SET-D01: One typed `AppSettings` owner and versioned `settings.json` (schema 1) containing theme, palette, density and language.
- SET-D02: On absence of the unified file, load both legacy files independently, preserving valid values and defaults for missing fields. Migrate once; never modify or remove legacy originals. A valid unified file takes precedence.
- SET-D03: Read initial configuration before GUI startup. Serial background writes with coalesced snapshots and revision-aware completion; atomic same-directory replacement after sync. Drain accepted writes on normal shutdown; no disk waits during UI frames.
- SET-D04: Invalid, oversized or unknown-version files are not automatically overwritten. Show recovery status; retain valid legacy counterpart. Explicit recovery preserves an invalid unified file in a unique backup before replacement; fail without replacement if backup cannot be made. Read/access errors remain visible. No fallback to stale legacy values when a unified file exists but is invalid.
- SET-D05: One save status, retry and explicit recovery; separate appearance-only and all-settings reset. Live application and RU/EN labels.
- SET-D06: Only existing appearance/language preferences. No profile, scan input, session, history, layout persistence, scanner, export, dependency or gate changes.
- SET-D07: SET-07.1–07.7 one PR, exact-candidate and independent PR CI, native acceptance separate; no merge before explicit authorization.


### Stage 7 implementation status (2026-12-08)

PR #49 merged at `2fe45a8504147a609d598786a440f293858e4918`. Candidate CI #221 and independent PR CI #222 10/10; main CI #223 completed successfully. Native DEN-06 and SET-07 manual acceptance remain unconfirmed.

## DEC-030 — DISC-01.C.1 authorization (2026-12-08)

Maintainer selected DISC-01.C.1. Implement only the coordinator foundation per existing HD-01–12 and proposed CO-D01/02/06/07 as applicable to C.1. No inference of approval for C.2–C.6 implementation. No merge before review.

- CO-C1.1: Process-unique checked SessionId allocation; one immutable DiscoverySettings snapshot per session; Preparing, Running, Completed, Cancelled and Failed states.
- CO-C1.2: Reuse the existing target parser, DNS resolution and post-resolution exclusions in one shared library function. Preserve the scanner work list (including deliberate programmatic repeats); the coordinator deduplicates its own ordered host scope and enforces the existing 65,536 limit. Reject empty final scope. No second ScopePreview.
- CO-C1.3: One session-local ContextRegistry and HostStore; opaque observation target tickets bound to session and context. Reject wrong session, outside scope, invalid context and inactive state; no synthetic hosts/endpoints on target allocation.
- CO-C1.4: Cooperative cancellation with existing CancellationToken; terminal state immutable, late observations rejected at admission, drop signals workers. Timestamp receipt using monotonic session-relative milliseconds.
- CO-C1.5: Only scope extraction is used by the existing scanner; no port-probe algorithm, UI, policy, profile/export, dependency or performance gate changes. Method scheduling, fresh route validation, protocol-specific evidence, native ICMP, modes and live integration are later increments. No claim of hard native cancellation.
- CO-C1.6: Exact candidate and independent PR CI; native B.6 acceptance still required before activation of new methods. See [DISCOVERY_ARCHITECTURE.md](DISCOVERY_ARCHITECTURE.md).

### C.1 implementation and review evidence (2026-12-08)

PR #50 merged at `29e39a44d456e3daf95260628621dea5d77fe151`. Candidate [CI #227](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/48089016374) and independent [PR CI #228](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/48090169097) succeeded (10/10) at exact head `c50c1c360b7cefc927a4ff655e11afc889b95bd2`. Codex code review completed on that head with no findings. [Merged main CI #229](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/48094108751) also passed (5/5). The failed candidates #225 (deprecated atomic API) and #226 (two existing repeat-probe regressions) were corrected before #227; no gate or tests weakened. Implementation merged does not authorize C.2–C.6 or establish manual Windows/B.6 acceptance.
