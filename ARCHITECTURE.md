# Архитектура и текущее состояние

Актуализировано по Windows Preview 0.5.0 (2026-11-27); нижние исторические разделы v0.4.0 сохранены для трассируемости. Этот документ описывает реализованную архитектуру, ограничения и исторические проектные решения; актуальные приоритеты — в [ROADMAP.md](ROADMAP.md).

## Назначение

IP / PORT Scanner — настольный сканер адресов и портов с отзывчивым графическим интерфейсом.
Релиз **v0.4.0** выполняет TCP-connect и UDP-зондирование IPv4/IPv6, поддерживает DNS-цели и исключения адресов, фоновые PTR/MAC/OUI, экспорт CSV/JSON/HTML и сохраняемые профили. Пользователь управляет областью, параллельностью, таймаутами и отменой работы.

## Компоненты и поток данных

1. `src/main.rs` создаёт окно eframe (начальный размер 1180×760, минимум 880×560).
2. `src/app.rs` хранит состояние формы, результаты, прогресс и дескриптор сканирования;
   обрабатывает события и запускает экспорт.
3. `src/ui/sidebar.rs` показывает настройки, пресеты и прогресс, вызывает парсеры перед запуском.
   `src/ui/results.rs` фильтрует и сортирует данные для таблицы, поддерживает плоский вид (`Flat`)
   и древовидную группировку по хостам (`GroupedByHost`); `src/ui/theme.rs` задаёт тему.
   `src/ui/quick_actions.rs` генерирует команды для веб/SSH/БД, формирует контекстное меню и панель-инспектор быстрых действий.
   `src/ui/rtt_view.rs` рассчитывает статистику времени отклика (Min, Avg, Median, p95, Max) и рисует
   адаптивную цветную гистограмму распределения задержек и сводный прогресс-бар.
4. `src/scanner/targets.rs` разбирает и дедуплицирует цели и порты.
   `src/scanner/mod.rs` запускает отдельный поток с Tokio-рантаймом и пулом асинхронных воркеров.
   `src/scanner/probe.rs` выполняет TCP connect с таймаутом и сопоставляет порт с именем сервиса.
   `src/scanner/udp.rs` выполняет UDP-зондирование с RFC-пробами сервисов и трёхпозиционной классификацией исходов.
   `src/scanner/interfaces.rs` выполняет кроссплатформенное обнаружение локальных интерфейсов и форматирование меток.
   При указании адреса привязки (`bind_addr: Option<IpAddr>`), исходящие TCP (`TcpSocket::bind`) и UDP (`UdpSocket::bind`)
   сокеты связываются с локальным адресом источника до вызова подключения/отправки.
   `src/scanner/presets.rs` предоставляет протокол-зависимые наборы портов и алгоритм сжатия диапазонов.
5. Движок передаёт `Started`, `Open` и `Progress` через ограниченный канал Tokio на 4096 событий.
   Итоговое `Finished` или `Failed` передаётся отдельно и читается после закрытия и опустошения
   очереди; это позволяет завершиться при заполненном канале и не потерять уже поставленные
   события. UI обрабатывает не более 1024 событий за кадр и запрашивает немедленный следующий кадр,
   пока есть очередь. Отмена использует `CancellationToken`; уничтожение `ScanHandle` также отменяет
   запуск. `src/export.rs` записывает снимок результатов в CSV, JSON или автономный HTML.

Параллельность проверок ограничена настройкой 1–1024; у создаваемого Tokio-рантайма 2–16
потоков. RTT в результатах — время успешного TCP connect, а не ICMP ping или задержка приложения.

## Компоненты v0.4.0, владеющие данные и потоки

| Компонент | Назначение | Ограничение / гарантия |
|---|---|---|
| `scanner/scope.rs` | Парсинг исключений одиночных IPv4/IPv6, CIDR и диапазонов | Правила проверяются до старта, применяются к разрешённым A/AAAA перед TCP/UDP пробами; пустая допустимая область запрещена |
| `host_info.rs` | Два фоновых PTR-обработчика и чтение OS ARP/NDP-кэша | Очередь 512 запросов с повторной подачей из GUI backlog; системный resolver может заблокировать обработчик, таймаут только диагностический |
| `host_info.rs` (Windows) | `GetIpNetTable2` и `FreeMibTable` | Read-only IP Helper API; MAC не приписывается неоднозначному IPv6 link-local IP на нескольких адаптерах |
| `oui_registry.rs` | Офлайн IEEE MA-L/MA-M/MA-S, longest-prefix lookup | 24/28/36 бит; локально назначенные и multicast MAC не получают недостоверного производителя |
| `oui_store.rs` | Проверка и фоновое сохранение/восстановление CSV | До 16 МиБ на входной файл, staging `.new`, резервная копия `.bak`, восстановление старой версии после прерванной замены |
| `scanner/services.rs` | Имена сервисов по портам, загрузка внешних реестров | Таблица из 65 536 записей выделяется в heap; имена в результатах сканирования — owned String, не зависят от последующего Reset |
| `app.rs` | Состояние GUI, диспетчеризация событий, кэш результатов, экспорт и OUI-задачи | Ни сетевой PTR, ни парсинг больших IEEE CSV не выполняются непосредственно в кадре egui |
| `profile.rs` | JSON-профили конфигурации | Сохраняются исключения, опции PTR/MAC и мягкий порог PTR; старые профили получают значения по умолчанию |

**Поток сканирования:** `Targets` → локальный разбор и предварительная валидация → A/AAAA резолв в Tokio → применение `Exclusions` → распределение портовых проб → события в UI → необязательное фоновое обогащение хостов → снимок результатов для экспорта. Чтение MAC/OUI — отдельная информационная операция, а не обход всех адресов ARP-пакетами.

