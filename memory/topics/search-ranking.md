---
tags: [поиск, rrf, bm25, логирование]
importance: 0.85
created: 2026-12-13
last_used: 2026-12-14
access_count: 3
confidence: high
---
# Ранжирование поиска

- Гибрид: BM25 (FTS5) + метаданные-скор, fusion через RRF, k=60.
- Веса захардкожены (с микрошага 4.1 — подстраиваются под тип запроса:
  decision/procedure/neutral); обучение весов отложено до фазы 4 (датасет из search_log).
- Каждый `mcli search` дописывает `.memory/search_log.jsonl`:
  `{ts, query, kind, weights:{meta:{recency,importance,utility},set:{fts,meta}},
  results:[{path, score, fts, meta, rank_fts, rank_meta}]}` — полный ранжированный
  список, не обрезанный --limit.
- `mcli touch` дописывает в тот же лог `{ts, event:"touch", path}`; склейка search
  и touch по path — датасет обучения весов (4.5).
- Дедупликация (4.2): дубль = одинаковый относительный путь + одинаковое тело
  (один документ в двух vault'ах при --all); остаётся хит с наибольшим скором.
- Даты mcli (today_days → recency/last_used/built_at) — локальные: системная
  `date +%Y-%m-%d` с UTC-фолбэком (фикс 4.6); вровень с датами frontmatter.
- Эмбеддинги (4.4) и обучение весов (4.5) — бэклог, отложены; embedding/HTTP
  сервер не поднимаем (локальный llama.cpp — через Zed API, если понадобится).

Источники: [[daily/2026-12-12]], [[daily/2026-12-13]], [[daily/2026-12-14]].
