# IP_PORT — технический долг и открытые вопросы

DEC-020, состояние на 2026-11-27; исходный commit `0c9108b5bc9e176963404e98ef2b00320adaefa4`. Реестр не является списком подтверждённых дефектов. P0/P1 требуют устранения до D4; остальные приоритеты уточняются по фактической приёмке. P0: падение, потеря данных, неконтролируемые сетевые операции; P1: основная функция неработоспособна или существенно зависает; P2: некритичная функциональность; P3: UX; P4: измеряемая оптимизация.

| ID | Область | Статус/риск | Следующее действие |
|---|---|---|---|
| TD-01 | get_if_addrs → get_if_addrs-sys → gcc 0.3.55 | Известное информационное RUSTSEC-2025-0121; не новый security exception | Отдельный PR, проверить IPv4/IPv6, интерфейсы, MSRV и платформы |
| TD-02 | Проекции: инкрементальная сортировка и группировка | P4, LIVE-04 P95 26.3363 ms на exact-SHA CI | C4.3 после D; повторные измерения на одном стенде |
| TD-03 | HostInfo invalidation | P4, полное перестроение при изменении метаданных | C4.3, измерить реальный вклад |
| TD-04 | Линейный поиск позиции и видимости выбора | P4, без доказанного узкого места | C4.3, профиль при 100k |
| TD-05 | Копирование snapshot перед фоновым export | P4, стоимость снимка на UI-потоке | C4.3, отделить snapshot от I/O и измерить |
| TD-06 | ASCII-only поиск | P2/P3 по UX, не дефект текущего контракта | Unicode отдельное согласование |
| TD-07 | Предварительное форматирование | Процесс: CI ловит rustfmt, локальный toolchain интеграции не подтверждён | Локальный pinned cargo fmt/preflight до коммита; не ослаблять CI |
| TD-08 | Защита main | Контроль приёмки: Rulesets API пуст; branch protection 403 | Владелец импортирует активный Ruleset, подтвердить Quality Gate |
| TD-09 | UDP evidence | Кандидат на дефект: любая полученная датаграмма даёт Open и service_verified=true, имя по порту не означает валидацию протокола | D-08; разделить reachability и protocol evidence, определить серьёзность после воспроизведения; не менять код в документационном PR |
| TD-10 | Покрытие промышленных протоколов | План FUNC-01, не реализованные адаптеры | Проверенные первоисточники; не идентифицировать по номеру порта |
| TD-11 | Подпись Windows / attestation | Отдельная задача до стабильной поставки, SHA-256 не аутентификация | Согласовать signing, инфраструктуру и политику; не считать блокирующим без решения |
| TD-12 | Linux/macOS | Отложенная проверка DEC-020 | Exact-SHA Cross-platform Acceptance до стабильного тега |
| TD-13 | LIVE-11 | P4, mean 16.533892 ms, диагностический target 16 ms | Повторить на фиксированном стенде; C4.3 после D |
| TD-14 | Ручная приёмка | NOT RUN, статус P0/P1 неизвестен до испытаний | D-01–D-20; подтверждённые дефекты в Issues и D4 |

Источники: [audit](qa/ENG-01.D-AUDIT.md), [baseline](qa/baselines/v0.5.0-eng-01/README.md), [Windows acceptance](qa/acceptance/windows-v0.5.0-preview-1.md), [DEPENDENCIES](DEPENDENCIES.md). Не закрывать долг по одному зелёному CI.

## Контроль 2026-12-08

- TD-07: ENG-03 #38 merged; live Rustfmt repair artifact observed at CI #220, later #221/#222 passed. Local pinned toolchain remains unavailable in authoring environment.
- TD-08: Rulesets API returned an empty list; `main.protected=false`; branch-protection endpoint returned 403 for integration. Enforcement remains unconfirmed; owner action, no automatic settings change.
- TD-14: Native B.6 and B.6.1 partial; recovered earlier evidence in [backend acceptance](qa/acceptance/windows-backend-b6.md). D-01–D-20, DEN-06 and SET-07 acceptance remain separate. INS-05 7/7 maintainer PASS recorded. C.1 automated checks do not close native QA.
- Yanked pin-project-lite (#41), IPNet (#40), release action (#39), serde_json security remediation (#45) merged with green exact-head CI; no policy exception. Other TD items remain open absent evidence.