**Мягкий PTR-порог:** `ptr_soft_deadline_ms` принимает 500–30 000 мс. `HostInfoEvent::Started` запускает отсчёт, `Finished` снимает учёт; превышение отображается, но вызов `dns_lookup::lookup_addr` не прерывается. Это *не* SLA DNS и *не* гарантированный сетевой таймаут.

**Срок жизни реестров:** приложение копирует проверенные официальные CSV в пользовательский каталог при успешном импорте; при старте файлы восстанавливаются асинхронно. `Reset OUI` удаляет локальные копии. Путь и практические ограничения описаны в [OUI_DATA.md](OUI_DATA.md). Данные содержат публичные имена производителей, а не результаты сканирования.

**Точки для дальнейшего улучшения:** hard deadline и отмена блокирующих системных DNS-вызовов потребуют смены resolver-архитектуры; поддержка `fe80::...%zone` и реальная маршрутизация по интерфейсу пока отсутствуют. Нагрузочные испытания на реальных OT-сетях не заменяются CI-тестами.

## Поддерживаемый ввод и результаты

- По одной цели на строку: одиночный IPv4 или IPv6, CIDR IPv4/IPv6, диапазоны IPv4 (`start-end`)
  и IPv6 (`start_v6-end_v6` до 65 536 адресов), а также DNS-имена хостов (`localhost`, `example.com`, `scanme.nmap.org`);
  пустые строки и строки, начинающиеся с `#`, игнорируются. Идентификаторы зон IPv6 (`%eth0`, `%1`) отклоняются
  с явным диагностическим сообщением (link-local зоны специфичны для интерфейсов и требуют сокетного связывания на уровне интерфейса).
- **Синтаксическая валидация и асинхронный Dual-Stack резолвинг DNS (RFC 1123 / RFC 952):**
  - При редактировании целей в UI разбор выполняется синхронно и строго локально: валидируются правила RFC 1123
    (длина метки 1–63, суммарно $\le 253$ символов, допустимы `[a-zA-Z0-9-_]`, TLD не может быть чисто числовым),
    без вызова сетевых функций DNS. Это гарантирует отсутствие задержек и фризов отрисовки egui.
  - Предпросмотр объёма задания отображает количество прямых адресов и число доменных имён: `Planned scope: 2 targets (1 hostname) × 3 ports (~6 probes)`.
  - При старте сканирования Tokio-рантайм асинхронно разрешает все доменные имена (`tokio::net::lookup_host`)
    с таймаутом 3.0 секунды на запрос и поддержкой мгновенной отмены через `CancellationToken`.
  - Для каждого имени извлекаются все ассоциированные IPv4 (A) и IPv6 (AAAA) адреса; полученные IP объединяются с прямыми
    целями и дедуплицируются в общем множестве `seen: HashSet<IpAddr>`. Ошибки NXDOMAIN или таймаута DNS штатно
    прерывают запуск и отображаются в статусе (`ScanEvent::Failed`). Общее число адресов после резолва проверяется на лимит 65 536.
- Не более 65 536 уникальных адресов на запуск; IPv4 CIDR не шире `/16`, IPv6 CIDR не шире
  `/120`. Адреса CIDR разворачиваются через `ipnet::hosts()`; повторяющиеся адреса удаляются.
- Порты 1–65535, отдельные значения и диапазоны через запятую или пробельные символы;
  повторения удаляются, список сортируется. Есть пресеты Common, Web, Database и Remote.
- Отображаются только успешные подключения. Столбцы: адрес, порт, предполагаемый сервис и RTT.
  Фильтр ищет текст в адресе, порту и сервисе; заголовки управляют сортировкой.
- Экспортирует весь текущий вектор результатов в порядке поступления, независимо от фильтра
  и сортировки. При экспорте во время сканирования файл содержит результаты на момент вызова.
  Форматы содержат `ip`, `port`, `service`, `rtt_ms`.
- Сервис определяется через базу соответствий портов (`ServicesDb`) со временем доступа O(1):
  по умолчанию загружен встроенный срез Nmap/IANA, поддерживается автообнаружение через
  переменную окружения `IP_PORT_SERVICES_PATH`, локальные файлы (`nmap-services`, `services.txt`)
  и загрузка внешних файлов через интерфейс (поддерживаются форматы `nmap-services`, `/etc/services`
  и IANA CSV). Это предположение по номеру порта, а не идентификация протокола по баннеру.
    При включении опции *Grab service banners* движок выполняет чтение приветственного сообщения
    (SSH, FTP, SMTP, VNC, POP3, IMAP) либо отправляет легковесный проверочный запрос (HTTP HEAD).
    Если сервис подтверждён по сигнатуре баннера, он помечается как `service_verified: true` с индикатором `✔` в UI.
    Если ответ не распознан или не поступил, сервис остаётся предположением по базе портов (`service_verified: false`).
    Захват баннеров использует отдельный настраиваемый таймаут (100–5000 мс, по умолчанию 1000 мс) и строго
    ограничен чтением до 2048 байт на соединение, что предотвращает утечки памяти и блокировки.
    Исходы проб классифицируются как успешное TCP-подключение (`Open`), отказ соединения (`Refused`),
    таймаут (`TimedOut`), недоступность сети/хоста (`Unreachable`, например при отсутствии IPv6-маршрута)
    или другая ошибка (`Error`). Отказы, таймауты, недоступность и ошибки хранятся только в агрегированных
    счётчиках, без записи адреса и порта; в UI они показаны как сводка. Отказ соединения — наблюдаемый отказ TCP,
    а таймаут не доказывает, что порт закрыт (причиной могут быть фильтрация или потеря пакетов).
