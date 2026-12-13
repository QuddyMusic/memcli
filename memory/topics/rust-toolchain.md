---
tags: [rust, mcli, тулчейн]
importance: 0.7
created: 2026-12-13
last_used: 2026-12-13
access_count: 1
confidence: high
---
# Тулчейн и зависимости mcli

- Только стабильный Rust через rustup; nightly-фичи и `-Z` флаги запрещены
  (ранее планировался nightly — план отменён, см. archive/rejected.md от 2026-12-13).
- Edition 2024 (не ниже 2021, если тулчейн старее).
- Зависимости: rusqlite (bundled, FTS5) и clap; больше ничего не тянуть.
- Эмбеддинги не делать до фазы 4.
- Workspace Cargo — в корне проекта, member `mcli/` (решение 2026-12-13,
  закрыло открытый вопрос о размещении workspace).

Источники: [[daily/2026-12-13]].
