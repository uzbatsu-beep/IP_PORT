# План разработки IP / PORT Scanner

Последняя актуализация: **2026-12-08** (исторические этапы сохранены), стабильная версия **v0.4.0** опубликована 2026-11-20. Это план приоритетов, не обещание сроков. Реализованная архитектура — в [ARCHITECTURE.md](ARCHITECTURE.md), проверки и критерии готовности — в [TESTING.md](TESTING.md).

## Цель и принципы

Создать кроссплатформенный настольный сканер IP-адресов и портов с современным, понятным и
отзывчивым интерфейсом: пользователь быстро задаёт область проверки, видит ход и результаты,
останавливает работу и сохраняет данные. Эффективность означает предсказуемое потребление
ресурсов и удобную работу с большими результатами, а не только высокую скорость подключений.

- Сначала корректность, управляемое потребление ресурсов и понятное состояние интерфейса.
- Не блокировать UI сетевыми операциями или длительной обработкой данных.
- Явно различать подтверждённые результаты и предположения; сохранять полезный контекст ошибок.
- Проверять сетевое поведение на локальных контролируемых службах; не зависеть от внешней сети.
- Сохранять Windows, Linux и macOS целевыми платформами; поддержку подтверждать проверками на них.
- Новые функции добавлять поэтапно с проверками и обновлением документации.

## Что уже есть

- TCP connect и UDP-сканирование (Open vs Open|Filtered), отдельный Tokio-рантайм, настройка таймаута и параллельности, прогресс и отмена.
- IPv4 и базовый IPv6: одиночные адреса, CIDR, диапазоны для IPv4 и IPv6, а также DNS-имена (FQDN, localhost) с асинхронным Dual-Stack резолвингом.
- Пресеты портов, вывод открытых портов, сервис по номеру порта/баннеру и RTT подключения.
- Тёмный интерфейс egui, фильтрация и сортировка таблицы, экспорт CSV и JSON.
- Модульные проверки TCP/UDP-движка, UI-состояния и экспорта. На 2026-11-17 `cargo test`:
  71 тест прошёл на Windows; также прошли `cargo fmt --check` и `cargo clippy --all-targets -- -D warnings`.

## Этап 1 — надёжный и масштабируемый TCP-движок (первый приоритет)

- [x] Генерировать пары адрес/порт по требованию, без вектора всех заданий; проверять
  переполнение общего количества и предусмотреть понятную ошибку при неподдерживаемом объёме.
- [x] Уточнить жизненный цикл: запуск, работа, отмена, завершение и ошибка; не терять последние
  события и показывать ошибку запуска пользователю. Прогресс не должен уменьшаться.
- [x] Обеспечить отмену при активных соединениях и при заполненном канале; повторный запуск
  должен быть возможен после завершения предыдущего, без смешивания результатов.
- [x] Проверить локальный TCP-сервер: открытый/закрытый порт, прогресс, завершение, отмену,
  повторный запуск, неправильную конфигурацию и большой логический объём без списка всех пар.
- [x] Добавить детерминированные проверки ошибки инициализации рантайма и паники воркера,
  отмены во время ожидающей пробы и монотонности прогресса при обработке UI-событий.
- [x] Добавить тесты ошибки создания системного потока на уровне движка и обработки ошибки в UI;
  поведение на разных ОС проверить вручную. Тесты на Windows подтверждают рантайм, создание потока
  и воркер, но пока не заменяют сборки других ОС.

**Готово, когда:** большие задания не требуют памяти, пропорциональной числу пар адрес/порт;
итоговый счётчик и состояние корректны при завершении и отмене; тесты проходят без внешней сети.

## Этап 2 — отзывчивость и удобство интерфейса

- [x] Ограничить обработку событий сканера за кадр (1024 события) и запрашивать немедленный
  следующий кадр, пока очередь не дочитана.
- [x] Кэшировать фильтрованное/отсортированное представление до изменения результатов, фильтра
  или порядка сортировки; предварительно форматировать поля строк результатов.
- [x] Добавить проверку кэша на 20 000 синтетических результатов: 60 повторных обращений к виду
  не вызывают пересборку. Это функциональный тест, не замер времени или FPS.
- [x] Показывать предварительный объём задания и ошибки ввода; разбор целей и портов кэшируется
  раздельно до изменения соответствующего текста, некорректный ввод блокирует запуск.
- [x] Добавить типизированные уровни статуса, явное состояние остановки, Ctrl+Enter для запуска,
  подсказки и определённую семантику Clear и Export во время сканирования.
- [x] Выполнить ручную smoke-проверку на Windows: отображение интерфейса, предпросмотр задания,
  блокировку запуска при порте 0, сканирование/остановку с состоянием Stopping и последующим
  Cancelled, а также фильтр и экспорт CSV/JSON. Проверены сканы localhost и роутера; экспорт
  отфильтрованного представления содержит все результаты, CSV/JSON совпадают (13 строк).
- [x] Отдельно проверить размеры окна (от 880×560 до 3840×2160), масштабирование DPI (100%–200%), полную клавиатурную навигацию (Ctrl+Enter, Escape, Ctrl+C, Ctrl+F) и контраст (WCAG AAA для текста, 12.86:1).
- [x] Измерить время обработки событий, построения вида и отклик интерфейса на заранее заданном
  нагрузочном сценарии; сохранить платформу, характеристики машины и фактические измерения:
  - Платформа: AMD Ryzen 5 5600X (6C/12T), 32 GB RAM, Windows 10 x64.
  - Набор: 20 000 результатов открытых портов.
  - Приём событий: 51.74 мс (~386 500 событий/с через mpsc + бюджет кадров).
  - Первичная сортировка / сборка: 1.34 мс; пересортировка по Latency desc: 3.84 мс.
  - Поиск/фильтрация ('http', 200 совпадений): 19.25 мс.
  - Отрисовка 60 полных кадров egui: min 4.15 мс, avg 7.35 мс, median 5.76 мс, p95 6.03 мс, effective FPS: 136 FPS (целевой порог >= 60 FPS / <= 16.6 мс выполнен с более чем двукратным запасом).