- **UDP-сканирование и неоднозначность исходов (RFC 768 / RFC 1812):**
  - Поддерживается переключение протокола сканирования `[TCP]` / `[UDP]`.
  - В отличие от TCP, протокол UDP не ориентирован на соединение и не производит трехстороннего рукопожатия.
    Движок использует подключенный UDP-сокет (`tokio::net::UdpSocket::connect`), позволяющий ядру ОС ассоциировать
    сокет с целевым адресом и возвращать асинхронные ошибки ICMP Destination Unreachable (Port Unreachable).
  - Ошибки сокетов классифицируются платформонезависимо: `WSAECONNRESET` (10054) на Windows и `ECONNREFUSED` (111, 61)
    на Linux/macOS транслируются в `ProbeOutcome::Refused` (порт закрыт). Ошибки `ENETUNREACH` и `EHOSTUNREACH` транслируются в `ProbeOutcome::Unreachable`.
  - **Трёхпозиционная модель результатов UDP:**
    1. **`Open`:** от целевого сервиса получен явный ответный датаграмм (`recv > 0`). Это строго подтверждённый открытый порт.
    2. **`Open|Filtered`:** отправка пробы завершилась по таймауту без ответа и без ICMP-ошибки. В соответствии с RFC 768 и RFC 1812
       такой исход принципиально неоднозначен: на порту может работать служба, не отвечающая на данный payload, либо пакет
       или обратный ICMP были отфильтрованы брандмауэром. В таблице помечается бейджем `? (open|filtered)` с поясняющим тултипом
       и учитывается в отдельном счётчике `Open|Filtered` в сводке сканирования.
    3. **`Closed` (Refused):** ядро ОС зафиксировало ICMP Port Unreachable. Учитывается в агрегированном счётчике `Closed (refused)`.
  - **Протокольные payload-пробы:** для стандартных UDP-служб отправляются RFC-валидные запросы:
    - DNS (порт 53): стандартный A-query (RFC 1035).
    - NTP (порт 123): клиентский запрос NTPv4 (RFC 5905, 48 байт, режим Client).
    - SNMP (UDP/161): только при явном `snmp_probe=true` используется существующий SNMPv2c GetRequest (community `public`, sysDescr); иначе обычный однобайтный UDP-зонд без подтверждения SNMP. Флаг фиксируется в ScanConfig и снимке подтверждения запуска; поле профиля JSON v1 необязательно (по умолчанию false).
    - NetBIOS Name Service (порт 137): Node Status Request (RFC 1002, 50 байт).
    - Универсальный fallback: однобайтовый зонд `b"\0"` для минимизации ложных дропов и корректного детектирования эхо-ответов.
  - **ICMP Rate Limiting и ограничение конкурентности:** ядра ОС (в частности Windows и Linux) жестко ограничивают
    частоту генерации ICMP Destination Unreachable. Сканирование UDP на высокой параллельности (>64) приводит к потере
    ICMP-ответов и ложной классификации закрытых портов как `Open|Filtered`. В интерфейсе добавлена рекомендация
    устанавливать параллельность $\le 64$ для UDP, а при переключении с TCP на UDP значение конкурентности автоматически
    снижается до 32, если оно превышало 64.

## Оценка и ограничения сетевых расширений (DNS, интерфейсы, прокси)

Ниже сохранена предреализационная оценка Этапа 4. Упомянутый в прежних версиях `network_features_evaluation.md` не входит в текущий репозиторий; выводы, применимые к выпущенной версии, консолидированы здесь:

1. **DNS-имена (Hostnames / FQDN в целях):**
   - *Критическое ограничение:* вызов системного резолвера (`lookup_host`) непосредственно в UI-потоке недопустим, так как заблокирует отрисовку egui на 0.5–10 секунд при задержках или недоступности DNS.
   - *Архитектурное решение:* синтаксическая валидация (RFC 1123) на этапе ввода в UI без сетевых обращений; фактический асинхронный резолв выполняется в фоне либо при старте сканирования до распределения задач по воркерам.
   - *Семейства адресов (Dual-Stack):* извлечение всех возвращённых A (IPv4) и AAAA (IPv6) записей с дедупликацией в общем пуле `seen: HashSet<IpAddr>` и защитой от превышения лимита `MAX_TARGETS = 65 536`.
   - *Статус v0.4.0:* реализовано: локальная валидация целей и разрешение A/AAAA до сетевых проб.

2. **Выбор сетевого интерфейса (Network Interface Binding):**
   - *Кроссплатформенность и привилегии:* привязка к имени интерфейса (`SO_BINDTODEVICE` на Linux) требует root/`CAP_NET_RAW` и платформозависима (`IP_BOUND_IF` на macOS, `IP_UNICAST_IF` на Windows).
   - *Архитектурное решение:* привязка сокета к локальному IP-адресу выбранного интерфейса (`bind(local_ip:0)`). Это полностью переносимо, безопасно и работает без повышенных привилегий.
   - *Ограничения:* если интерфейс имеет только IPv4-адрес, сканирование IPv6-целей выдаёт немедленный `Unreachable`. При параллельности до 1024 воркеров возрастает риск исчерпания эфемерных портов для конкретного 4-tuple.
   - *Статус v0.4.0:* реализовано связывание TCP/UDP-сокета с IP-адресом источника; это не привязка к имени сетевого интерфейса.

