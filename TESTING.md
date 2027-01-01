# План проверки IP / PORT Scanner

**Область:** [Windows v0.5.0 Preview 1](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/preview-windows-v0.5.0-1) — исходная матрица D-01–D-20; последним публичным prerelease остаётся [Windows Preview 2](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/preview-windows-v0.5.0-2). Приёмка backend ведётся отдельно по [B.6](qa/acceptance/windows-backend-b6.md); стабильная v0.4.0 остаётся доступна. Windows x64 — основной сценарий; Linux/macOS отложены до стабильного релиза. [Пошаговая матрица D-01–D-20](qa/acceptance/windows-v0.5.0-preview-1.md) дополняет W-01–W-15. Этот файл является **планом проверки**, а не подтверждением, что каждый ручной сценарий выполнен.

## 1. Автоматические проверки

Запуск из корня репозитория:

```bash
cargo fmt --all
python scripts/preflight.py
```

В `.github/workflows/ci.yml` обычный CI Windows-first: закреплённый Rust 1.100.0, независимый MSRV 1.95.0, Clippy, тесты, steady/live Performance QA, locked build, аудит зависимостей и Quality Gate. Linux/macOS — отдельный Cross-platform Acceptance на точном SHA перед стабильным выпуском. Файл `scripts/check_docs.py` проверяет относительные ссылки в Markdown **офлайн**, без сетевых обращений. Для релизов отдельно выполняется `.github/workflows/release.yml` (включая macOS Intel).

## 2. Матрица функциональной приёмки Windows

| ID | Действие | Ожидаемый результат | Статус |
|---|---|---|---|
| W-01 | Скачать Windows ZIP и `SHA256SUMS.txt`, сверить хэш через PowerShell | Полное совпадение контрольной суммы ZIP | Ручная проверка |
| W-02 | Первый запуск на Windows 10/11 x64 без прав администратора | Окно открывается; нет аварийного завершения | Ручная проверка |
| W-03 | Несколько раз открыть `Services database`, `Load file`, `Reset` | Нет падений; старые имена сервисов в ранее найденных результатах не искажаются | Ручная проверка |
| W-04 | В `Exclude targets` добавить IP, CIDR и диапазон; разрешить DNS-цель | Исключённые IP не попадают в TCP/UDP-пробы; неверное правило блокирует Start | Ручная проверка |
| W-05 | TCP по разрешённым тестовым IP и портам; выбрать интерфейс | Корректные `Open` и RTT; ошибки подключения агрегируются | Ручная проверка |
| W-06 | UDP по разрешённым тестовым портам | `Open|Filtered` остаётся неоднозначным; для него RTT не показан как измеренный | Ручная проверка |
| W-07 | Включить `Resolve reverse DNS` для адресов с PTR и без PTR | Корректно меняются счётчики resolved/no-name/error, без блокировки GUI | Ручная проверка |
| W-08 | Настроить мягкий порог PTR 500–30000 мс и проверить медленный DNS | Появляется предупреждение, но **не** ложное сообщение об отмене DNS | Ручная проверка |
| W-09 | Включить `Read local ARP / NDP cache` | Показан MAC только из системного кэша; не выполняются активные ARP/NDP-пробы | Ручная проверка |
| W-10 | Проверить IPv6 link-local на двух интерфейсах с совпадающими IP | Отображается неоднозначность; произвольный MAC не присваивается | Ручная проверка |
| W-11 | Импортировать официальные IEEE MA-L, MA-M, MA-S CSV | UI реагирует на действия; категории и производители определяются по более специфичному префиксу | Ручная проверка |
| W-12 | Закрыть/открыть программу после импортов | Локальный кэш IEEE восстановлен без загрузки из сети | Ручная проверка |
| W-13 | Импортировать испорченный CSV, затем `Reset OUI`, перезапустить | Ошибочный CSV не портит кэш; Reset удаляет сохранённые реестры | Ручная проверка |
| W-14 | Экспортировать CSV/JSON/HTML, открыть HTML офлайн | Нет ошибок; HTML экранирует опасные символы; метаданные OUI/PTR присутствуют при наличии | Ручная проверка |
| W-15 | `Flat` ⇄ `Group by Host`, сортировка/фильтр, 850+ уникальных узлов в контролируемом тесте | Не теряются фоновые запросы, интерфейс не зависает | Ручная проверка |

