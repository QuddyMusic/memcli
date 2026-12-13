# CURRENT.md — рабочая память

> Перезаписывается ЦЕЛИКОМ в конце каждого этапа. Актуальное состояние, не патчи.

## Текущая задача

Строится система памяти агента для длинных проектов (чек-лист: MEMORY_TASKS.md в корне проекта).

## Состояние

- 2026-12-13 — фаза 1 завершена: структура vault'а, шаблоны, MEMORY/RULES/CURRENT;
  инициализирован git-репозиторий (main, .gitignore с `.memory/`), коммит 95bfb2e.
- 2026-12-13 — фаза 2 завершена: команда /sleep (.zed/commands/sleep.md); тестовая
  консолидация daily 2026-12-12/2026-12-13; созданы topics/{storage-principles,
  two-vaults,rust-toolchain,search-ranking}.md; archive/rejected.md — 7 пунктов отбраковки.
- Фаза 3 (mcli, Rust) — следующая. Фаза 4 — не делать.

## Ключевые решения

- Markdown — истина; `.memory/index.db` — кэш (подробнее: topics/storage-principles.md).
- Два vault'а: проектный в git, личный `~/ai-memory/` локально (topics/two-vaults.md).
- Сон: консолидация daily в topics/procedures, отбраковка в rejected.md, физически ничего не удаляем.
- Поиск: RRF k=60, веса захардкожены, лог запросов для фазы 4 (topics/search-ranking.md).
- mcli: только стабильный Rust, rusqlite (bundled) + clap (topics/rust-toolchain.md).

## Открытые вопросы

- [ ] Где размещать Cargo workspace для mcli (корень проекта или подкаталог) — решить в начале фазы 3.
- [ ] Нативная ли поддержка `.zed/commands` слэш-команд в текущей версии Zed — проверить при первом запуске /sleep; если нет, выполнять по файлу-инструкции вручную.

## След. шаги

1. Фаза 3, микрошаг 3.1: rustup stable → cargo workspace + скелет `mcli` (clap: rebuild/search/touch/stats, --vault/$AI_MEMORY_VAULT) → cargo check.