3. **Проксирование (SOCKS5 / HTTP CONNECT):**
   - *Критические противоречия:* 
     1. Полная потеря детекции закрытых портов в UDP: ни SOCKS5, ни HTTP CONNECT не пробрасывают ICMP Port Unreachable; HTTP CONNECT вовсе не поддерживает UDP, а SOCKS5 `UDP ASSOCIATE` часто отключен на серверах. Все молчащие порты станут ложно-положительными `Open|Filtered`.
     2. Узкое горлышко производительности: многошаговый хэндшейк прокси на каждое подключение перегрузит локальный прокси при высокой параллельности сканирования и исказит измерение RTT.
   - *Статус:* отложено; реализация в ядре сканера нецелесообразна до завершения базовых сценариев. При необходимости допустим только опциональный экспериментальный TCP-режим с жестким ограничением параллельности ($\le 16$).

## Реализованные решения v0.4.0 и будущие возможности v0.5.0–v0.6.0

На основе исследования потребностей системных администраторов и инженеров по безопасности определены архитектурные принципы реализации следующих компонентов:

1. **Обратный DNS-резолвинг (Reverse DNS / PTR Lookup, v0.4.0):**
   - *Архитектурный принцип:* Вызовы PTR-резолвера для обнаруженных IP не должны встраиваться в синхронный цикл воркеров зондирования портов, чтобы задержки DNS-серверов не замедляли общий ход сканирования.
   - *Фактическая реализация:* два фоновых worker-потока вызывают **синхронный системный** `dns_lookup::lookup_addr` для уникальных IP. Очередь ограничена 512 запросами, дополнительные адреса повторно подаются из backlog; результаты/ошибки и время запроса сохраняются в `HostInfo`. UI-поток не блокируется, однако жёсткой отмены зависшего системного резолвера нет.

2. **Определение MAC-адресов и вендоров (MAC & OUI Lookup, v0.4.0):**
   - *Безопасность и привилегии:* Прямая отправка сырых Ethernet-фреймов (Raw Sockets / pcap) требует прав администратора (root/admin/WinPcap/Npcap). Для сохранения принципа **zero-privilege portability** извлечение MAC-адресов выполняется через чтение системной таблицы ARP:
     - Windows: **read-only** `GetIpNetTable2` для IPv4/IPv6 с освобождением `FreeMibTable`; `SendARP` не используется.
     - Linux: чтение системного псевдофайла `/proc/net/arp`.
   - *База OUI:* компактные встроенные соответствия и импортируемые локальные хеш-таблицы IEEE MA-L/MA-M/MA-S (24/28/36 бит) с поиском наиболее длинного префикса. Файлы CSV сохраняются в каталоге пользователя, Интернет при импорте не запрашивается.

3. **Исключения и черные списки (Scope Exclusions / Blacklist, v0.4.0):**
   - *Точка интеграции:* Модуль `scanner::scope` парсит исключения; `scanner::run` удаляет исключённые адреса **после DNS A/AAAA-разрешения** и **до создания TCP/UDP-проб**.
   - *Эффективность:* фильтрация `resolved_targets.retain(...)` выполняется до очереди проб. Приложение не выполняет TCP/UDP-зондирование исключённых IP; предварительный DNS-запрос по FQDN и иной системный трафик — отдельные операции.

4. **Инспектор сертификатов TLS/SSL (X.509 Certificate Inspector, v0.5.0):**
   - *Принцип легковесности:* Избегать тяжёлых внешних C-библиотек (OpenSSL). Использовать pure-Rust парсинг сертификатов в формате DER/X.509 при захвате баннеров на защищённых портах (443, 8443, 993, 8080).
   - *Извлекаемые метаданные:* Subject Common Name (CN), эмитент (Issuer), срок действия (`Not After`), индикатор просроченности/скорого истечения ($<30$ дней) и список SAN (Subject Alternative Names), позволяющий обнаруживать скрытую инфраструктуру.

5. **Детектор изменений (Scan Diff / Configuration Drift, v0.5.0):**
   - *Чистая модель данных:* Сравнение двух снимков `Vec<ScanResult>` (текущего и ранее сохранённого в JSON) в виде структуры `ScanDiff { added: Vec<ScanResult>, removed: Vec<ScanResult>, modified: Vec<(ScanResult, ScanResult)> }`.
   - *Изоляция UI:* Сравнение выполняется детерминированно в памяти, без сетевых операций, с мгновенным переключением визуального фильтра «Только изменения».

6. **Headless CLI-режим (v0.6.0):**
   - Точка входа `main.rs` проверяет аргументы командной строки (`--cli`). Если флаг присутствует, GUI (`eframe::run_native`) не инициализируется; создаётся Tokio-рантайм, запускается движок сканера с выводом в stdout и записью в файл отчёта.

## Известные технические ограничения

- Пары адресов и портов выдаются по индексу, а общее количество вычисляется с проверкой
  переполнения. Списки адресов и портов хранятся в памяти. Результаты хранятся только для открытых
  портов и ограничены 100 000 строками; дополнительные открытые исходы считаются, но не сохраняются.
  Закрытые/отказанные, таймауты и прочие ошибки представлены агрегированными счётчиками и не создают
  запись на каждую пробу. Ограничение снижает риск чрезмерного роста памяти, но не ограничивает время
  выполнения сканирования.