**Примечание по W-15:** не следует создавать массовый сетевой трафик в производственной сети, особенно АСУ ТП. Используйте эмулятор/лабораторную сеть и заранее согласованный интервал.

## 3. Что сохранять в отчёте об испытаниях

Укажите версию и SHA ZIP, Windows build, тип сети (без раскрытия конфиденциальной топологии), включённые опции, диапазон целей (обезличенно), ID сценария, фактический результат, время/воспроизведение, скриншот интерфейса, диагностическое сообщение. Для аварий фиксируйте `perfmon /rel` и код исключения; подробности в [OPERATIONS.md](OPERATIONS.md). Не прикладывайте секреты или чувствительные сетевые дампы.

## 4. Критерии допуска к следующему релизу

- CI успешен на актуальном commit SHA, Rust 1.95, Clippy и тесты зелёные.
- Все обязательные Windows-сценарии W-01–W-15 и D-01–D-20 выполнены либо явно отмечены как исключения с обоснованием; критичные P0/P1 блокируют приёмку.
- В `main` нет одноразовых release-скриптов, открытых серьёзных дефектов и непроверенных изменений.
- GitHub Release содержит четыре архива и полный `SHA256SUMS.txt`, хэши проверены; [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md).
- Приёмка в реальном OT-сегменте проводится **только после разрешения владельца сети**, отдельно от лабораторной проверки.


## ENG-01.A

Use the pinned Rust 1.100.0 toolchain and `--locked` for Cargo check/clippy/test/build. Run the cross-platform preflight in [ENGINEERING.md](ENGINEERING.md). After repeated Windows failures, 20k performance and 100k stress tests are executed sequentially in separate processes via `python scripts/preflight.py --tests-only`; exact test discovery is required. The 20k test logs five fixed warm-up frames (including cold start) separately, then measures all 60 steady-state frames with mean <16 ms and P95 <25 ms unchanged. Cold-start times are not subject to those steady-state gates. The 100k functional assertions are unchanged. Optimized-profile benchmarking, more scenarios and JSON metrics remain ENG-01.B. The MSRV check remains an independent locked build on 1.95.0.


ENG-01.B: the existing isolated debug tests remain unchanged; optimized matrix is excluded from functional test command and executed explicitly by scripts/performance.py with release profile. Exact test discovery and report validation prevent false positives. See [PERFORMANCE.md](PERFORMANCE.md). Engineering scripts have independent unittest coverage.


ENG-01.C2 adds headless projection equivalence against the previous full-rebuild algorithm across sort/filter/expansion transitions, stage-specific invalidation, and metadata update tests. The existing combined filters, host grouping, RTT, 100k and optimized scenarios remain mandatory. Steady-state optimized frames must not change any projection counter. See [PERFORMANCE.md](PERFORMANCE.md).


ENG-01.C3: independent SelectionState tests cover host independence, repeated observation IDs, stale IDs and invalid host transitions. App regressions cover sorting/filtering, live insertion, metadata invalidation, collapse, cache reuse, clear/new scan, failed spawn, host copy and endpoint command guards, and Ports boundary navigation. Existing keyboard, resize, navigation and load tests are adapted to the typed API; timing gates remain unchanged. Manual UI acceptance remains pending.


Live QA runs isolated in optimized mode; functional suite excludes this large matrix and verifies its presence. Python report validation rejects missing scenarios, lost observations, inconsistent queues or invalid metrics. New timing thresholds are diagnostic only. Export uses the same background writer via an extracted path-based entry point, avoiding a native file dialog in tests. Linux/macOS remain deferred.


DEC-020: D-01–D-20 выполняются последовательно, один сценарий за раз. UDP D-08 имеет отдельные проверяемые состояния и лабораторный сценарий; отсутствие ответа не означает закрытый или открытый порт. Все исходные статусы NOT RUN, результаты заполняются только по факту. D4 фиксирует дефекты и принятие исключений.

