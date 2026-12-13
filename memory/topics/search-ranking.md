---
tags: [поиск, rrf, bm25, логирование]
importance: 0.8
created: 2026-12-13
last_used: 2026-12-13
access_count: 0
confidence: high
---
# Ранжирование поиска

- Гибрид: BM25 (FTS5) + метаданные-скор, fusion через RRF, k=60.
- Веса захардкожены; обучение весов отложено до фазы 4 (датасет из search_log).
- Каждый `mcli search` дописывает `.memory/search_log.jsonl`:
  `{ts, query, results:[{path, score, rank_fts, rank_meta}]}`.

Источники: [[daily/2026-12-12]], [[daily/2026-12-13]].