- **Пресеты портов с привязкой к протоколам (`scanner::presets`):**
  - Поддерживается контекстный выбор списков портов в зависимости от активного протокола (TCP vs UDP).
  - Для TCP доступны: `Common` (20 портов), `Top 100` (стандартный Nmap Top-100), `Web` (80, 443, 3000, 5000, 8000, 8080, 8443...),
    `Database` (MySQL, Postgres, MSSQL, Oracle, Mongo, Redis), `Remote` (SSH, Telnet, RDP, VNC, WinRM) и `1-1024` (системные).
  - Для UDP доступны: `Common UDP` (15 основных служб: DNS, DHCP, TFTP, NTP, NetBIOS, SNMP, Syslog, OpenVPN, WireGuard),
    `Top 20 UDP`, `VPN / Infra` (IKE, OpenVPN, WireGuard, L2TP) и `Discovery` (mDNS, SSDP, NetBIOS, DHCP).
  - Поддерживается два режима применения: одиночный клик полностью заменяет поле ввода портов, а клик с зажатой клавишей `Ctrl` или `Shift`
    активирует режим объединения без дублирования (`apply_preset`), автоматически сжимая непрерывные последовательности в диапазоны (например, `80-84`).

- Таблица хранит форматированные строки и кэширует видимые индексы; фильтрация/сортировка
  повторяется при изменении результатов, фильтра или порядка сортировки. Сортировка по-прежнему
  синхронная и может быть заметна при очень больших наборах результатов.
- Поток событий ограничен бюджетом в 1024 события на кадр. Нагрузочный замер на 20 000 синтетических
  результатов (AMD Ryzen 5 5600X, 32GB RAM, Windows 10 x64) подтверждает высокую отзывчивость:
  приём 20k событий за 51.7 мс (~386 500 событий/с), сортировка за 1.3–3.8 мс, текстовый фильтр за 19.3 мс,
  среднее время полного кадра egui 7.35 мс (136 FPS, p95 = 6.03 мс), что с запасом укладывается в 16.6 мс (60 FPS).
- Прогресс передаётся раз в 50 завершённых проверок и может временно отставать. События от
  параллельных воркеров могут поступать не по порядку, поэтому UI сохраняет наибольшее значение.
  Во время сканирования UI показывает elapsed, среднюю скорость завершённых проверок и ETA,
  вычисленную по этой средней скорости; оценки приблизительные. При отмене проверка, результат
  которой ещё не поставлен в очередь, может не учитываться.
- Обработаны и покрыты тестами ошибки инициализации Tokio-рантайма, паники воркера,
  создания системного потока и отмены активной пробы. Ручная smoke-проверка
  Windows подтвердила отображение UI, предпросмотр и валидацию (порт 0 отклоняется), остановку,
  фильтрацию и экспорт: CSV/JSON совпали и содержали все 13 найденных результатов при активном
  фильтре. Автоматические тесты покрывают масштабирование окна (880×560 .. 4K), DPI-скейлинг (100%–200%),
  контрастность палитры по стандарту WCAG AAA (12.86:1 при sRGB/Display P3 и 9.68:1 при Apple linear gamma),
  динамическую схему модификаторов (Ctrl/Cmd), полную клавиатурную навигацию по результатам (стрелки Up/Down, Home, End,
  Enter/Space) и клавиатурные сочетания на схемах Linux и macOS (Enter, Escape, C, F, E, Shift+E).
  Таблица результатов визуально очищена от вертикальных разделителей колонок (без сеточного шума).
  Ручной прогон GUI на физических Linux/macOS ещё не выполнялся.
- Профили настроек хранятся в версионируемом JSON (версия 1): цели, порты, таймаут, конкурентность и протокол (`"tcp"` / `"udp"`).
  Для обратной совместимости при отсутствии поля `protocol` в ранее сохранённых профилях используется значение по умолчанию `"tcp"`.
  Загрузка отклоняет неизвестные поля/версии, некорректные цели/порты и значения вне диапазонов UI;
  состояние приложения обновляется только после успешной полной проверки. Файловые операции профилей выполняются синхронно.
- Экспорт получает снимок результатов в момент вызова, независимо от фильтра/сортировки; запись CSV/JSON с потоковым
  экранированием выполняется в отдельном системном потоке через `BufWriter`. Формат версионирован (схема v1):
  - **CSV v1:** заголовок `CSV_HEADER_V1 = "ip,port,service,rtt_ms"`, экранирование по RFC 4180.
  - **JSON v1:** массив объектов с типизированными полями `ip` (str), `port` (u16), `service` (str), `rtt_ms` (f64), а также расширенными полями `protocol` ("tcp" / "udp") и `state` ("open" / "open|filtered"), экранирование по RFC 8259.
  - **HTML Report (`export::save_html`):** полностью автономный одностраничный отчёт (self-contained, 0 внешних HTTP/CDN-зависимостей) с адаптивной тёмной темой, карточками агрегированных метрик (порты, хосты, TCP/UDP, Min/Avg/Max RTT), клиентским полнотекстовым поиском, переключателями протоколов, сортировкой таблиц по клику на заголовки и строгим экранированием HTML-сущностей от XSS (`escape_html`).
  - **Совместимость:** будущее расширение схемы (v2+) гарантирует сохранение базовых полей и добавление новых атрибутов только в конец строк/объектов.
  UI опрашивает завершение, показывает ошибку I/O или ссылку на сохранённый файл; одновременный второй экспорт блокируется.
  Timestamp-имя по умолчанию: `scan_results_YYYYMMDD_HHMMSS.{ext}`. Нагрузочный тест подтверждает изолированность снимка (добавление 500 результатов во время записи) и сохранение статуса сканирования при записи 20 000 строк.