## UI-05.2.A — Layout Engine

See [UI_ARCHITECTURE.md](UI_ARCHITECTURE.md) for LA-01–LA-08. Unit tests exercise bounds, exact right/inline thresholds, no-selection/non-result routes, view-specific preferred widths and bounded inline inspector height. Existing shell, selection, 100k and performance tests remain mandatory. Native DPI and interactive resizing at 100/125/150/200% require real Windows evidence; do not mark manual acceptance PASS from CI.

## DISC-01.A (DEC-022)

The new domain library is covered by the existing `cargo test --locked --all-targets` functional suite. Tests cover scoped host identity (including unresolved contexts), stable session IDs, typed positive/negative/cache/name evidence, duplicate aggregation and out-of-order timestamps, MAC conflicts, bounded stores, default modes and no synthetic endpoints. No network calls or Npcap installation in A. See [DISCOVERY_ARCHITECTURE.md](DISCOVERY_ARCHITECTURE.md) for acceptance and HD-P01–10 planned cases. Existing 20k/100k and live performance gates are unchanged. IEEE staging script has offline unit tests; actual download and app import need Windows/internet evidence. Local Rust toolchain unavailable; exact-head CI required.

## ENG-02

[Development workflow](DEVELOPMENT_WORKFLOW.md): existing CI runs unchanged on preflight/ pushes and PRs. Candidate verification regressions cover latest exact branch/SHA, event and all five successful jobs. Preflight --fix-format is explicit and rechecks; existing CI --format-only remains read-only. Candidate checks do not replace independent PR CI or manual Windows tests.

## DISC-01.B.1–B.2 (DEC-024)

See [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md): pure tests for duplicate source IP, explicit adapter constraint, scoped IPv6, independent host contexts and bounded ID allocation; Windows-only read-only native adapter and IPv4 loopback route smoke tests. Manual route validation against Windows route/interface tables, multiple NICs/VPN, route change, IPv6 zones and unavailable route is pending; no active frames or packet capture in this increment. Existing CI and baselines unchanged; exact candidate and PR CI required.

## DISC-01.B.3–B.4

Regression checks for exact/ambiguous NPF adapter matching and scoped cache evidence without endpoints, including rejection of gateway/other adapter/exclusions. Native Windows cache smoke. Manual driver present/missing/denied and multi-NIC comparisons pending. See [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md). Existing Quality Gate and baseline unchanged.

## DISC-01.B.5–B.6 (DEC-026)

Offline tests for ARP/NDP solicitation and strict response parsing, checksum/hop limit, truncated ARP, target/exclusion/routed/own-address/broadcast rejection, timeout vs active response, cancellation evidence. No tests send frames on CI. Native manual cases have partial evidence; absence/denied, full multi-NIC, cancellation latency and sustained stability remain pending; record actual results per [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md). Existing performance baseline unchanged.

## B.6 practical test instructions

After successful candidate and PR CI, download `ip_port_scanner-x86_64-pc-windows-msvc` from the exact candidate run Artifacts. Extract ZIP. In PowerShell in the extracted directory run `.\ip_port_scanner.exe --backend-qa`. Ordinary startup tests existing TCP/UDP without Npcap. In QA mode use Inspect and Copy report, then enter a known authorized on-link target IP, optional local source, and Probe. Test IPv4/IPv6 separately; link-local IPv6 requires numeric zone from adapter list. Use an unused on-link address for timeout and request Cancel during a longer wait. Repeated manual single probes and different sources provide initial stability/multi-NIC evidence; full range comparison and global scheduling remain C/F. Missing driver, access errors and unsupported links must be reported, not converted to timeout. Record each case PASS/FAIL/BLOCKED/NOT RUN, exact SHA and Windows/Npcap versions; actual manual results are maintained in the backend acceptance record.

## B.6.1 QA Preview 2 (DEC-027)

