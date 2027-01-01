# Список изменений (Changelog)

Все заметные изменения в проекте **IP / PORT Scanner** документируются в этом файле.

Формат основан на [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/),
и проект придерживается [Семантического версионирования (SemVer)](https://semver.org/lang/ru/).

---

## [Unreleased]

### DEP-01.4 — GUI compatibility

- Record [DEP-01.4B Windows x64 acceptance](qa/acceptance/windows-dep-01.md) on 2027-01-01. All eight manual checks passed on `0ff62017` with no remarks.
- Upgrade `eframe`, `egui` and `egui_extras` together to 0.38.1. Map density spacing to the new table margins to preserve virtual row positions. Keep the same bundled font notices and scope the license exception to the verified package version.

### DEP-01.1 — Serde recovery
- Update `serde`, `serde_core` and `serde_derive` from yanked 1.0.229 to 1.0.230. Keep `serde_json` 1.0.157, profile v1 and settings schema 1 unchanged.

### DEC-030 — DISC-01.C.1: Discovery coordinator foundation
- Shared target resolution and exclusion path, session-local immutable settings/scope, checked unique IDs and typed lifecycle.
- Context-bound observation tickets, single HostStore owner, cooperative cancellation and rejection of late/wrong-session evidence; no new active network probes or GUI activation.
- PR #50 merged; candidate #227 and PR #228 passed all five checks each. Six new regression tests, prior scanner repeat-probe regressions, existing performance gates retained; native acceptance pending.
- Record PR #49 merge and successful main CI #223; native settings/density acceptance still pending.

### DEC-029 — Stage 7: Unified settings and migration
- Single typed settings owner and versioned settings.json for theme, palette, density and language; non-destructive migration from both legacy files.
- Sequential background persistence, revision-aware completion, retry, explicit safe recovery and separate appearance/full reset; live settings and scan session retained.
- Regression tests for migration, corruption, unknown schema, write failure, latest snapshot, reset and active session; Windows manual acceptance pending.
- Record stage 6 PR #48 merge and exact-head CI; native DEN-06 acceptance still pending.

### DEC-029 — Stage 6: Design tokens and density
- Standard/Compact logical-point token sets; retain existing Standard metrics and all semantic colors.
- Live localized density selector in Appearance, shared styles and virtualized table/inspector row heights; preserve adaptive widths and scan state.
- Compatible appearance JSON v1 optional density; Standard default and reset, Compact persisted; unified migration deferred.
- Stage 5 PR #47 maintainer acceptance recorded: 7/7 PASS, no remarks.

### DEC-029 — Stage 5: Host Inspector
- Three read-only tabs for observed host overview, all retained endpoint observations and explicit evidence/source status; adaptive right/inline placement and copy actions.
- IP-keyed derived index and counts, minimum measured RTT, virtualized port list independent of filters; no duplicate observation store or new network probes.
- Regression tests for missing/ambiguous evidence, selection, reset and host indices; stage 4 acceptance recorded from PR #46.

### DEC-029 — Stage 4: Discovery policies
- Three Discovery blocks, Safe OT startup (32/1500 ms), Standard (256/800 ms), Fast IT (512/400 ms) and Manual tuning; no implicit scope changes.
- Explicit UDP/161 SNMP opt-in, disabled by default; generic UDP fallback, high-impact confirmation and optional JSON v1 flag with legacy default off.
- Regression tests for policy settings, immutable launch confirmation, profile compatibility and loopback UDP payload.

### DEC-029 — Stage 3: host rows
- Differentiated virtualized host and endpoint rows, compact OUI tooltip, distinct observed statuses and session expansion; maintainer acceptance confirmed for PR #44.

### DEC-029 — Stage 2: status bar
- Single-line responsive scan lifecycle, resolved progress/percentage, five-second UI-observed probes/s and ETA; distinct outcomes and full details on hover.
- Preserve authoritative counters, scanner and result virtualization; reset rolling samples on new scan and terminal events. RU/EN, semantic palette colors and regression tests.

### DEC-029 — Stage 1: scope and impact
- Global planned scope summary with expandable details, timeout-based estimate including TCP banner waits, and semantic impact.
- High-impact one-shot confirmation shared by mouse and keyboard; exact draft revalidation, immutable active snapshot and DNS caveat.
- Preserve scanner, dependencies, profiles, exports, layout policy and virtualized results; add boundary, confirmation, contrast and headless tests.

### Dependency maintenance — 2026-12-04 and 2026-12-07 (#39–41, #45)
- Replace yanked pin-project-lite 0.2.17 with 0.2.19; ipnet 2.12.3 and action-gh-release 3.0.5. Upgrade serde_json 1.0.154 to 1.0.157 for RUSTSEC-2026-0649/0650. All merged with green final CI; policy unchanged.

### ENG-03 — targeted preflight efficiency (DEC-028, #38)
- Early pinned formatting and locked metadata checks in the existing CI; review-only diagnostic artifacts, no automated commits, all mandatory checks preserved.
- Document functionality-first scope and repository hygiene; no application changes.

### DISC-01.B.6.1 (DEC-027, #36)
- Restore clipboard, add local TXT/JSON QA report exports, hex MAC, omission counters, serial probe statistics and cancellation completion timing. Partial native acceptance recorded separately.

### DISC-01.B.5–B.6 (DEC-026, #35)
- Add single-target scoped ARP/NDP solicitation and response codec, explicit Npcap worker probe and HostStore evidence bridge.
- Document native driver QA and remaining cancellation/scheduling limitations. Existing binary unchanged.

### DISC-01.B.3–B.4 (DEC-025, #34)
- Add isolated dynamic Npcap runtime diagnostics and typed read-only Windows neighbor cache bridge.
- Record nine approved preview findings and future vector icons/typed protocol responses.

### DISC-01.B.1–B.2 — network context (DEC-024)
- Introduce owned Windows adapter snapshots, scoped addresses, read-only OS route queries and bounded session context IDs compatible with HostStore.
- Record approved B.1–B.6 and cross-track development sequence. No runtime scanner, GUI or Npcap activation yet.

### ENG-02 — development workflow
- Run existing CI on preflight/ candidate branches before opening PR; independent PR CI and release gates unchanged.
- Add pinned development setup, opt-in Rustfmt repair, exact-SHA candidate verification and regression tests.

### DISC-01.A — host domain model (DEC-022)
- Introduce session/context-scoped host identity, bounded HostStore and aggregated typed evidence with deterministic presence and MAC conflict derivation.
- Define discovery configuration defaults and modes independently of existing TCP/UDP behavior. No runtime activation, new network probes or driver dependency in A.
- Add an opt-in official IEEE download staging helper and offline validation tests; application refresh/cache integration remains pending.

### UI-05.2.A — Layout Engine (DEC-021)
- Centralize logical navigation and discovery geometry; choose inspector placement from actual remaining width and active table mode.
- Bound expanded inline inspector height; preserve existing selection, virtualized tables, scanner behavior and preference schemas.
- Add width-policy regressions and approved A–G architecture plan. Windows visual acceptance pending.

### UI-05.1 (#29)
- Consolidate toolbar, initial RU/EN labels, navigation density, vector refresh and conditional source IP editor; hide unselected inspector.
- Accept inclusive short IPv4 last-octet ranges through the existing parser, with preview/exclusion regressions. Full localization and manual UI acceptance remain open.

### ENG-01.D preparation (DEC-020)
- Reconcile engineering documentation with Windows-first CI and published Preview 1; retain exact-source steady/live baseline JSON, sequential Windows acceptance and technical debt. No runtime changes, new timing gate or completed manual acceptance claimed.

### Published Windows Preview 1 — 2026-11-26 (prerelease)
- Source commit `0c9108b5bc9e176963404e98ef2b00320adaefa4`; [Windows x64 Preview 1](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/preview-windows-v0.5.0-1). Contains UI-01–03.5 and ENG-01.A–C4.2 listed below; those changes are previewed, not released as stable v0.5.0. Stable v0.4.0 and its history remain unchanged.

### ENG-01.C4 — Live Performance QA baseline
- Add eleven deterministic live integration scenarios, test-only phase timing and queue/selection accounting, validated JSON report and artifact upload.
- Preserve existing timing gates; live timing is diagnostic until measured. Extract path-based export entry point for actual background export testing.

### ENG-01.C3 — Typed SelectionState
- Replace coupled selection fields with None / Host(IpAddr) / Endpoint(EndpointId), generation-checked resolution and explicit command guards.
- Preserve selection across projection changes and collapse; distinguish host/endpoint outside-filter warnings and use boundary navigation in Ports for host-only selection.
- Add selection and lifecycle regressions; no UI redesign, dependency or CI policy changes.

### ENG-01.C2 — Managed ResultsProjection
- Extract filtering, sorting, grouping and cached virtualized row projections from App; stage-specific invalidation and store/metadata revisions.
- Preserve stable endpoint ordering, host expansion, selection and current UX; remove duplicate ASCII search predicates.
- Add independent equivalence and cache regressions; report projection rebuild counters in optimized QA.

### Dependency maintenance — DNS resolver
- Adapt dns-lookup 4.0.2 typed resolver errors; preserve explicit absent name vs resolver failures, bounded native-code diagnostics and background lookup. Add deterministic Windows and platform-independent regressions.

### ENG-01.C1 — ResultsStore and Windows-first CI
- Encapsulate one authoritative result store, stable generation/index IDs, revision-based RTT cache, bounded overflow and owned export snapshots.
- Preserve index projection and selection pending C2/C3; add ID, clear, capacity and snapshot regressions.
- Windows-first routine CI and MSRV; retain audit/Quality Gate, manual Linux/macOS acceptance and exact-SHA cross-platform release gate.

### ENG-01.B — quality and performance pipeline
- Resolve initial Cargo Deny font-license finding with a proposed exact-package allowance and distribution of original upstream notices; retain security checks and report dependency diagnostics in CI logs.
- Add optimized eight-scenario performance QA with validated JSON and best-effort RSS; retain existing debug performance/stress gates.
- Add pinned Cargo Audit/Deny, license/source policy, weekly Dependabot and mandatory Quality Gate.
- Require successful exact-SHA main CI before release build; prepare Ruleset JSON without applying repository settings.

### ENG-01.A — engineering infrastructure
- Pin development/release Rust 1.100.0; preserve MSRV 1.95.0 and Cargo.lock; use locked Cargo commands.
- Add cross-platform preflight and regression tests; pin updated Node.js 24 Actions by verified upstream commit SHA.
- Add engineering and agent rules; plan separate performance, dependency and architecture stages. No scanner behavior changes.
- After repeat Windows timing failures, isolate both load tests in preflight/CI; record cold/warm-up frames separately, retain 60 steady-state samples and existing timing thresholds; report actual OS/architecture instead of hard-coded hardware.

### Изменено (PR #11 — аудит сопровождения)
- Удалён устаревший одноразовый workflow публикации v0.3.1; ограничены права release jobs, добавлены проверка тега/версии и полноты SHA-256 manifest.
- Добавлена проверка относительных ссылок во всех Markdown-документах в CI.
- Документация согласована с опубликованным v0.4.0, добавлены инструкции по проверке сборок, использованию IEEE OUI и диагностике Windows.

## [0.4.0] — 2026-11-20

**Первый публичный выпуск семейства v0.4.x:** [GitHub Release v0.4.0](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/v0.4.0), Windows x64, Linux x64, macOS ARM64/x64 и `SHA256SUMS.txt`. Код опубликован по проверенному тегу `v0.4.0`; перечисленные ниже изменения вошли в этот релиз.


### PR #9 — неблокирующая и сохраняемая база IEEE OUI
- Импорт и проверка официальных IEEE CSV вынесены из потока `egui` в фоновый поток с индикацией состояния.
- После успешной проверки файл копируется в локальный каталог данных IP_PORT; MA-L/MA-M/MA-S автоматически восстанавливаются при следующем запуске без сетевых загрузок.
- Каждая замена кэша выполняется через временный файл и резервную копию предыдущей версии с восстановлением после прерванной операции.
- Неверный CSV не изменяет ни текущую базу, ни ранее сохранённый реестр; ошибку можно увидеть в интерфейсе.
- `Reset OUI` удаляет сохранённые пользовательские реестры, возвращая компактную встроенную базу производителей.
- Добавлены тесты многофайлового восстановления, отказоустойчивой замены и восстановления после прерывания.


### PR #7 — IEEE OUI, интерфейсы и контроль времени PTR (v0.4.x)
- Подключаемые офлайн CSV-реестры IEEE MA-L (24 бита), MA-M (28 бит), MA-S (36 бит) с приоритетом максимально специфичного префикса; импорт каждого класса атомарен и ограничен 16 МиБ.
- Загрузка справочников в разделе Host identification с отображением количества записей и сбросом. Встроенные соответствия остаются резервным вариантом.
- Кэш ARP/NDP теперь учитывает сетевой интерфейс; для неоднозначного IP на нескольких адаптерах MAC не присваивается произвольно, а в подсказке видны кандидаты.
- Конфигурируемый порог предупреждения PTR (500–30 000 мс) в профиле сканирования; показываются активные и суммарные превышения.
- Это мягкий срок диагностики: заблокированный вызов системного DNS-резолвера не прерывается принудительно; текущий пул остаётся ограниченным двумя потоками.


### PR #6 — Windows MAC/OUI и диагностика PTR (v0.4.x)
- Для Windows чтение кэша соседей переведено с текстового `arp -a` на `GetIpNetTable2` (IP Helper API), доступны IPv4/ARP и IPv6/NDP без активного сетевого опроса или зависимости от локализации команд.
- Для каждого IP сохраняются состояние PTR (`Resolved`, `No PTR name`, `Resolver error`, `Disabled`), продолжительность запроса и диагностическое сообщение об ошибке.
- Интерфейс показывает счётчики PTR-результатов, ошибок получения кэша соседей, найденных MAC, выполненных запросов и длину ожидающей очереди.
- Введён повтор отправки запросов в ограниченную очередь (512): при кратковременной перегрузке уникальные хосты больше не теряются без уведомления.
- Добавлены тесты классификации PTR и обработки серии из 850 уникальных IP без сетевых запросов.
- Ограничения: системный PTR resolver может блокировать выделенный рабочий поток; MAC удалённых хостов и полное IEEE OUI-определение не гарантируются; link-local IPv6 на разных интерфейсах может иметь одинаковый IP.


### Стабилизация базы сервисов (PR #5)
- Удалена утечка памяти `Box::leak`: база сервисов владеет именами портов, а каждый результат сканирования хранит независимую копию имени сервиса.
- Загрузка внешнего справочника выполняется без удержания глобальной блокировки чтения/записи; после успешного разбора вся база атомарно заменяется.
- При ошибке импорта прежний справочник остаётся без изменений. Повторная загрузка заменяет предыдущие внешние переопределения, сохраняя встроенные сервисы.
- Входной файл базы сервисов ограничен 16 МиБ; сообщение об успешном `Reset` отображается в интерфейсе.
- Добавлены тесты повторных импортов, атомарности отказа и сохранения имён сервисов в уже собранных результатах.


### Исправлено — Windows: раскрытие Services database
- Устранено создание временного массива ~1 МиБ в стеке потока при инициализации справочника сервисов (`Box::new([None; 65536])`).
- Таблица для 65 536 портов теперь создаётся непосредственно в куче (`vec![None; 65_536].into_boxed_slice()`), сохраняя O(1) доступ по номеру порта.
- Добавлен регрессионный тест создания встроенной базы на потоке со стеком 256 КиБ, близком к ограниченным стекам UI.
- Исправление устраняет подтверждённый риск stack overflow; сообщение `msedgewebview2.exe` требует отдельной проверки журнала Windows, так как процесс не является нативным рендерером egui.


### Исключения целей, PTR и MAC/OUI (PR #3)
- Exclude Targets: IPv4/IPv6 адреса, CIDR и диапазоны без расширения сетей; применяется после A/AAAA DNS-резолвинга, так что исключённые адреса не получают TCP/UDP-проб.
- Предпросмотр количества исключённых IP, проверка некорректных правил до запуска; сохранение настроек в совместимых JSON-профилях.
- Опциональное фоновое PTR-разрешение найденных уникальных IP и чтение системного ARP/NDP-кэша (без отправки дополнительных активных проб).
- Локальное определение OUI и ряда известных производителей; неизвестный производитель не угадывается, MAC удалённых узлов обычно недоступен.
- PTR/MAC/OUI отображаются в таблице и группировке хостов, доступны для поиска, добавляются к JSON и HTML экспорту. Формат CSV v1 сохраняется без изменений.
- Регрессионные тесты для исключений, системных соседей, IEEE OUI и безопасного HTML/JSON экспорта.



## [0.3.1] — 2026-11-19

### Исправлено
- Восстановлена сборка macOS Intel в релизном workflow: `macos-13` заменён на поддерживаемый `macos-15-intel`; публикация релиза выполняется только по тегу после успешных сборок всех платформ.
- Исправлена статистика времени отклика UDP: состояния `Open|Filtered` не содержат подтверждённого RTT и исключены из гистограммы и агрегатов.
- Таблица результатов отображает отсутствие RTT для `Open|Filtered` символом `—`. Экспорт: CSV — пустое поле `rtt_ms`, JSON — `null`, HTML — `N/A`; без ошибочного приравнивания таймаута к задержке.
- Устранена квадратичная сложность группировки результатов по IP благодаря индексации хостов через `HashMap`.
- Статистика RTT кэшируется до изменения набора результатов вместо пересортировки при каждом кадре интерфейса; сводка хоста показывает N/A, когда подтверждённых ответов нет.
- Отмена сканирования прерывает выполняющийся асинхронный DNS-запрос немедленно через `tokio::select!`.
- Добавлены регрессионные тесты для UDP RTT, семантики экспорта, группировки хостов и кэша статистики.

### Совместимость
- В JSON/CSV схеме v1 при `Open|Filtered` поле `rtt_ms` теперь обозначает отсутствие измерения; для подтверждённых `Open` числовой формат не изменён. Потребителям данных следует учитывать `null` и пустое CSV-поле.

## [0.3.0] — 2026-11-18

### Добавлено
- **Автоматическое извлечение названий веб-страниц (HTTP Title Grabbing):**
  - Поддержка извлечения тегов `<title>...</title>` во время сбора баннеров для HTTP- и HTTPS-служб (включая страницы 400 Bad Request на портах SSL).
  - Полнофункциональный декодер именованных (`&amp;`, `&quot;`, `&lt;`, `&gt;`, `&copy;`, `&mdash;`...) и числовых (`&#8212;`, `&#x2014;`) HTML-сущностей (`decode_html_entities`).
  - Устойчивый парсер `<title>` с поддержкой любых атрибутов (`<title lang="...">`), нечувствительностью к регистру, нормализацией пробельных символов и безопасной обработкой усечённых сетевых потоков.
  - Форматирование баннера в структурированный вид: `HTTP/1.1 <status> Server: <server> [Title: <title>]` или `HTTP/1.1 <status> [Title: <title>]`.
  - Автоматическая верификация сервиса (`service_verified = true`, `confirmed_service = "http"`, значок `✔`) при обнаружении веб-заголовков или тегов HTML.
  - Увеличение буфера чтения баннеров с 256 байт до 2048 байт с дочитыванием тела ответа при обнаружении HTTP-заголовков.
- **Экспорт в автономный интерактивный HTML-отчёт (`export::save_html`):**
  - Генерация полностью автономного однофайлового HTML-документа без внешних зависимостей (CDN, шрифты, внешние скрипты) — открывается офлайн в любом современном браузере.
  - Современный тёмный UI-дизайн с информативными карточками метрик: общее число открытых портов, число уникальных хостов, разделение по TCP/UDP, минимальная, средняя и максимальная задержка RTT.
  - Мгновенный клиентский поиск и фильтрация по тексту (хост, порт, сервис, баннер), а также быстрые фильтры по протоколам (`All`, `TCP`, `UDP`).
  - Интерактивная сортировка колонок таблицы результатов по клику на заголовки.
  - Безопасное экранирование всех баннеров и текстовых полей от XSS (`escape_html`).
  - Опция экспорта `Export HTML report... (*.html)` в выпадающем меню панели действий.
- **Древовидная группировка результатов по хостам (`Group by Host`):**
  - Переключатель режимов отображения в панели фильтра (`☰ Flat` / `🗂 By Host`).
  - Автоматическая группировка найденных портов по уникальным IP-адресам со сводными метриками хоста (количество портов, перечень сервисов, минимальный RTT).
  - Сворачиваемые заголовки хостов (`CollapsingHeader`) с кнопками быстрых действий (`Copy IP`, `Filter`, `Scan Host`).
  - Сохранение полной функциональности контекстных действий и нижней панели-инспектора для каждого порта внутри хоста.
  - Высокоэффективное O(N) кэширование групп без повторной сборки на холостых кадрах отрисовки.

## [0.2.0] — 2026-11-18

### Добавлено
- **Контекстные быстрые действия и инспектор строки (`ui::quick_actions`):**
  - Обогащенное контекстное меню по правому клику мыши на строку:
    - Открытие веб-портов (HTTP/HTTPS) в системном браузере в 1 клик (`Enter` или контекстное меню).
    - Копирование готовых команд: `curl -vk ...`, `ssh ... -p ...`, CLI для СУБД (`mysql`, `psql`, `redis-cli`).
    - Копирование адреса (`IP:Port`, `IP`, `Port`), баннера, строки (TSV) или компактного JSON-объекта в буфер обмена.
    - Быстрая фильтрация таблицы по выбранному IP-адресу (`Filter by this IP`).
    - Немедленная подстановка хоста в поле целей сканера с диапазоном портов `1-1024` для глубокого анализа (`Set as scan target`).
  - Нижняя панель-инспектор быстрых действий (Inspector Toolbar) при выделении строки, предоставляющая быстрый доступ ко всем операциям без необходимости правого клика.
- **Интерактивная визуализация и статистика задержки RTT (`ui::rtt_view`):**
  - Автоматический расчёт ключевых метрик задержки отклика для найденных открытых портов: минимум, среднее, медиана, 95-й процентиль (p95) и максимум.
  - Адаптивные корзины распределения: автоматическая калибровка диапазонов задержки в зависимости от масштаба времени отклика (субмиллисекундный localhost/loopback, гигабитный LAN, городская сеть или глобальный Интернет).
  - Сворачиваемая панель над таблицей результатов с компактной сводкой метрик в заголовке.
  - Горизонтальный составной прогресс-бар пропорций задержек и 5-колоночная столбчатая гистограмма с цветовой кодировкой (от изумрудно-зелёного до кораллово-красного).
  - Информативные всплывающие подсказки (tooltips) при наведении на столбцы с указанием точного диапазона, количества портов и процентной доли.
- **Выбор сетевого интерфейса и привязка к локальному IP (Network Interface Binding):**
  - Кроссплатформенное обнаружение локальных интерфейсов (Ethernet, Wi-Fi, VPN, WireGuard, Tailscale, loopback) без повышения привилегий через `get_if_addrs`.
  - Привязка исходящих TCP-соединений (`tokio::net::TcpSocket::bind`) и UDP-датаграмм (`tokio::net::UdpSocket::bind`) к выбранному локальному IP-адресу.
  - Интерактивный выпадающий список интерфейсов (`ComboBox`) в боковой панели UI с отображением имени и IP-адреса, кнопкой быстрого обновления `🔄` и текстовым полем для ручного ввода IP.
  - Валидация IP-адреса на лету в `InputCache` с отображением ошибок в превью и блокировкой старта сканирования при невалидном синтаксисе.
  - Сохранение и загрузка привязки сетевого интерфейса (`bind_addr`) в JSON-профилях (`ScanProfile`).
- **Модульная система пресетов портов с разделением по протоколам (`scanner::presets`):**
  - Быстрые наборы портов для TCP: `Common` (20 портов), `Top 100` (Nmap Top-100), `Web` (80, 443, 3000, 5000, 8080...), `Database` (MySQL, Postgres, MSSQL, Redis...), `Remote` (SSH, RDP, VNC...) и `1-1024` (системные).
  - Быстрые наборы портов для UDP: `Common UDP` (15 ключевых служб), `Top 20 UDP`, `VPN / Infra` (WireGuard, OpenVPN, IKE, L2TP) и `Discovery` (mDNS, SSDP, NetBIOS, DHCP).
  - Поддержка двух режимов применения: одиночный клик заменяет поле ввода портов, а клик с `Ctrl` или `Shift` объединяет порты без дублирования.
  - Алгоритм автоматического сжатия непрерывных последовательностей портов в диапазоны (`format_ports`).

---

## [0.1.0] — 2026-11-17

### Добавлено

#### Сетевой движок (TCP & UDP)
- **Асинхронный масштабируемый движок на Tokio:**
  - Генерация заданий по требованию (on-demand) без аллокации всех комбинаций адрес/порт в памяти.
  - Настраиваемая параллельность (1–1024 воркеров) и таймауты подключения (50–5000 мс).
  - Поддержка немедленной отмены через `CancellationToken` без зависания активных соединений.
- **Поддержка сетевых протоколов:**
  - Сканирование TCP Connect с измерением точного RTT подключения.
  - Сканирование UDP со специализированными RFC-пробами для популярных служб:
    - DNS (порт 53): валидный A-query (RFC 1035).
    - NTP (порт 123): клиентский запрос NTPv4 (RFC 5905).
    - SNMP (порт 161): SNMPv1 GetRequest (RFC 1157).
    - NetBIOS (порт 137): Node Status Request (RFC 1002).
    - Универсальный однобайтовый fallback `b"\0"`.
  - Трёхпозиционная модель классификации результатов UDP:
    - `Open`: получен явный датаграмм-ответ.
    - `Open|Filtered`: таймаут без ответа и без ICMP (неоднозначный исход по RFC 768 / RFC 1812).
    - `Closed` (`Refused`): асинхронный перехват ICMP Port Unreachable через подключенный UDP-сокет (`WSAECONNRESET` на Windows, `ECONNREFUSED` на Linux/macOS).
  - Адаптивный контроль параллельности для UDP ($\le 64$) из-за ограничения частоты ICMP ядрами ОС.
- **Адресация и цели:**
  - Одиночные IPv4 и IPv6 (`127.0.0.1`, `::1`).
  - CIDR-подсети (IPv4 до `/16`, IPv6 до `/120`, до 256 хостов).
  - Диапазоны адресов IPv4 (`start-end`) и IPv6 (`start_v6-end_v6` до 65 536 адресов).
  - Явная диагностика несовместимости с zone identifiers IPv6 (`%zone`).
  - Поддержка DNS-имён хостов (FQDN, `localhost`, `router.local`, `scanme.nmap.org`):
    - Синтаксическая валидация по RFC 1123 / RFC 952 в UI без сетевых обращений.
    - Асинхронное Dual-Stack разрешение A и AAAA записей перед стартом воркеров.
    - Дедупликация и защита от превышения лимита 65 536 адресов на запуск.
- **Определение сервисов и захват баннеров (Banner Grabbing):**
  - База соответствия портов `ServicesDb` со сложностью O(1) и поддержкой форматов `nmap-services`, `/etc/services` и IANA CSV.
  - Опциональный захват приветственных баннеров (SSH, FTP, SMTP, VNC, POP3, IMAP) и probe-баннеров (HTTP HEAD) с отдельным таймаутом (100–5000 мс), строгим ограничением буфера (256 байт) и визуальной отметкой подтверждения (`✔`).

#### Графический интерфейс (GUI)
- Современный тёмный интерфейс на `eframe` / `egui` с нативным ускорением через `glow`.
- Таблица результатов без визуального шума вертикальных разделителей колонок.
- Полная клавиатурная навигация: стрелки Up/Down, Home, End, Enter/Space (открытие веб-портов или копирование), Ctrl/Cmd+Enter (старт), Escape (стоп), Ctrl/Cmd+F (фокус фильтра), Ctrl/Cmd+C (копирование).
- Контекстное меню по правому клику с автоматическим выделением строки.
- Всплывающие toast-уведомления с таймером и анимацией fade-out.
- Сводные агрегированные счётчики закрытых портов, таймаутов, `Open|Filtered` и сетевых ошибок без расхода памяти на каждую неудачную пробу.
- Лимит хранения открытых результатов — 100 000 строк.

#### Данные, экспорт и профили
- Сохранение и загрузка версионируемых JSON-профилей настроек (схема v1) с атомарным откатом при ошибках валидации.
- Асинхронный экспорт снимка данных в CSV и JSON (схема v1) в отдельном системном потоке с потоковым экранированием по RFC 4180 и RFC 8259.
- Кликабельный путь сохранения экспорта с генерацией timestamp-имён по умолчанию (`scan_results_YYYYMMDD_HHMMSS.{ext}`).

#### Инфраструктура и качество
- 71 автоматический модульный и интеграционный тест, покрывающий сетевые операции, отмену, ошибки, GUI-состояние и нагрузочные сценарии (136 FPS на 20 000 результатов).
- Автоматический CI/CD пайплайн в GitHub Actions для Windows, Linux и macOS с проверками форматирования (`cargo fmt --check`), линтинга (`cargo clippy --all-targets -- -D warnings`), тестов и MSRV (Rust 1.95.0).
- Автоматизированная матричная сборка релизных пакетов и публикация на GitHub Releases с контрольными суммами SHA256.


### UI-01 (unreleased)

- Independent Light/Dark themes and eight accent palettes, immediate application and per-user JSON persistence.
- Theme-aware scan controls, status labels, selection and notifications; RTT severity colors retain their existing meaning.
- Default appearance recovery, visible persistence errors and retry/reset controls; no new dependencies or scanner changes.


### UI-02 (unreleased)

- Shared theme-aware action buttons, status text, panel surfaces, metric rows, empty states and table row height.
- Light-theme RTT severity shades; no changes to latency statistics or scan behavior.
- Headless component and populated-view rendering tests across all 16 appearances.


### UI-03.1 (unreleased)

- Engineering Workspace shell with header, navigation rail, context panel, central results, observed-host inspector and status strip.
- Devices (existing IP grouping) on native startup; Ports remains available. Shell-only RU/EN selector.
- Navigation and responsive shell tests; no scanner, protocol, export or persistent Asset Store changes.


### UI-03.2 (unreleased)

- Typed navigation, original vector icons, compact/expanded rail and persistent RU/EN shell preference.
- Diagnostics, Knowledge Base and Reports use existing application services; scan lifecycle remains global.
- Offline source-backed industrial protocol catalog (52 entries), no new active scanning behavior.


### UI-03.3 (unreleased)

- Two-level global toolbar and centralized command availability/dispatch; profile shortcuts Ctrl/Cmd+O and Ctrl/Cmd+S.
- Active scan context snapshot; guarded profile/target changes; export remains available during scanning.
- Discovery command duplicates removed; scan engine, profiles and export formats unchanged. Industrial knowledge catalog retained.


### UI-03.4 / v0.5.0 (unreleased)

- Discovery modes and curated industrial port candidates with explicit replace/append, source evidence and transport separation.
- Shared read-only knowledge facade; existing OUI and services controls in Knowledge Base.
- Enhanced existing ScopePreview, separate planned and actual counters, timeout-only estimate. Profile v1 unchanged.
- Prepare Cargo package and lockfile version 0.5.0. No new probes or dependencies.


### UI-03.5 (unreleased)

- Virtualized host and endpoint tables, collapsed host groups, combined filters and independent host sorting.
- Shared host/endpoint selection, evidence and transport/state columns; preserve raw results and exports.
- 100k stress regression and catalog integrity validation; add four reference-only entries, correct EtherCAT source.

### B.6 QA mode (unreleased)

- Explicit Windows `--backend-qa` mode for adapter/cache/Npcap inspection, one authorized ARP/NDP probe, cooperative cancellation and copyable report. Ordinary startup unchanged.