- Автоматические тесты (96 тестов; Windows, 2026-11-18) покрывают ввод/предпросмотр, диапазоны IPv4 и IPv6,
  DNS-имена хостов (синтаксическую валидацию RFC 1123, нормализацию регистра, локальное разрешение `localhost`,
  дедупликацию с IP-адресами, диагностику ошибок резолвинга/NXDOMAIN, таймауты и отмену во время DNS-запроса),
  диагностику zone identifiers, проверку loopback `::1`, профили (round-trip, версия/поля, валидацию, обратную совместимость по протоколу и атомарное применение),
  экспорт на больших наборах во время сканирования, форматную совместимость CSV/JSON v1, экранирование спецсимволов,
  генерацию интерактивного автономного HTML-отчёта, ошибки файловой системы и генерацию timestamp-имён, генерацию заданий, классификацию исходов проб (`Open`, `Refused`,
  `TimedOut`, `Unreachable`, `Error`), агрегирование без хранения закрытых результатов и лимит 100 000 открытых результатов,
  опциональный захват баннеров сервисов (greeting баннеры SSH/FTP/SMTP, probe-баннеры HTTP с автоматическим извлечением заголовков веб-страниц `<title>`, декодированием HTML-сущностей, таймауты молчащих серверов без потери открытого статуса,
  очистку и усечение до 160 символов, определение протоколов и сквозной сбор в сканере),
  UDP-зондирование (генерацию RFC-запросов DNS/NTP/SNMP/NetBIOS, классификацию ошибок сокетов `WSAECONNRESET`/`ECONNREFUSED`,
  детектирование ответов датаграмм как `Open`, классификацию таймаута как `OpenFiltered` и сквозное UDP-сканирование в рантайме),
  локальные TCP/UDP-порты, отмену при заполненном канале и в активной пробе, повторный запуск, ошибки рантайма,
  создания потока и воркера, монотонность прогресса, инвалидацию кэша таблицы, нагрузочные замеры,
  масштабирование/DPI, контрастность WCAG при разных профилях гаммы, клавиатурную навигацию и сочетания Linux/macOS,
  всплывающие toast-уведомления, а также парсинг форматов баз сервисов (nmap-services, /etc/services, IANA CSV)
  и динамическое переопределение базы сервисов. Нет физической GUI-проверки на Linux/macOS.

## Непрерывная интеграция, выпуск и платформенная поддержка

- **MSRV (Minimum Supported Rust Version):** зафиксирован на `Rust 1.95.0` (`rust-version = "1.95"` в `Cargo.toml`, обусловлен зависимостями экосистемы egui/eframe 0.38.1). Редакция: `edition = "2024"`.
- **Автоматический CI пайплайн (`.github/workflows/ci.yml`):**
  - `Formatting`: pinned Rustfmt, Markdown, locked metadata и инженерные скрипты на Ubuntu; диагностика исправлений только для review.
  - `Test & Clippy`: Windows x64, pinned Rust 1.100.0, `cargo clippy --locked --all-targets -- -D warnings`, функциональные и изолированные performance tests, optimized Performance QA и locked release build с артефактами. Linux/macOS — отдельный Cross-platform Acceptance перед стабильным выпуском.
  - `Minimum Supported Rust Version`: `cargo +1.95.0 check --locked --all-targets` на Windows.
  - `Dependency Audit`: закреплённые cargo-audit/cargo-deny, проверка lockfile и политики; `Quality Gate` требует успеха всех четырёх заданий. Candidate push и независимый PR CI по точному SHA.
- **Автоматический релизный пайплайн (`.github/workflows/release.yml`):**
  - Запускается по тегам `v*.*.*`.
  - Матричная кросс-компиляция под 4 целевые платформы:
    - Windows x64 (`x86_64-pc-windows-msvc`) -> `.zip`
    - Linux x64 (`x86_64-unknown-linux-gnu`) -> `.tar.gz`
    - macOS Apple Silicon (`aarch64-apple-darwin`) -> `.tar.gz`
    - macOS Intel (`x86_64-apple-darwin`) -> `.tar.gz`
  - Упаковывает бинарные файлы вместе с `README.md`, `LICENSE` и `CHANGELOG.md`.
  - Вычисляет контрольные суммы `SHA256SUMS.txt` и публикует GitHub Release через закреплённый SHA `softprops/action-gh-release` (v3.0.5).
- Руководство по установке, зависимостям и шагам сборки доступно в [PACKAGING.md](PACKAGING.md).
- История изменений проекта ведётся по стандарту Keep a Changelog в [CHANGELOG.md](CHANGELOG.md).

