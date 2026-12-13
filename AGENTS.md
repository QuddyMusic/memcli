# AGENTS.md — правила проекта AI-memory

Проект: слоистая система памяти агента (markdown — истина, SQLite — кэш).
Чек-лист задачи: `MEMORY_TASKS.md`. Протокол памяти: `memory/RULES.md`.
Состояние работы: `memory/active/CURRENT.md`.

## Работа с памятью (обязательно)

- Поиск по памяти — только через `mcli search` (кросс-vault: `mcli search --all`).
  Не grep-ить vault'ы вручную. Использованную заметку — `mcli touch <path>`.
- После любых изменений в `memory/` (правка, создание заметок, сон) — `mcli rebuild`.
- В начале сессии и ОБЯЗАТЕЛЬНО после compact: прочитать `memory/MEMORY.md`
  и `memory/active/CURRENT.md` (личный vault `~/ai-memory/` — если существует).
- В конце каждого этапа: перезаписать `memory/active/CURRENT.md` целиком.
- Консолидация daily-заметок — нативная slash-команда `/sleep` (skill
  `.agents/skills/sleep/SKILL.md`; в Zed вызывается через `/` в message editor).

## Сборка и тесты

- Workspace Rust в корне, бинарь `mcli` в `mcli/`. Только стабильный Rust
  (edition 2024). Зависимости: rusqlite (bundled) + clap — не добавлять другие.
- Перед коммитом: `cargo test` (все тесты должны проходить).
- `.memory/` и `/target/` — в .gitignore; индекс пересобирается `mcli rebuild`.