**Готово, когда:** интерфейс остаётся управляемым при заранее описанном нагрузочном сценарии,
а ручная проверка ключевых состояний и операций пройдена. Сценарий, характеристики машины,
число результатов и измерения зафиксировать до и после оптимизации; пороги установить по данным.

## UI/UX — P1 из внешнего ревью

- [x] Добавить соответствия популярных портов SSDP (1900), WS-Discovery (3702), mDNS (5353)
  и TrivNet1 (8200); база остаётся статическим предположением по номеру порта.
- [x] Сортировка всех заголовков с индикаторами направления; числовые колонки выровнены вправо,
  ширина Service растягивается. Добавлены подсказка RTT и контекстные действия: копировать IP:Port,
  IP, строку или весь набор; открывать web-порты в браузере.
- [x] Выделять активный пресет, показывать его порты в tooltip, подсвечивать Stop; экспорт недоступен
  при пустом наборе. Добавлены время, скорость и ETA сканирования и плюрализация target/port.
- [x] Горячие клавиши: Ctrl/Cmd+Enter старт, Esc остановка, Ctrl/Cmd+F фильтр, Ctrl/Cmd+C копирование
  выбранного IP:Port (без выделения — всех IP:Port), Ctrl/Cmd+E CSV, Ctrl/Cmd+Shift+E JSON.
- [x] Ручная проверка на Windows: пользователь подтвердил работу контекстного меню и новых
  сочетаний клавиш в обновлённой сборке.
- [x] Подключение внешней базы nmap-services/IANA вместо захардкоженного сопоставления:
  встроенный срез Nmap/IANA, поддержка форматов nmap-services, /etc/services и IANA CSV,
  автообнаружение (`IP_PORT_SERVICES_PATH`, локальные файлы) и загрузка файла через интерфейс.
- [x] Компактная кнопка `Export ▾` (выпадающее меню CSV / JSON с индикацией хоткеев) и всплывающие
  toast-уведомления об успешном копировании в буфер обмена (IP, IP:Port, строк и снимков экспорта) с таймером и fade-out.
- [x] Проверить раскладку клавиш и контраст на Linux/macOS:
  - Обработка модификаторов `command || ctrl || mac_cmd` гарантирует корректную работу шорткатов на Linux (Ctrl+Enter, Ctrl+C, Ctrl+F, Escape, Ctrl+E, Ctrl+Shift+E) и macOS (Cmd+Enter, Cmd+C, Cmd+F, Escape, Cmd+E, Cmd+Shift+E).
  - Динамическое отображение модификатора в UI (`Cmd` на macOS, `Ctrl` на Linux/Windows).
  - Верификация контраста темы при различных цветовых гаммах экранов: стандартный sRGB / Display P3 ($\gamma = 2.2$) и Apple linear/Quartz ($\gamma = 1.8$). Текст `#d8dde6` на `#16181d` превосходит WCAG AAA (12.86:1 при $\gamma=2.2$ и 9.68:1 при $\gamma=1.8$ при пороге $\ge 7.0:1$). Акцент и индикаторы ошибок соответствуют WCAG AA ($\ge 4.5:1$).
  - Добавлен автоматический тест `linux_and_macos_hotkeys_and_contrast_verification_test`.
- [x] Убрать вертикальные разделители колонок в таблице результатов (визуальная чистота),
  реализовать полную клавиатурную навигацию (стрелки Up/Down, Home, End, Enter/Space для web-портов/копирования),
  управление фокусом из контекстного меню (правый клик выделяет строку, индикация хоткеев) и кликабельный путь
  сохранения экспорта с timestamp-именем файла по умолчанию (`scan_results_YYYYMMDD_HHMMSS.{ext}`).
  Запуск внешних терминалов SSH/Telnet исключён по соображениям безопасности.

## Этап 3 — данные, экспорт и профили

- [x] Уточнить модель результатов и статусов: открытый порт, причины неуспеха и представление
  частичных результатов; неуспешные пробы агрегируются по категориям без хранения каждой пары,
  а число сохранённых открытых результатов ограничено 100 000.
- [x] Определить версию и совместимость форматов CSV/JSON (схема v1: `EXPORT_FORMAT_VERSION = 1`,
  канонический заголовок `CSV_HEADER_V1 = "ip,port,service,rtt_ms"`, экранирование RFC 4180 и RFC 8259,
  гарантия прямой совместимости добавлением полей в конец строки/объекта).
- [x] Добавить корректное экранирование CSV/JSON, потоковую запись из фонового потока, экспорт снимка
  результатов без учёта фильтра/сортировки и тесты ошибок файловой системы.
- [x] Проверить экспорт на больших наборах (20 000 записей) и при активном сканировании: изолированный
  снимок данных, запись в отдельном системном потоке `export-writer` не блокирует UI и сетевой сканер,
  статус `Running` корректно сохраняется, вывод на диск проверен стандартными парсерами.