[Acceptance record](qa/acceptance/windows-backend-b6.md). After exact candidate + independent PR CI, download Windows artifact, run `--backend-qa`. Verify clipboard against Notepad in both directions, including existing main-app copy actions and cut. Save TXT/JSON; compare counts, MAC and metadata, confirm cancellation to worker finish and no false evidence. Series: start with 10 known local gateway probes, then 100 at 100 ms interval if authorized; no automatic scan. Confirm timeout/error/cancel classification and sample count; duration stats include reply/timeout and exclude cancelled/errors. Native absence/permissions/multi-NIC remain explicit manual cases. No new performance threshold.

## DEC-029 stage 1 acceptance — planned scope and impact

| ID | Scenario | Evidence required |
|---|---|---|
| IMP-01 | Concurrency 31/32/33/255/256/257; targets 255/256/257; probes 9999/10000/10001; high overrides low | Unit tests |
| IMP-02 | TCP/UDP, port 161 from ranges, banners, original /16 after exclusions, /17, comment and DNS behavior | Unit/integration tests |
| IMP-03 | Timeout waves, extra bounded TCP banner read, UDP excludes banner wait | Unit tests |
| IMP-04 | Shared dispatcher, repeated start, cancel, changed draft, one-shot confirmation, unchanged active snapshot and results before confirmation | Mock scan tests |
| IMP-05 | Ctrl/Cmd+Enter high impact opens modal, Escape cancels; normal start/stop unaffected | Headless keyboard tests |
| IMP-06 | Semantic text contrast ≥4.5 on current panel/window surfaces in all 16 appearances; render both languages and themes at 880×560 | Theme/headless tests |
| IMP-07 | Windows native: compact/expanded summary, 880×560 and larger, both themes/languages, 100–200% DPI, mouse/keyboard confirmation and adaptive inspector | Manual, NOT RUN |
| IMP-08 | Existing locked CI tests, Clippy, optimized build, 100k virtualization and Performance QA | Exact-SHA candidate and independent PR CI |

No native network scan is required for the classifier tests; use controlled/local test inputs. CI is not evidence of manual Windows acceptance.

## DEC-029 stage 2 acceptance — informative status

| ID | Scenario | Evidence required |
|---|---|---|
| STAT-01 | Five-second window, warm-up, expiry during stalls, duplicate/regressing completions, zero rate and ETA | Deterministic unit tests |
| STAT-02 | Preparing/Started actual total, stop, terminal states, reset/new scan, clearing results while running | Mock scan and unit tests |
| STAT-03 | Distinct Open, Open\|Filtered, Closed (Refused), Timeout, separate unreachable and errors, RU/EN | Unit tests |
| STAT-04 | Width-priority removal and single-line geometry at 880/1180/1920 points; all 16 appearances and both languages | Layout and headless tests; existing contrast tests |
| STAT-05 | Windows native at 880×560 and larger, both themes/languages, DPI; stalled speed, ETA, cancellation, tooltip and narrow inspector | Manual, NOT RUN |
| STAT-06 | Existing locked Clippy, tests, optimized build and 100k Performance QA | Exact-SHA candidate and independent PR CI |

The rate is based on received progress, so event batching and UI stalls may distort instantaneous network throughput. No equipment test is needed for deterministic rate tests; native acceptance remains separate.


### DEV-03 acceptance (maintainer accepted, PR #44)

- DEV-03.1–03.2: grouped host/endpoint distinction and OUI tooltip, including long vendor names.
- DEV-03.3: Open and Open|Filtered distinct in both views; no new stored rows; neutral absent status reserved.
- Automated regression coverage: both tables' actual rendered status colors in RU/EN and Light/Dark; localized status hints including reserved neutral; long OUI chip elision and full localized tooltip text.
- DEV-03.4: initially collapsed, expand/collapse across filtering and view switching, reset on clearing results.
- DEV-03.5: selection, sorting, context actions and exports unchanged.
- DEV-03.6: RU/EN, Light/Dark, 880×560 and DPI manual checks.
- DEV-03.7: existing 100k virtualization, locked tests/Clippy and exact-SHA candidate/PR gate. Maintainer confirmed stage acceptance; individual native measurements were not supplied.


