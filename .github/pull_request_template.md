## Описание изменений

Кратко опишите суть предложенных изменений, решаемую проблему или добавляемую функциональность.

Связанные Issue (если есть):
Fixes #

---

## Тип изменений

- [ ] Исправление ошибки (Bug fix)
- [ ] Новая функциональность (New feature)
- [ ] Оптимизация производительности / рефакторинг (Performance / Refactoring)
- [ ] Обновление документации (Documentation update)
- [ ] Инфраструктура / CI / тесты (CI / Tests)

---

## Чек-лист проверки качества

Пожалуйста, подтвердите выполнение обязательных проверок перед отправкой:

- [ ] Мой код отформатирован с помощью `cargo fmt --check`
- [ ] Статический анализатор `cargo clippy --all-targets -- -D warnings` не выдает предупреждений
- [ ] Все модульные и интеграционные тесты `cargo test --all-targets` успешно проходят
- [ ] Добавлены новые тесты для покрываемой функциональности (если применимо)
- [ ] Обновлена документация (`CHANGELOG.md`, `README.md`, `ROADMAP.md` или `ARCHITECTURE.md`)
- [ ] Изменения не нарушают кроссплатформенную совместимость (Windows, Linux, macOS)

---

## Безопасность, совместимость и контроль изменений

- [ ] Область сканирования и исключения проверяются до активных проб (при изменении targets/DNS)
- [ ] UDP `Open|Filtered` не становится `Open`, а неподтверждённое RTT не отображается как число
- [ ] PTR/ARP/NDP и большие импорты не блокируют UI; мягкие предупреждения не заявлены как hard timeout
- [ ] Профили JSON v1 и экспорты CSV/JSON/HTML сохраняют обратную совместимость или изменение описано отдельно
- [ ] Я выполнил `python3 scripts/check_docs.py` и обновил относящиеся к изменению Markdown-файлы
- [ ] Нет секретов, чувствительных адресов OT-сетей, тестовых персональных данных или устаревших временных workflow
- [ ] Есть доказательства Windows-first CI; для стабильного релиза — отдельная exact-SHA Linux/macOS приёмка. Отложенные платформы отмечены явно.
- [ ] PR не будет автоматически слит, пока не проведено ревью и не получено согласование

**Для релиза:** приложите ссылку на тег, GitHub Release, полную матрицу сборок и `SHA256SUMS.txt`; используйте [RELEASE_CHECKLIST.md](../RELEASE_CHECKLIST.md).

## ENG-02 — Pre-PR evidence

- Candidate branch / exact SHA:
- Candidate push CI run URL / attempt:
- Formatting, Windows Test & Clippy, MSRV, Dependency Audit, Quality Gate: PASS / FAIL / NOT RUN (each separately)
- Local full preflight: PASS / FAIL / NOT RUN; environment and blocker if unavailable:
- Independent PR CI: pending until executed. Candidate evidence does not replace it.
- Manual Windows / equipment QA (if applicable):