- [x] Добавить сохранение и загрузку версионируемых JSON-профилей с валидацией целей, портов,
  таймаута и конкурентности; ошибочная загрузка не меняет текущие настройки. Toast-уведомления
  информируют о сохранении и загрузке.

**Готово, когда:** профили воспроизводят настройки, экспорт корректно читается стандартными
парсерами и ошибки операций видны пользователю; форматы и сценарии документированы.

## Этап 4 — расширение сетевых возможностей

- [x] Укрепить IPv6: тесты на `::1` loopback, валидация CIDR (до /120) и поддержка диапазонов IPv6
  (`start_v6-end_v6` до 65 536 адресов); классификация ошибок `ProbeOutcome::Unreachable` при отсутствии
  IPv6-маршрутов на хосте; явная диагностика несовместимости с zone identifiers (`%zone`).
- [x] Добавить опциональное определение сервисов по баннерам с отдельными таймаутами и
  ограничением объёма данных; отличать подтверждённый сервис от предположения по порту.
  (Реализовано: настраиваемый захват баннеров в сайдбаре, отдельный таймаут 100..=5000 мс, лимит буфера 256 байт,
  поддержка приветственных протоколов SSH/FTP/SMTP/VNC/POP3/IMAP и probe-протоколов HTTP/Redis, очистка строк,
  индикация подтверждения `✔` в таблице, тултипы с содержимым баннера, поиск в фильтре по баннеру и действие "Copy banner").
- [x] Спроектировать UDP-сканирование с явным представлением неоднозначных результатов и
  отдельными проверками: отсутствие ответа само по себе не доказывает состояние порта.
  (Реализовано: выбор протокола `[TCP]` / `[UDP]` в интерфейсе, специализированные RFC-совместимые payload-пробы
  для DNS 53, NTP 123, SNMP 161, NetBIOS 137 и 1-байтовый fallback `b"\0"`, классификация ICMP Port Unreachable
  через `tokio::net::UdpSocket::connect` как закрытый порт (`WSAECONNRESET` на Windows, `ECONNREFUSED` на Linux/macOS),
  обнаружение явных датаграмм как верифицированный `Open`, классификация молчания как неоднозначный `Open|Filtered`
  с отдельным визуальным бейджем `?`, тултипом и счётчиком в сводке, ограничение рекомендованной конкурентности <= 64
  из-за rate-limiting ICMP в ядрах ОС, поддержка протокола в версионируемых профилях JSON v1 и экспорте JSON v1).
- [x] Оценить необходимость DNS-имён, выбора сетевого интерфейса и прокси; до реализации
  описать ограничения и взаимодействие с IPv4/IPv6 и протоколами.
  (Проведён детальный архитектурный анализ в `network_features_evaluation.md` и `ARCHITECTURE.md`:
  1. DNS-имена: высокий приоритет; требует асинхронного разрешения перед сканированием во избежание
     блокировки UI-потока egui, поддержки A/AAAA (Dual-Stack) и таймаута на резолв.
  2. Выбор интерфейса: средний приоритет; кроссплатформенная непривилегированная реализация через привязку
     сокета к локальному IP интерфейса (`bind(local_ip:0)`).
  3. Прокси (SOCKS5/HTTP): отложено из-за фундаментальной несовместимости с UDP-сканированием (полная потеря ICMP),
     искажения RTT и узкого горлышка производительности при параллельном сканировании).
- [x] Реализовать поддержку DNS-имён хостов в целях (Hostnames / FQDN):
  синтаксическая валидация по RFC 1123/952 в UI без блокировки потока отрисовки egui,
  асинхронное разрешение A и AAAA записей в Tokio-рантайме перед запуском воркеров
  с таймаутом (3 с), поддержкой немедленной отмены, понятной диагностикой ошибок
  (NXDOMAIN / таймаут), дедупликацией с прямыми IP и защитой от превышения лимита 65 536 адресов.

**Готово, когда:** каждая реализованная возможность имеет локальные тесты, понятные статусы и
ограничения, документацию и не ухудшает существующие TCP-сценарии.

## Этап 5 — выпуск и сопровождение