### POL-04 acceptance (maintainer accepted, PR #46)

- POL-04.1: Three ordered Discovery blocks on one scrollable screen; existing scope/status and identification controls retained.
- POL-04.2–04.3: Safe OT startup (32/1500), Standard (256/800), Fast IT (512/400), banners/SNMP off; Manual after tuning; preserve scope, port list, exclusions, interface and transport; no implicit scan.
- POL-04.4: UDP/161 disabled = one byte; enabled = existing 43-byte GetRequest; other UDP payloads unchanged. Loopback wire regression uses ephemeral local port. High impact only when UDP/161 selected and SNMP enabled (other existing reasons unaffected); stale confirmation rejected.
- POL-04.5: JSON v1 round-trip enabled/disabled; absent field clears previous opt-in and preserves numeric settings.
- POL-04.6: RU/EN, Light/Dark, compact 880×560, DPI; manually check controls, tooltip and current policy, including UDP transition and scroll reachability. Use authorized isolated targets only.
- POL-04.7: Exact-SHA candidate and PR CI, unchanged result/export/cancel behavior, existing 100k virtualization tests. Maintainer confirmed 7/7 checklist items on 2026-12-07; no individual measurements or additional DPI/field testing claimed.


### INS-05 acceptance (PASS; 2026-12-08)

Maintainer confirmed all seven checklist items for merged PR #47, 7/7 PASS with no remarks. This records the supplied acceptance, not a new independent Windows test run.

- INS-05.1: Overview / Ports / Evidence use the same selected host in Discovery and Devices; retain existing adaptive right or inline placement.
- INS-05.2: All stored observations of selected IP, including repeats and mixed states; counts and minimum measured RTT exclude silent UDP from RTT; no inferred identity. Storage overflow explicitly limits the summary.
- INS-05.3: Virtualized port list independent of table filter; select a retained observation by storage identity, view full selected details and banner, copy IP/MAC/name/service without changing scan state.
- INS-05.4: Source labels and states for PTR, ARP/NDP and OUI; distinguish missing, disabled, pending, soft overdue, failure and ambiguity; never infer a device model or validate an application protocol from a UDP response.
- INS-05.5: Selection and tabs survive sort/filter/mode/layout changes; new observations update the same summary; clear/rescan resets and removes stale data.
- INS-05.6: Native Windows visual checks in RU/EN, both themes, all palettes, 880×560 and DPI; long IPv6/vendor/banner strings; scroll reachability, inline height and clipboard.
- INS-05.7: Exact-SHA push and PR CI, retained 100k benchmark and no scanner, export, dependency or gate changes. Automated tests are not a substitute for manual acceptance.

### DEN-06 acceptance (pending)

- DEN-06.1: Central logical-point typography/spacing/control/row tokens; Standard retains prior metrics and default.
- DEN-06.2: Compact reduces density in all six sections, toolbar, status, results (flat/grouped), inspector and dialogs; no semantic color or width-policy changes.
- DEN-06.3: Settings → Appearance has RU/EN Standard and Compact choices; switching both ways applies live without restart; theme and palette remain independent.
- DEN-06.4: Schema v1 appearance file preserves Compact; legacy missing density defaults to Standard; Standard omitted; reset restores default; invalid settings follow existing error handling. Unified migration deferred to stage 7.
- DEN-06.5: Keep selection, scan draft, results, counters, active context and virtualized projections; no network or export changes.
- DEN-06.6: Manual Windows visual/keyboard acceptance: RU/EN, Light/Dark, eight palettes, both densities, 880×560 and DPI 100/125/150/200; inspect long IPv6/vendor labels, scroll reachability, row alignment, dialogs and restart persistence.
- DEN-06.7: Exact-SHA push and independent PR CI; retain existing 100k performance and Quality Gate; no dependency or lockfile changes. Manual acceptance remains separate.


### SET-07 acceptance (pending)

