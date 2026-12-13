---
tags: [память, хранилище, markdown, sqlite]
importance: 0.9
created: 2026-12-13
last_used: 2026-12-13
access_count: 0
confidence: high
---
# Принципы хранилища

- Markdown — источник истины: читается, diff-ится, версионируется в git.
- SQLite `.memory/index.db` — производный кэш: его удаление ничего не ломает,
  `mcli rebuild` восстанавливает из markdown; `.memory/` — в .gitignore.
- Ничего не удалять физически: мёртвое → `archive/` с пометкой причины.
- Отбраковка сна логируется в `archive/rejected.md` (пункт + причина + дата).

Источники: [[daily/2026-12-12]].
