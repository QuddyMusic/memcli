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
- 2026-12-13 — /sleep переведён в нативную slash-команду Zed: skill
  `.agents/skills/sleep/SKILL.md` (skills в Zed — единственный нативный механизм
  слэш-команд, docs/ai/skills.md); старый `.zed/commands/sleep.md` удалён;
  исправлен битый YAML-frontmatter (закрывающая » была ASCII ").
- 2026-12-13 — фаза 3 завершена: бинарь `mcli` (workspace в корне, member mcli/;
  stable rustc 1.100.1, edition 2024; rusqlite bundled + clap): rebuild (notes+FTS5,
  7 заметок проиндексировано), search (BM25 + метаданные-скор, RRF k=60,
  --limit/--topic/--all, контекст 2 строки), touch (frontmatter → БД), stats;
  лог запросов в `.memory/search_log.jsonl`; 27/27 cargo test; AGENTS.md в корне.

## Ключевые решения

- Markdown — истина; `.memory/index.db` — кэш (подробнее: topics/storage-principles.md).
- Два vault'а: проектный в git, личный `~/ai-memory/` локально (topics/two-vaults.md).
- Сон: консолидация daily в topics/procedures, отбраковка в rejected.md, физически ничего не удаляем.
- Поиск: RRF k=60, веса захардкожены, лог запросов для фазы 4 (topics/search-ranking.md).
- mcli: только стабильный Rust, rusqlite (bundled) + clap (topics/rust-toolchain.md).
- Workspace Cargo в корне проекта, member `mcli/` (решение 2026-12-13).
- `.memory/` лежит внутри vault'а (memory/.memory/), покрыт .gitignore.
- topics/ и procedures/ плоские, без поддиректорий на темы; заметка >~150 строк — сплит (делает сон).

## Открытые вопросы

(нет)

## След. шаги

1. Фаза 3 сдана; ждём подтверждения пользователя.
2. Проверить в Zed: `/sleep` виден в message editor и запускается (skills
   подхватываются из .agents/skills/ доверенного worktree).
3. Фаза 4 — только бэклог (эмбеддинги sqlite-vec, context-conditioning,
   обучение весов по search_log.jsonl, дедупликация результатов) — НЕ реализовывать.