- SET-07.1: Fresh defaults Dark/Blue/Standard/English; unified schema 1 round-trip all 64 theme/palette/density/language combinations.
- SET-07.2: Migrate both legacy files, either missing, density absent or Compact; preserve originals byte-for-byte; unified values win on subsequent launch.
- SET-07.3: Corruption, invalid enum, unsupported version, oversized file and blocked directory; no automatic overwrite, explicit recovery preserves bytes, retry after access restored.
- SET-07.4: Live changes enqueue a serial worker; latest revision wins, quick changes and immediate normal close/reopen persist last accepted values. Check status during saving/failure.
- SET-07.5: Appearance reset preserves language; full reset restores defaults; retry and explicit recovery in RU/EN, themes/palettes/densities; verify native 880×560 and 100/125/150/200% DPI.
- SET-07.6: During an authorized test scan, change settings and reset; active scope, counters, results, filter, selection and scan draft remain intact. No extra network probes.
- SET-07.7: Exact candidate push and independent PR CI all five jobs each; existing functional/100k/optimized performance tests, no changes to dependencies/gates. Native manual acceptance remains separate.

Native DEN-06.1–06.7 acceptance is still unconfirmed despite PR #48 merge and successful CI.


## DISC-01.C.1 — CO-C1 acceptance (DEC-030)

| ID | Scenario | Evidence |
|---|---|---|
| CO-C1.1 | Unique session IDs, settings snapshot, non-reusable terminal state and one-shot preparation | Offline unit tests |
| CO-C1.2 | Shared scope excludes direct and DNS-resolved IPs, preserves order and deliberate scanner repeats; coordinator deduplicates its host scope, rejects excluded-only and cancelled preparation; existing scope limit | Unit tests, existing scanner regressions |
| CO-C1.3 | Same route reuses context; distinct route/unresolved contexts do not merge; exclusion and outside scope rejected; no host on registering a target | Offline unit tests |
| CO-C1.4 | Cancel, fail, complete, drop signal workers; wrong-session/late observation cannot mutate store; existing evidence retained | Offline unit tests |
| CO-C1.5 | Existing scan pipeline, UI, profiles, exports, 100k virtualization and performance thresholds retained | Existing full CI |
| CO-C1.6 | Five required exact-head candidate checks and independent PR CI | PASS — #227 and #228, 5/5 each |

No external network probes in C.1 tests; existing localhost DNS test also covers the shared exclusion path. Native Windows/B.6, DEN-06 and SET-07 acceptance remain unconfirmed; CI does not substitute for native evidence.

C.1 automated acceptance: six new regression tests passed, including shared exclusions and deliberate scanner repeats; both previous failing scanner cases passed on corrected head. [Candidate #227](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/48089016374) and [PR #228](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/48090169097) satisfy CO-C1.1–6 automated evidence for PR #50; no local Rust execution claimed. Manual native QA remains separate.

B.6.1: legacy documentation branch records 8/13 PASS including limited/prior recorded results, one partial; multi-NIC 1/4 prior recorded, series NOT RUN. Preserve provenance and remaining steps in [backend acceptance](qa/acceptance/windows-backend-b6.md). DEN-06 and SET-07 native acceptance still unconfirmed.

## DEP-01.4 — GUI migration acceptance

- Check that the locked graph contains one version each of eframe, egui and egui_extras. Verify the scoped font exception against the package and include the seven notices in the Windows artifact.
- Run the headless density-switch test and the virtual table stride regression with 100,000 rows at 880×560. Check both the functional and optimized performance jobs.
- On Windows, check Standard → Compact → Standard on both themes, all eight palettes, RU/EN and 100/125/150/200% DPI. Check both results views, scroll to selection near the end, sort, expand/collapse, resize columns, inspect host tabs and check the scope grids for clipping. Restart to verify settings and exercise legacy migration with disposable files. Record the build SHA, observed results and exceptions.

**DEP-01.4B — PASS, 8/8 (2027-01-01).** The maintainer reported no issues on Windows x64, main `0ff62017`, [CI #272](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/53109651961). See the [eight results, build checksums and remaining coverage](qa/acceptance/windows-dep-01.md). The full DEN-06 and SET-07 checklists remain open.