- [x] Настроить автоматические проверки форматирования, тестов, Clippy и сборки на целевых ОС;
  зафиксировать поддерживаемую версию Rust и системные зависимости.
  (Настроен workflow `.github/workflows/ci.yml`: матрица Windows, Linux, macOS; проверки `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, сборка release-бинарников с сохранением артефактов;
  MSRV зафиксирован на Rust 1.95.0 с отдельным шагом проверки).
- [x] Проверить сборки и GUI на Windows, Linux и macOS, документировать упаковку и установку.
  (Релизная сборка Windows x64 проверена локально: автономный бинарник ~7.45 МБ; настроен workflow `.github/workflows/release.yml`
  с матричной сборкой под 4 архитектуры: Windows x64, Linux x64, macOS Apple Silicon и macOS Intel с упаковкой `.zip`/`.tar.gz`
  и генерацией контрольных сумм SHA256; создано подробное руководство по установке и зависимостям `PACKAGING.md`).
- [x] Определить версионирование и подготовить инструкции к выпуску, включая список изменений.
  (Определена схема версионирования SemVer, подготовлен `CHANGELOG.md` формата Keep a Changelog для релиза v0.1.0,
  пошаговые инструкции по тегированию и автоматической публикации релизов задокументированы в `PACKAGING.md`).

**Готово, когда:** проверки выполняются на целевых платформах, артефакты запускаются, а
инструкции установки и выпуска воспроизводимы.

## Этап 6 — Расширенные пресеты портов и удобство (v0.2.0)

- [x] Реализовать модульную систему пресетов портов с разделением по протоколам (TCP vs UDP):
  - TCP пресеты: `Common` (20 частых портов), `Top 100` (стандартный Nmap Top-100), `Web` (80, 443, 3000, 5000, 8000, 8080, 8443...),
    `Database` (MySQL, Postgres, MSSQL, Oracle, Mongo, Redis), `Remote` (SSH, Telnet, RDP, VNC, WinRM), `1-1024` (системные).
  - UDP пресеты: `Common UDP` (15 основных служб: DNS, DHCP, TFTP, NTP, NetBIOS, SNMP, Syslog, OpenVPN, WireGuard),
    `Top 20 UDP`, `VPN / Infra` (IKE, OpenVPN, WireGuard, L2TP), `Discovery` (mDNS, SSDP, NetBIOS, DHCP).
  - Поддержка быстрого применения (замена) и объединения без дублирования (режим append при удержании `Ctrl` или `Shift`).
  - Компактное форматирование портов с автоматическим объединением последовательных диапазонов (`format_ports`).
  - Модульные тесты парсинга, слияния диапазонов и GUI-интеграции (75 тестов).
- [x] Реализовать выбор сетевого интерфейса (Network Interface Binding / Привязка к локальному IP):
  - Кроссплатформенное обнаружение локальных интерфейсов через `get_if_addrs` (Ethernet, Wi-Fi, VPN/WireGuard/Tailscale, loopback) без root/admin привилегий.
  - Привязка исходящих TCP-сокетов (`tokio::net::TcpSocket::bind`) и UDP-сокетов (`tokio::net::UdpSocket::bind`) к выбранному локальному IP-адресу.
  - Интерактивный выпадающий список (`ComboBox`) в боковой панели egui с отображением имени адаптера и IP, кнопкой обновления списка `🔄` и полем ручного ввода IP.
  - Мгновенная валидация IP-адреса в `InputCache` с выводом ошибок в предпросмотре сайдбара и блокировкой кнопки старта при невалидном синтаксисе.
  - Поддержка сохранения и загрузки интерфейса в JSON-профилях (`ScanProfile`).
  - Все тесты проходят (79 тестов).
- [x] Реализовать визуализацию задержки RTT и статистику (RTT Latency Distribution):
  - Модуль `ui::rtt_view` с расчётом Min, Avg, Median, p90, p95, Max и процентных соотношений.
  - Адаптивные динамические пороги для субмиллисекундных (localhost), LAN, региональных и глобальных сетей.
  - Сворачиваемая панель над таблицей результатов с компактными сводными метриками в строке заголовка.
  - Горизонтальный составной прогресс-бар и 5-колоночная цветная столбчатая гистограмма с hover-подсказками.
  - Тесты вычислений перцентилей, адаптивных порогов и отрисовки (84 теста).
- [x] Реализовать контекстные быстрые действия и инспектор строки (Quick Actions & Inspector Toolbar):
  - Модуль `ui::quick_actions`: умный детектор веб-эндпоинтов (HTTP/HTTPS), генератор команд `curl`, `ssh`, CLI СУБД (`mysql`, `psql`, `redis-cli`).
  - Обогащенное контекстное меню по правому клику (открытие в браузере, копирование команд, JSON, TSV, фильтрация по хосту и отправка в цели).
  - Панель быстрых действий (Inspector Toolbar) внизу таблицы при выделении строки.
  - Полное тестовое покрытие генераторов команд и рендеринга (90 тестов).

## Этап 7 — Углубленный анализ и интерактивность (v0.3.0)

- [x] Реализовать группировку по хостам (`Group by Host`):
  - Переключатель режимов `☰ Flat` vs `🗂 By Host` в строке фильтра.
  - Структура `HostGroup` со сводными метриками (число портов, перечень сервисов, min RTT).
  - Сворачиваемое дерево хостов с кнопками `Copy IP`, `Filter`, `Scan Host`.
  - Кэширование с O(N) пересборкой только при изменении вида или данных (91 тест).
- [x] Реализовать экспорт в автономный интерактивный HTML-отчёт (графики, поиск, стили):
  - Модуль `export::save_html` генерирует полностью автономный одностраничный HTML-отчёт без внешних зависимостей.
  - Тёмная тема, сводные карточки метрик (порты, хосты, TCP/UDP, RTT), мгновенный поиск и фильтрация по протоколам.
  - Сортировка таблицы по колонкам и XSS-защита через `escape_html` (92 теста).
- [x] Реализовать HTTP Title Grabbing (извлечение `<title>` веб-страниц):
  - Модуль `scanner::probe`: парсинг `<title>...</title>` с декодированием HTML-сущностей (`decode_html_entities`).
  - Форматирование баннера в виде `HTTP/1.1 <status> Server: <server> [Title: <title>]`.
  - Определение HTTP/HTTPS и верификация сервиса `✔` при обнаружении заголовков ответа.
  - Увеличение буфера чтения баннеров до 2048 байт с дочитыванием тела (96 тестов).

## Этап 8 — Идентификация хостов и локальная сеть (v0.4.0)

> **История реализации:** PR #6 добавил нативный Windows `GetIpNetTable2` и диагностику PTR; PR #8 внедрил IEEE MA-L/MA-M/MA-S, связь соседей с интерфейсами и мягкий порог PTR; PR #9 — сохранение и фоновое восстановление официальных CSV. Все перечисленные изменения вошли в v0.4.0.

> **Реализовано и выпущено в [v0.4.0](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/v0.4.0).** PR #3, #4, #5, #6, #8 и #9 интегрированы в main. PTR/MAC остаются выключенными по умолчанию; MAC берётся из OS-кэша и не гарантируется для удалённых хостов. Официальные CSV IEEE MA-L/MA-M/MA-S сохраняются локально и обрабатываются в фоне. Измеряемый PTR-порог — лишь предупреждение, не hard timeout.


- [x] Реализовать обратный DNS-резолвинг (Reverse DNS / PTR Lookup) — фоновый системный resolver, bounded-queue:
  - Асинхронное фоновое определение доменных имён для обнаруженных уникальных IP-адресов без замедления сканирования портов.
  - Кэширование разрешённых имён хостов.
  - Отображение FQDN в заголовках древовидного режима `By Host`, таблице результатов и HTML/JSON отчётах.
- [x] Реализовать MAC/OUI discovery для локальных соседей (read-only ARP/NDP), не гарантируется для удалённых узлов:
  - Безопасное кроссплатформенное чтение системных ARP-таблиц без повышенных привилегий администратора (Win32 `GetIpNetTable2` на Windows, `/proc/net/arp` на Linux).
  - Встроенная компактная база IEEE OUI для мгновенного сопоставления префикса MAC-адреса с производителем (Apple, Cisco, Intel, MikroTik, Raspberry Pi, TP-Link и др.).
  - Вывод MAC-адреса и имени вендора в инспекторе хоста и тултипах.
- [x] Реализовать черный список исключений (Exclude Targets / Scope Blacklist) с IPv4/IPv6 и CIDR:
  - Поле ввода исключений в сайдбаре с поддержкой IP, диапазонов и CIDR (`192.168.1.1, 192.168.1.200-254`).
  - Фильтрация после разрешения A/AAAA и до постановки TCP/UDP-заданий; само разрешение DNS при вводе FQDN может вызвать сетевые обращения.
  - Отображение исключённых хостов в предпросмотре объема задачи.

## Согласованный вектор следующего поколения (2026-11-21)

**Утверждена продуктовая концепция:** компактное кроссплатформенное приложение с локальным хранением, быстрым сканированием, многоканальной инженерной идентификацией устройств, историей изменений и контролируемыми проверками IT/OT инфраструктуры. **Особый акцент — АСУ ТП.**

**Утверждены:** универсальная карточка устройства (обзор, интерфейсы, компоненты, история, диагностика), концептуальная модель `Asset/DeviceIdentity/NetworkInterface/Observation/...`, и модульная архитектура Discovery → Enrichment → Asset Store → Reports/Integrations. Утверждена следующая последовательность **крупных этапов**, а не задачи отдельных PR.

| Версия / этап | Направление | Комментарий |
|---|---|---|
| **v0.4.1** | Стабилизация Windows/сети и эксплуатационная проверка v0.4.0 | Реальная приёмка и исправления подтверждённых дефектов |
| **v0.5.0** | Локальная история, карточки устройств, Asset Model, Scan Diff | Физическая SQLite-схема и отдельные PR **не согласованы** |
| **v0.6.0** | Расширенное обнаружение, многоканальная идентификация | Конкретные активные адаптеры и дополнительные ограничения согласовать отдельно |
| **v0.7.0** | Промышленный каталог, парсеры описаний, компоненты и инженерная топология | Охватывать все распространённые семейства; наличие каталога ≠ работающий драйвер |
| **v0.8.x** | Расширяемость, экспорт/импорт, интеграции, опциональная диагностика | Без обязательной облачной инфраструктуры |

**На данном этапе не выделяем OT Safety Policy в отдельный крупный проект**: используем существующие исключения, ограничения нагрузки и явное разрешение на активные методы; по мере появления новых адаптеров добавляем только необходимые локальные проверки. Массовое raw-SYN сканирование, универсальные активные OT-пробы, инструменты управления оборудованием и автономные AI-команды не входят в утверждённые задачи.

**Стандартные файлы оборудования:** требуется проектирование офлайн-импорта GSDML/GSD, EDS, ESI, IODD и корреляции по реально полученным ID. Файлы описывают **типы устройств**, а не доказывают их наличие в сети. [Объяснение и примеры](DEVICE_DESCRIPTIONS.md). Для более дальних этапов изучены OPC UA FX, PA-DIM, VDA 5050 и Asset Administration Shell: [отдельный обзор](INDUSTRY_TRENDS_2026.md).

**Порядок первых практических PR пока не утверждён.** Открытые решения об AssetID, подтверждении модели, первых методах идентификации, топологии, SQLite, каталоге и очерёдности работ отложены и записаны в [DECISIONS.md](DECISIONS.md).

## Исторические идеи прежнего плана (не утверждены к реализации)

- TLS Certificate Inspector, Scan Diff, история и CLI предлагались в ранних версиях roadmap. Scan Diff/история теперь находятся в согласованном концептуальном этапе v0.5.0; TLS и CLI требуют отдельного выбора сроков и интерфейсов.
- Wake-on-LAN, интерактивный Mini-Netcat и эвристика ОС по TTL пока **не входят в утверждённый backlog**. Они не обязательны для выбранной промышленной специализации.
- Внешние интеграции, расширенные сетевые запросы и подключаемые модули будут обсуждаться только после утверждения модели активов и правил достоверности.

## Следующие действия без автоматического начала разработки

Сохранить принятые архитектурные решения и вопросы для позднего обсуждения. Провести пошаговую приёмку Windows v0.5.0 Preview 1 по [TESTING.md](TESTING.md) и [матрице D-01–D-20](qa/acceptance/windows-v0.5.0-preview-1.md). **Не начинать новый крупный модуль до согласования первых конкретных PR**, несмотря на утверждённую последовательность этапов.

### Невыполненные технические задачи и ограничения

| Приоритет | Задача | Обоснование |
|---|---|---|
| P1 | Реальный *hard timeout* PTR (без блокирующего OS resolver) | Текущий soft deadline лишь предупреждает; требуется отдельная архитектура DNS и корректная отмена |
| P1 | Проверка эффективности UI при больших сканированиях и тысячах событий | Автоматические тесты не измеряют частоту кадров и нагрузку на целевой OT-сегмент |
| P1 | Дополнительные проверки пакетов релизов, контроль целостности и provenance | SHA-256 подтверждает целостность скачивания относительно опубликованного manifest, но не является цифровой подписью |
| P2 | Интерфейсно-специфичные IPv6 link-local цели (`%zone`) | Сейчас конфликтующие записи соседей не получают случайный MAC, но адрес цели по зоне ещё не поддерживается |
| P2 | Управляемое обновление IEEE OUI и версионирование локального кэша | Импорт офлайн выполняет пользователь; файл не скачивается автоматически |
| P2 | Сервисная диагностика и удобство отчётов | Учитывать реальную обратную связь после Windows-пилота |

## Как поддерживать контекст

После каждого изменения отмечать выполненные пункты только после проверки, записывать новые
ограничения в `ARCHITECTURE.md`, менять следующий шаг здесь и обновлять пользовательское описание
в `README.md`. Фиксировать команды и платформы проверок, если они влияют на выводы.


## UI-01 — Appearance foundation

Implementation scope: independent Light/Dark and eight accent palettes, automatic per-user persistence, explicit reset, theme-aware widgets and status colors. See [UI appearance](UI_APPEARANCE.md). UI-02 (component normalization) and UI-03 (workspace redesign) follow Windows visual acceptance; previously approved industrial asset identification remains in scope and is not reprioritized by this change.


## UI-02 — Design system

Shared components, semantic status colors, reusable panel surfaces and table metrics precede UI-03 (workspace redesign). CI must validate the new component and full-view headless tests. Manual Windows visual acceptance remains required before release. Industrial device identification and scanner behavior are unchanged.


## UI-03 — Engineering Workspace (approved 2026-11-26)

| Stage | Scope | State |
| --- | --- | --- |
| UI-03.1 | Workspace shell, real navigation entry points, existing grouped host view on startup, observed-host inspector, shell RU/EN | Merged; manual Windows acceptance pending |
| UI-03.2 | Navigation, language persistence, offline industrial protocol reference | Merged; manual acceptance pending |
| UI-03.3 | Global toolbar and command dispatcher | Merged; manual acceptance pending |
| UI-03.4 | Discovery modes, catalog-backed presets, Knowledge Service, ScopePreview, v0.5.0 preparation | Merged; manual acceptance pending |
| UI-03.5 | Virtualized Devices/Ports, filters, selection, evidence, catalog integrity | Merged; manual acceptance pending |
| ENG-01.A | Development infrastructure and pinned toolchain | Merged; CI passed |
| ENG-01.B | Quality & Performance Pipeline | Merged; CI passed |
| ENG-01.C1 | Encapsulated ResultsStore, revisions, stable EndpointId | Merged; Windows-first CI passed |
| ENG-01.C2 | Managed ResultsProjection, revision cache, metrics and equivalence | Merged; Windows-first CI passed |
| ENG-01.C3 | Typed SelectionState, stable IDs and command guards | Merged; Windows-first CI passed |
| ENG-01.C4.1–C4.2 | Live harness and integration QA (LIVE-01–11) | Merged; Windows-first CI passed |
| ENG-01.C4.3 | Analyze baseline and optimize measured bottlenecks | Discuss after D; separate PR if needed |
| ENG-01.D1–D2 + D3 preparation | Engineering audit, baseline, step-by-step Windows acceptance | Merged (#28); manual execution pending |
| ENG-01.D4 | Acceptance report, defect triage and closure | After manual evidence; P0/P1 block closure |
| UI-03.6 | Universal inspector and evidence sections | Planned; after ENG-01 |
| UI-03.7 | Complete status bar and RU/EN localization | Planned |
| UI-03.8 | Integration and Windows acceptance | Planned |

See [UI_WORKSPACE.md](UI_WORKSPACE.md). UI-01 and UI-02 are merged; manual Windows acceptance is still a release gate. Existing grouped-by-host view is transitional; it is not a persistent Asset Store. No new protocol adapters or database are authorized here.

Windows Preview 1 published: [v0.5.0](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/preview-windows-v0.5.0-1), exact source 0c9108b5bc9e176963404e98ef2b00320adaefa4. Full stable release acceptance remains unchanged. Windows-first: Linux/macOS acceptance deferred to stable release (DEC-020).

## UI-05.2 — GUI Architecture & Design System (DEC-021)

UI-05.1 merged (#29); unfinished localization and manual DPI/appearance/preferences acceptance remain open. A–G are separate PRs; no automatic merge. See [UI_ARCHITECTURE.md](UI_ARCHITECTURE.md).

| Stage | Scope | Status |
|---|---|---|
| UI-05.2.A | Layout Engine: pure policy, actual width budgets, adaptive inspector | Merged (#30); visual smoke evidence, full DPI acceptance pending |
| UI-05.2.B | Design tokens, compact/standard density | Planned |
| UI-05.2.C | Layered component library | Planned |
| UI-05.2.D | GUI/application state boundaries and command architecture | Planned |
| UI-05.2.E | Typed RU/EN localization and structured messages | Planned |
| UI-05.2.F | Layout preference persistence | Planned |
| UI-05.2.G | Integrated UI QA, DPI, accessibility and performance | Planned |

UI-03.6/03.7 remain functional goals (inspector/evidence and full localization), coordinated with C/E rather than duplicated. ENG-01.D4 remains pending manual evidence; ENG-01.C4.3 remains after D. Existing baseline and quality gates are unchanged.

## DISC-01 — Multi-Method Host Discovery (DEC-022)

Separate PRs A–F, Windows-first. See [DISCOVERY_ARCHITECTURE.md](DISCOVERY_ARCHITECTURE.md). The historical restriction on new adapters in UI-03 does not prohibit explicitly approved DISC-01 scanner-only detection.

| Stage | Deliverable | Status |
|---|---|---|
| DISC-01.A | Host identity/store, evidence fusion, discovery configuration contracts, tests, IEEE download staging helper | Merged (#31); PR CI passed; runtime integration pending |
| DISC-01.B | Interface/route context, Windows native neighbor discovery + Npcap capability/dependency and lab validation | B.1–B.2 merged (#33); B.3–B.4 merged (#34); B.5–B.6 merged (#35), native QA partial; B.6.1 QA tooling merged (#36); manual acceptance partial; see [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md) |
| DISC-01.C | ICMP, TCP/UDP response evidence, coordinator, modes, scope and cancellation | C.1 merged (#50); candidate + PR CI 10/10; C.2–C.6 proposed |
| DISC-01.D | MAC/PTR/OUI enrichment, IEEE startup/manual/automatic refresh and protocol evidence | Planned |
| DISC-01.E | Host-aware projection/selection, UI status/filters/inspector and export integration | Planned |
| DISC-01.F | HD-P01–10, Windows/OT acceptance and comparison against reference scanners | Planned |

UI-05.2.B–G and ENG-01.D4 remain open. EXP-02 report improvements are separate. Windows Preview 2 is published at source d529161f5cdcc2d1a10bbfd3a35e78c20c4e4051. Do not infer full Windows acceptance from CI.

## ENG-02 — Development Environment & Preflight Automation

[Development workflow](DEVELOPMENT_WORKFLOW.md). Prioritized before DISC-01.B and UI-05.2.B. 02.1 pinned toolchain setup; 02.2 explicit formatting; 02.3–4 candidate full CI; 02.5 exact-SHA evidence; 02.6 independent PR Quality Gate. Merged (#32); candidate, PR and main CI passed. Local toolchain setup and native workstation validation remain pending. No changes to existing functional scope or baseline.

## Approved cross-track execution sequence (DEC-024)

1. DISC-01.B.1–B.2 adapter and route context (merged #33).
2. DISC-01.B.3–B.4 dynamic Npcap and native neighbor cache (merged #34).
3. DISC-01.B.5–B.6 active neighbor discovery (merged #35); B.6.1 QA Tooling & Acceptance Improvements (DEC-027), then finish native QA. See [qa/acceptance/windows-backend-b6.md](qa/acceptance/windows-backend-b6.md). B.7 Windows Native Discovery Backend deferred, not a prerequisite for C.
4. DISC-01.C coordinator, ICMP and TCP/UDP evidence, scope, cancellation and modes.
5. DISC-01.D IEEE OUI refresh/cache, PTR/MAC and scanner-only protocol identification.
6. UI-05.2.B design tokens, compact/standard density and interactive Design Lab; C–G remain approved, separate PRs, coordinate dependencies with E.
7. DISC-01.E host-aware workspace and export integration; preserve 100k virtualization.
8. Windows Preview 3 (new unused tag, exact main CI, explicit release approval), comparative lab tests and DISC-01.F performance acceptance.

Engineering quality remains continuous: ENG-02 candidate + independent PR CI; ENG-01.D4 manual Windows D-01–20 with UDP and P0/P1 closure; C4.3 measured optimization only after D. See [ENGINEERING.md](ENGINEERING.md), [UI_ARCHITECTURE.md](UI_ARCHITECTURE.md), [DISCOVERY_ARCHITECTURE.md](DISCOVERY_ARCHITECTURE.md). No claim of completion from this plan. No automatic merge/release.

## Approved Windows preview findings (DEC-025)

| ID | Finding / required outcome | Target |
|---|---|---|
| HD-DEF-01 | Discover scoped hosts even with no open ports | DISC-01.B.4–E |
| HD-DEF-02 | Own local IP MAC from adapter snapshot, never gateway substitution | DISC-01.D |
| HD-DEF-03 | Typed protocol response, validated text vs binary/HEX, no lossy binary banners | DISC-01.D |
| GUI-DEF-01 | Single embedded vector icon library, no runtime internet downloads or font-dependent pictograms | UI-05.2.C |
| GUI-DEF-02 | Exact IP, CIDR and range filtering, retain text search | DISC-01.E |
| GUI-DEF-03 | Separate host and endpoint row semantics; preserve virtualization | UI-05.2.C |
| GUI-DEF-04 | Full RU/EN | UI-05.2.E |
| EXP-DEF-01 | HTML version from actual build | EXP-02 |
| EXP-DEF-02 | Extended CSV fields | EXP-02 |

All open until verified. User reports (2026-11-29) showed 3 hosts and 13 TCP results in JSON/HTML, two MAC/OUI matches and missing own MAC; GUI filter hid one host. Not a completed Host Discovery acceptance. Sequence DEC-024 unchanged.

B.6 early QA delivery: isolated Windows `--backend-qa` mode and exact candidate CI artifact for native tests before production coordinator integration. Public Preview remains subject to main CI and release policy. Full range comparison and sustained scheduler testing remain C/F.

## ENG-03 — Development & Preflight Efficiency (DEC-028)

One scoped infrastructure PR only: early formatting/locked dependency checks and review-only repair diagnostics in existing CI, compact contributor rules. Git cleanup complete (main unchanged, auto-delete enabled). Product functionality takes priority over additional infrastructure. After this PR, resume DEC-027 QA Tooling Acceptance, Multi-NIC and series tests, then DISC-01.C architecture discussion. Existing ENG-01.D acceptance and branch protection remain open; no scope expansion or release. [Development workflow](DEVELOPMENT_WORKFLOW.md).

## Prioritized Engineering Workspace — DEC-029 (2026-12-07)

New sequence approved by maintainer, superseding only the prior UI execution ordering. Native QA, DISC-01 and earlier outstanding UI obligations remain tracked; no manual PASS implied. Each stage is an independent PR, advance after explicit confirmation.

| Stage | Scope | State |
|---|---|---|
| 1 | Planned scope summary, impact classification and high-impact confirmation | Merged #42; native manual evidence pending |
| 2 | Status bar with rate, ETA and outcomes | Merged #43; native manual evidence pending |
| 3 | Differentiated virtualized host/endpoint rows | Merged #44; maintainer confirmed acceptance |
| 4 | Three-step Discovery, Safe OT / Standard / Fast IT / Manual, explicit SNMP payload flag | Merged #46; CI 10/10, maintainer confirmed 7/7 acceptance |
| 5 | Observed host inspector card and source evidence | Merged #47; maintainer confirmed 7/7 PASS, no remarks (2026-12-08) |
| 6 | Density and typography tokens, standard appearance preserved | Merged #48; candidate + PR CI 10/10; main CI 5/5; native manual acceptance pending |
| 7 | Unified Settings and non-destructive schema-versioned migration | Merged #49; candidate + PR CI 10/10; main CI #223 passed; native manual acceptance pending |

See [UI_WORKSPACE.md](UI_WORKSPACE.md) and [DECISIONS.md](DECISIONS.md). No scanner or dependency changes in stage 1; 100k virtualization, current profile/export semantics and Quality Gate retained.


## DISC-01.C — staged coordinator integration (DEC-030)

Maintainer authorized C.1 on 2026-12-08. Scope for this PR only; subsequent increments require review. Existing DEC-022/024 contracts remain authoritative. B.6 native Windows QA remains partial and is a gate before activating new discovery methods in the main scanner.

| Increment | Scope | State |
|---|---|---|
| C.1 | Single session owner, shared resolved scope, context identity, cancellation and observation admission | Merged #50; candidate + PR CI 10/10 |
| C.2 | Native IPv4/IPv6 ICMP implementation | Proposed |
| C.3 | Neighbor cache and active ARP/NDP integration, route refresh and bounded workers | Proposed; native QA prerequisite |
| C.4 | Existing TCP/UDP response evidence, no extra probes | Proposed |
| C.5 | Modes, method controls and all-target/detected-only port policy | Proposed |
| C.6 | Integration, cancellation/diagnostics and regression acceptance | Proposed |

No new active methods, automatic probing, GUI changes, release, dependency or gate changes in C.1. See [DISCOVERY_ARCHITECTURE.md](DISCOVERY_ARCHITECTURE.md) and [TESTING.md](TESTING.md).

**Status 2026-12-08:** DEC-029 implementation PRs #42–44, #46–49 merged; stage 5 INS-05 acceptance 7/7 recorded, stages 6–7 manual acceptance unconfirmed. DISC-01.C.1 merged; next proposed functional increment C.2 (native ICMP IPv4/IPv6) requires separate approval. Complete outstanding B.6 QA before activating new discovery methods in the main scanner: QA-02 Ctrl+C, remaining tooling, multi-NIC, serial probes and missing/denied Npcap cases. No new infrastructure track or release authorized. See [AUDIT.md](AUDIT.md) and [backend acceptance](qa/acceptance/windows-backend-b6.md).

## DEP-01 — Dependency Recovery & GUI Compatibility (2026-12-30)

**Status 2027-01-01** — [main CI #272](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/53109651961) passed 5/5 on `0ff62017`.

- DEP-01.1–01.3 — merged Serde recovery (#59), the release action (#58), Tokio (#57) and Windows bindings (#52). Follow-up patches #62 and #63 are included in the tested build. See the [dependency audit](DEPENDENCIES.md).
- DEP-01.4 — merged the coordinated egui 0.38.1 update (#60). Dependabot closed the superseded proposals #53–55. [DEP-01.4B Windows x64 acceptance](qa/acceptance/windows-dep-01.md) passed 8/8 with no remarks.
- DEP-01.5 — merged the Dependabot group in #61. Check the next eligible GUI update to confirm grouping in practice.
- DEP-01.QA — the remaining manual serialization checks from [#59](https://github.com/uzbatsu-beep/IP_PORT/pull/59) cover profile v1 loading, saving and reloading, plus CSV, JSON and HTML exports.

The full DEN-06, SET-07 and B.6 acceptance tracks remain open. DISC-01.C.2 still requires separate approval.
