# Аудит репозитория IP_PORT — 2026-11-21

**Область:** https://github.com/uzbatsu-beep/IP_PORT, стабильный релиз [v0.4.0](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/v0.4.0); baseline `main` до исправлений `b559181012592d60c94ff857a192ad5db23eb3a5`. Аудит охватывает доступное содержимое GitHub, историю PR/релизов, workflows, Markdown и выборочные участки Rust-кода. Полный независимый анализ безопасности зависимостей, fuzzing или ручные испытания OT-сети **не проводились**.

## Источники и подтверждённое состояние

- `Cargo.toml`: Rust 2024, версия **0.4.0**, MSRV **1.95**; зависимости Rust `eframe/egui`, Tokio, `dns-lookup`, `csv`, `windows-sys`.
- `main` перед началом PR #11: `b559181`; CI [#44751393904](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/44751393904) имеет статус `SUCCESS` (Windows/Linux/macOS).
- [Release v0.4.0](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/v0.4.0): 4 платформенных архива и `SHA256SUMS.txt`; release tag создан на `ed4f81b3`, release workflow [#44744056872](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/44744056872) завершился успешно.
- По состоянию на аудит все ранее открытые PR #1—#10 закрыты как merged. PR #10 перенёс в `main` вспомогательный release workflow, который не нужен для будущих выпусков.

## Найденные проблемы и действия в PR #11

| ID | Приоритет | Факт аудита | Действие |
|---|---|---|---|
| A-01 | P1 | README считал v0.4.0 `development branch`, CHANGELOG содержал уже выпущенные изменения под `Unreleased`; ROADMAP предлагал начинать PR #1 | Синхронизированы версия, история релиза и следующий этап |
| A-02 | P1 | SECURITY.md называл `0.3.x` текущей веткой, а отчётность обещала безусловное подтверждение за 48 ч | Исправлена таблица поддержки, отчётность без недостоверного SLA, OT-предостережения |
| A-03 | P1 | Одноразовый `.github/workflows/publish-v0.3.1.yml` оставлен в `main` после релиза | Удалён из ветки PR #11 |
| A-04 | P1 | `release.yml` предоставлял `contents: write` всем сборочным заданиям, не проверял точную версию тега и полный состав SHA-256 manifest | Сборочные задания read-only; write только publish; проверка тега и четырёх архивов с `sha256sum --check` |
| A-05 | P2 | Не проверялись относительные ссылки Markdown, а технические документы ссылались на устаревший текущий статус | Добавлен `scripts/check_docs.py` в CI; переработаны все существующие MD-файлы |
| A-06 | P2 | Не было единого чек-листа Windows-пилота, SHA-256, OUI-кэша, аварий Windows и безопасного OT-сканирования | Добавлены `TESTING.md`, `OPERATIONS.md`, `OUI_DATA.md`, `RELEASE_CHECKLIST.md` |
| A-07 | P2 | В GitHub Issue template для feature request `validations` содержал не объект полей, а скаляр | Исправляется форма запроса функции |
| A-08 | P2 | Заявление о WCAG AAA распространялось на весь интерфейс, хотя тест проверяет ограниченный набор цветовых пар | Уточнены фактически тестируемые пары и границы аудита доступности |

## Существующие технические риски — не выдавать за исправленные

| Приоритет | Ограничение | Предлагаемый отдельный этап |
|---|---|---|
| P1 | PTR использует блокирующий системный `lookup_addr`; мягкий порог измеряет превышение, но не прерывает вызов | Отдельный cancellable resolver, с контрольным тестом времени |
| P1 | Не проведены испытания на реальной OT-сети; active banner probes потенциально нежелательны для контроллеров | Отдельная лабораторная/производственная приёмка с разрешением владельца сети |
| P2 | IP link-local IPv6 ещё не может вводиться в scope с `%zone`; одинаковые IP по интерфейсам остаются неоднозначными | API таргетирования по interface ID и регрессионные тесты |
| P2 | Нет цифровой подписи Windows EXE, macOS notarization и provenance | Обсудить code signing и attestations |
| P2 | `src/app.rs` — крупный агрегатор UI состояния и фоновых задач | Поэтапная декомпозиция без изменения поведения, профильные тесты/benchmarks |
| P2 | Импортируемые IEEE CSV не проверяются криптографической подписью официального источника | Опциональная проверка подлинности/версии источника без автоматического онлайн-скачивания |

## Результат и последующая проверка

Изменения выполнены в изолированной ветке `chore/pr-11-audit-docs-ci-hygiene-v0.4.0`. Публикация `v0.4.0`, его SHA-256 и исходный релизный тег **не изменяются**. До слияния требуются успешные CI, отсутствие повреждённых Markdown-ссылок, проверка изменённых GitHub Actions и отдельное согласование сопровождающего.

Последующие приоритеты — [ROADMAP.md](ROADMAP.md), практическая проверка — [TESTING.md](TESTING.md), выпуск — [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md).

## Контрольный Git/CI аудит — 2026-12-08

Объект: `main` на `29e39a44d456e3daf95260628621dea5d77fe151` (PR #50 merged). GitHub API: 0 открытых PR, 0 открытых Issues, default main, автоудаление merged-веток включено. Две ветки до создания нового аудит-кандидата; `preflight/docs-audit-2026-12-05` (`663b88ce2782f3e08539c7b7f65d6afeb3c4a1a5`) diverged: +1/−35 commits, уникальный документационный коммит в 9 MD. Не удалён и не слит целиком; факты выборочно сверены и перенесены, включая ранее записанные QA результаты. Отсутствие Issues не означает отсутствие дефектов.

| Область | Фактическое состояние |
|---|---|
| DISC-01.B.6.1 / ENG-03 | #36/#38 merged; #37 closed without merge; QA partial, live Rustfmt repair example #220 |
| Dependencies | #39–41 merged, final [main #171](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/47373058465) PASS; #45 serde_json security fix, [main #197](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/47871527921) PASS |
| DEC-029 | #42–44/#46–49 merged; stage 5 7/7 maintainer PASS; native DEN-06 and SET-07 unconfirmed |
| DISC-01.C.1 | #50 merged; [candidate #227](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/48089016374), [PR #228](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/48090169097) 10/10 PASS; code review no findings on exact head; #225/#226 corrected before merge |
| Main CI | [CI #229](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/48094108751): merged SHA `29e39a44`; formatting, Windows test/clippy and MSRV PASS; Dependency Audit still running at the audit checkpoint. |
| Git protection | Rulesets API empty, main protected=false, protection endpoint 403; TD-08 remains open |
| Release | Stable v0.4.0; last public prerelease Preview 2, source d529161f, no stable v0.5.0. Four releases listed, binary hashes not rechecked; full tag listing unavailable via API |
| Toolchain / lock | Rust 1.100.0, MSRV 1.95; ipnet 2.12.3, pin-project-lite 0.2.19, serde_json 1.0.157 verified in lock; no code or dependency changes in audit |

Документация синхронизирована с фактами, исторические записи не переопределяют текущий статус. Приоритет — [B.6 QA](qa/acceptance/windows-backend-b6.md) и согласование C.2; не активировать новые методы main scanner до подтверждения native QA. D4, multi-NIC, series, DEN-06/SET-07 remain open. Аудит не является построчной ревизией Rust, стендовым испытанием или новым независимым security scan; существующие ветки, теги и настройки защиты не изменены; поправки оформляются в отдельной audit-ветке.
