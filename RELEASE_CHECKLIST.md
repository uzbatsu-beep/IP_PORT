# Чек-лист выпуска IP / PORT Scanner

Используется **перед публикацией следующего тега**. Текущий официальный релиз — [v0.4.0](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/v0.4.0), исходный релизный коммит `ed4f81b3ad938fe9d10e07d3165c91cb2be6e6e1`. Версия разработки 0.5.0 согласована; публикация тега требует отдельного согласования.

## 1. Готовность к выпуску

- [ ] В `main` находятся только прошедшие ревью PR; нет разовых workflow или тестовых файлов выпуска
- [ ] `Cargo.toml` содержит версию `X.Y.Z`; `Cargo.lock` синхронизирован
- [ ] `README.md`, `ROADMAP.md`, `ARCHITECTURE.md`, `SECURITY.md`, `PACKAGING.md` и `CHANGELOG.md` актуальны
- [ ] `rust-toolchain.toml` фиксирует Rust 1.100.0; полный preflight успешно пройден (format/docs, locked check/clippy/test/build); CI для точного SHA успешен
- [ ] `python3 scripts/check_docs.py` не находит несуществующих локальных ссылок
- [ ] Windows-first CI и MSRV 1.95 на точном SHA завершились `SUCCESS`; для стабильного тега также успешен отдельный Cross-platform Acceptance на этом SHA
- [ ] Выполнен Windows smoke-test по [TESTING.md](TESTING.md), критичные сетевые/OT-дефекты исключены
- [ ] Версия/тег ещё не существуют или принято отдельное решение о корректирующем выпуске; опубликованные теги не переписываются

## 2. Тег и build

- [ ] Создан аннотированный тег `vX.Y.Z` **на проверенном commit SHA**, а не на произвольной release-ветке
- [ ] Тег соответствует `Cargo.toml`; `release.yml` запускается по тегу, не по обычной ветке
- [ ] Сборки прошли на Windows x64, Linux x64, macOS ARM64 и macOS Intel
- [ ] Все четыре архива присутствуют в GitHub Release:
  - `ip_port_scanner-vX.Y.Z-x86_64-pc-windows-msvc.zip`
  - `ip_port_scanner-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz`
  - `ip_port_scanner-vX.Y.Z-aarch64-apple-darwin.tar.gz`
  - `ip_port_scanner-vX.Y.Z-x86_64-apple-darwin.tar.gz`
- [ ] `SHA256SUMS.txt` содержит строку **каждого** опубликованного архива (а не только Windows ZIP)
- [ ] Контрольные суммы из manifest перепроверены по скачанным архивам
- [ ] Известные ограничения и улучшения документированы в release notes

## 3. После выпуска

- [ ] Проверена страница [Releases](https://github.com/uzbatsu-beep/IP_PORT/releases), ссылки и даты публикации
- [ ] Windows EXE стартует из скачанного ZIP; тест открытия Services database успешен
- [ ] Открыт отдельный Issue при выявлении дефекта (без секретов и конфиденциального адресного плана)
- [ ] Раздел `[Unreleased]` CHANGELOG содержит **только будущие**, ещё не выпущенные изменения
- [ ] Создан план для следующего исправления с приоритетами и критериями готовности

**Ограничения цепочки поставки:** SHA-256 проверяет целостность относительно опубликованного манифеста, но не подлинность издателя. Текущий процесс не включает кодовую подпись Windows, нотариальное заверение macOS или attestations; при необходимости они должны быть добавлены отдельным проектным этапом.

ENG-01.B: the release workflow requires the exact checked-out tag commit to have a successful latest CI push run on main and successful Quality Gate before any release build. Do not bypass the gate; wait for actual main CI success before creating an approved tag. Dependency audit and performance reports must be available.

- [ ] All four packages contain THIRD_PARTY_NOTICES.md and the original font notices under third-party/epaint_default_fonts; verify the bundled dependency version and remaining third-party license obligations before release.

## Windows Preview (separate prerelease channel)

- [x] Windows Preview workflow merged (PR #27) and executed successfully for Preview 1. On Actions → Windows Preview Release, select `main` and a new preview number.
- [ ] Latest exact-SHA main CI, Windows QA and Quality Gate must pass both before build and before publication.
- [ ] Check the locked Windows x64 ZIP, license notices and SHA256SUMS.txt. A new `preview-windows-vX.Y.Z-N` tag is created only on the tested SHA; no existing tags may be reused.
- [ ] Mark as prerelease, not Latest. Manual Windows/equipment QA and Linux/macOS remain pending; disclose in notes. Stable `vX.Y.Z` policy is unchanged.

Preview 1: [release](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/preview-windows-v0.5.0-1), [workflow](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/45889664961), [exact main CI](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/45887472316). These are historical publication facts, not a completed manual acceptance. Stable multi-platform checklist remains open. D-01 verifies downloaded bytes against the manifest, not just asset metadata.

Preview 2: [release](https://github.com/uzbatsu-beep/IP_PORT/releases/tag/preview-windows-v0.5.0-2), [workflow](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/46246611517), [exact main CI](https://github.com/uzbatsu-beep/IP_PORT/actions/runs/46245976511), source `d529161f5cdcc2d1a10bbfd3a35e78c20c4e4051`. This published prerelease differs from the B.6.1 candidate QA artifact and later DEC-029/C.1 builds. No new release or tag authorized by the audit.