## Локальная проверка

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo run
```

Для ручной проверки используйте контролируемые локальные сервисы, в том числе `127.0.0.1` и,
при доступности IPv6, `::1`. Проверяйте запуск, прогресс, остановку, повторный запуск, фильтр,
сортировку и экспорт. GUI и работа на каждой платформе требуют отдельной ручной проверки;
успешные модульные тесты сами по себе её не заменяют.


## UI-03.1 — Workspace shell

The egui composition moves to `src/ui/workspace.rs`. App retains network task lifecycle, event handling, keyboard shortcuts, results and profiles. Workspace owns navigation and shell language. It renders header, status strip, navigation, existing context controls, center results and a right observed-host inspector. At narrow widths the inspector is a collapsible region above results. The shell uses current result rows and cached host metadata only; it does not introduce Asset identity, active protocol discovery or storage. See [UI_WORKSPACE.md](UI_WORKSPACE.md).


UI-03.2 adds typed routes in navigation.rs, original vector icons in icons.rs, route rendering in views.rs, and independent language preferences. Shared App owns the network engine and continues polling regardless of route. The bundled JSON protocol catalog is read-only and has no dependency on scanner probe dispatch. See [INDUSTRIAL_PROTOCOLS.md](INDUSTRIAL_PROTOCOLS.md).


UI-03.3 centralizes application actions in `ui/commands.rs`. Toolbar and keyboard handlers use identical state guards; route-local reports call the same dispatcher. `ui/toolbar.rs` renders the global two-level panel using shared App state and a snapshot of successfully spawned scan inputs. Scanner and export lifecycles remain independent of the active route.


UI-03.4 adds `knowledge_service.rs` as the shared read-only catalog/source facade; discovery.rs consumes curated catalog record IDs and existing port parsing/formatting helpers. The catalog is not the scanner's service registry or a probe dispatch table. Scope validation remains exclusively in App::refresh_input_preview and InputCache. UI modes are transient; profile v1 remains unchanged.


UI-03.5 extends App's cached result view with ResultFilters, independent host sorting and a lightweight DeviceRow index projection invalidated by view or expansion changes. Both views use virtualized table rows; raw storage and network event stream are unchanged. Host-only selection prevents arbitrary endpoint actions. Knowledge catalog validates internal integrity once at load.


## ENG-01 foundation

[ENGINEERING.md](ENGINEERING.md) defines the staged engineering plan. A changes toolchain, validation and documentation only. C will extract ResultsStore, ResultsProjection and typed SelectionState from App while preserving existing raw observations, scope validation, profile v1, export and scan lifecycle. No decomposition is claimed completed by A.


## ENG-01.C1 — ResultsStore (DEC-016)

`src/results/store.rs` owns a single vector of immutable ResultRow values (raw ScanResult and derived display strings), bounded to 100,000 observations. No second live ScanResult vector. App coordinates accepted events, host enrichment, cache invalidation and export; immutable slices/iterators feed projection, and export creates an owned snapshot on demand. A generation/index EndpointId identifies individual observations including duplicate IP/port; clearing invalidates previous generations. Revision increments for accepted observations and clear, not rejected overflow. RTT cache uses the revision. Existing index-based projection remains in App until C2; selection conversion to IDs is C3. Scanner protocol, profile v1, evidence and exports are unchanged. Windows-first CI during development; deferred Linux/macOS checks at acceptance.


## ENG-01.C2 — Managed ResultsProjection (DEC-017)

`src/results/projection.rs` owns settings, revision keys, visible indices, host groups, expansion and flattened device rows. `filters.rs`, `sorting.rs` and `grouping.rs` are independent of App/egui. Store revision changes and explicit host metadata invalidation trigger the full pipeline; endpoint sort reuses matching indices and rebuilds groups, host sort only reorders groups, expansion only rebuilds flattened rows. Sort ties preserve original insertion order regardless of direction; children preserve Ports sort order. Host metadata is private in App and exposed read-only, with invalidation on enrichment and OUI refresh. No change to existing ASCII search, evidence semantics, filters, exports, selection, or widgets. One vector of matching endpoint indices; no extra copy of raw observations. C3 typed selection and C4 live QA remain separate.


## ENG-01.C3 — Typed SelectionState (DEC-018)

`src/results/selection.rs` owns one private selection: None, Host(IpAddr) or Endpoint(EndpointId). App validates user transitions against the authoritative ResultsStore; `index_of` resolves generation-scoped IDs in O(1). A host selection never carries an endpoint ID. Host membership is checked once when selected, not each frame; App clears the store and selection together. No physical identity is implied by IP. Projection row positions are ephemeral; selection survives sorting, filtering, insertion, enrichment, mode changes and group collapse without invalidation. Inspector resolves host directly, endpoint details/commands only from a valid endpoint. Keyboard navigation in Ports from a Host starts at the first/last visible row; existing collapsed endpoint fallback in Devices is preserved. Clear/rescan invalidate old IDs; failed spawn and stop retain selection. No new UI controls or scan actions. Visibility and navigation still use existing linear projection searches; measure in C4 before adding indices.


C4.1–C4.2 adds deterministic integration QA over the existing scanner event channel, App frame, store, projection and selection. Frame instrumentation and synthetic worker channel constructor are test-only. The export path split preserves existing native dialog and background writer behavior. No production cache or scanner algorithm changes before measurement.


## ENG-01.D — архитектурная приёмка (DEC-020)

Актуальная реализация C1–C4.2: ResultsStore владеет наблюдениями, ResultsProjection хранит индексы и управляет кэшем, SelectionState владеет выбором; UI читает хранилище через App, а не меняет Vec напрямую. Экспорт делает снимок один раз перед фоновым writer, поэтому стоимость снимка остаётся предметом измерения. App координирует очередь, метаданные и сессии. Подтверждение границ и ограничения аудита — [qa/ENG-01.D-AUDIT.md](qa/ENG-01.D-AUDIT.md). UDP: полученная датаграмма подтверждает ответ конечной точки, но не идентичность промышленного протокола; существующий service_verified выставляется по факту ответа, его семантика требует ручной проверки D-08. Не вводятся новые протокольные адаптеры или изменения сканирования в D1/D2.

## UI-05.2 — GUI Architecture & Design System (DEC-021)

Approved 2026-11-29. Rust/egui/eframe remains the GUI stack. The target architecture separates shell/layout, design tokens, reusable primitives and composites, engineering views, inspector, localization and GUI state. Existing ResultsStore, ResultsProjection, SelectionState, InputCache and Command Dispatcher remain authoritative. See [UI_ARCHITECTURE.md](UI_ARCHITECTURE.md) for the approved staged plan.

A introduces a pure width policy in `src/ui/layout.rs`: navigation width, bounded discovery sizing, and inspector placement based on actual remaining egui logical points. The right inspector is reserved only when a selected host and a results route exist and the preferred central width remains available. Narrow layouts retain a scrollable inline inspector and horizontal table scrolling. No new data ownership or persistent layout schema in A; B–G remain separate PRs. Windows visual/DPI acceptance is not inferred from headless tests.

## DISC-01 — independent host discovery (DEC-022)

[DISCOVERY_ARCHITECTURE.md](DISCOVERY_ARCHITECTURE.md) defines the approved host model, Windows/Npcap backend, scan modes, evidence fusion, scanner-only protocol identification, UI semantics and IEEE update policy. A adds a separately tested domain library in `src/hosts/` without changing the binary's scanner, projection, selection, profiles, exports or network behavior. The existing ResultsStore remains the sole owner of endpoint observations; integration is E. Current runtime behavior and limitations above remain true until B–E are implemented.

## DISC-01.B.1–B.2 — network context foundation (DEC-024)

See [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md). New library under src/discovery with owned adapter/route snapshots and session context IDs. Existing binary adapter selector and profile bind string are unchanged until integration. Windows IP Helper APIs are called outside GUI; route metadata does not constitute active network response. No new dependency, driver, capture or scan activation in B.1–B.2.

## DISC-01.B.3–B.4

[NETWORK_CONTEXT.md](NETWORK_CONTEXT.md): isolated optional Npcap dynamic runtime and read-only native cache, explicit capability check and scoped HostStore bridge. No scanner/GUI wiring or active network probes. Existing pipeline remains unchanged until C/E.

## DISC-01.B.5–B.6

Isolated active discovery request validation, Ethernet ARP/NDP codec and Npcap worker-only single-target probe, evidence bridge; no arbitrary frame API or GUI integration. Native driver-call deadlines and session supervision are unresolved; see [NETWORK_CONTEXT.md](NETWORK_CONTEXT.md).

## DISC-01.B.6.1 (DEC-027)

QA harness only: serial series over existing probe, typed samples and statistics, local text/JSON export on writer thread, cancel-to-worker-finish metric; system clipboard feature restored application-wide. Native neighbor omission diagnostics retain filters. Scanner, protocol codec, Npcap runtime and production coordinator unchanged. See [qa/acceptance/windows-backend-b6.md](qa/acceptance/windows-backend-b6.md).

## DEC-029 Stage 1 — planned scope and impact

The pure `ui::impact` classifier consumes cached `ScopePreview`, original IPv4 /16 metadata, sorted port membership and tuning parameters; it does not resolve DNS or expand targets independently. `InputCache` updates the CIDR metadata only when the original targets change. `ScanContext` captures the exact draft and planned estimate, used for one-shot high-impact confirmation and immutable active summary. The shared UI dispatcher gates start; cancellation does not touch results. The scanner's resolved-target exclusion, lifecycle, data store, profile/export format, UDP payloads and virtualized results remain unchanged. See [UI_WORKSPACE.md](UI_WORKSPACE.md).

## DEC-029 Stage 2 — scan telemetry presentation

The UI receives Started, Progress and terminal events using the existing bounded event drain. `ui::scan_progress` consumes monotonic completed-count deltas once per batch, expires samples after five seconds and computes rate and ETA independently of results storage, filtering or enrichment. Started replaces the provisional total; stopping and terminal events suppress ETA and terminal events discard rolling history while preserving authoritative counters. The same UI estimate is reused by the existing progress views. Scanner event schema, scheduling, UDP semantics, storage and exports are unchanged.


## DEC-029 Stage 5 — Host Inspector

`ResultsStore` remains the single owner of raw observations. An IP-keyed derived index stores row indices, retained Open/Open|Filtered counts and minimum measured Open RTT; accepted append and clear update it without cloning observations. Repeated endpoints stay distinct; overflow is excluded from summaries. Inspector uses O(1) host lookup and virtualized rows, independent of filtered projection; no per-frame full-store scan. `SelectionState` remains authoritative and resolves endpoint IDs. `ui::inspector` renders cached HostInfo, immutable ScanContext enrichment flags and per-host pending/overdue state; missing data remain unknown. No new network or file I/O, scanner changes, exports, dependencies or runtime HostStore integration.

## DEC-029 Stage 6 — Design tokens and density

`ui::tokens` defines typed Standard/Compact logical-point metrics. `Appearance` owns the density preference alongside theme/palette; `apply_appearance` mirrors it into the egui context, applies style and requests repaint. Shared UI components, navigation, Discovery, toolbar/status and virtualized result/inspector rows consume these metrics. Standard preserves prior values, including the egui default button font; adaptive layout width and semantic color behavior remain unchanged. The existing appearance JSON v1 has optional density (missing → Standard, Standard omitted). No unified settings migration until stage 7. No changes to scanner, authoritative stores, projections, selection, profile/export schemas or dependencies.


## DEC-029 Stage 7 — Unified settings

`App::settings` is the live typed UI preference owner. Theme and workspace routes consume its appearance and language fields; runtime scan and view state stay in their original owners. `ui::preferences` owns bounded versioned reads, legacy migration, atomic replacement and the serial save worker. Load before the window opens; settings edits apply immediately and enqueue snapshots without disk I/O in GUI frames. Coalesce pending edits, accept completion only for the newest revision, and drain on normal shutdown. Do not write a damaged/newer unified schema without explicit recovery and a preserved backup. Legacy files are immutable migration inputs; no scan data or credentials are persisted. Layout persistence remains independently tracked.


## DISC-01.C.1 — session and scope foundation (DEC-030)

The library owns canonical target resolution and exclusions, used by the existing port scanner through re-exports and by the new DiscoveryCoordinator. One session snapshot and monotonic lifecycle owns ContextRegistry/HostStore; admitted targets have opaque session-bound context tickets, and all evidence is accepted only while Running. Existing port scheduler/results/GUI remain unchanged apart from sharing the resolved-scope function. See [DISCOVERY_ARCHITECTURE.md](DISCOVERY_ARCHITECTURE.md). No new native calls, workers, probes, mode activation or endpoint association in C.1.
