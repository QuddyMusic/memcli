# MEMORY.md — always-loaded индекс проекта AI-memory

> Читать в начале сессии и ОБЯЗАТЕЛЬНО после compact (вместе с active/CURRENT.md).
> Протокол: [[RULES]]. Рабочее состояние: [[active/CURRENT]]. Чек-лист задачи: MEMORY_TASKS.md (корень проекта).
> Держать 50–100 строк и актуальность: новые темы — сюда вики-ссылкой, устаревшие — в archive/.

## О проекте

Слоистая, переносимая система памяти агента для длинных проектов.

- **Markdown — источник истины**: читается, diff-ится, версионируется в git.
- **SQLite — производный индекс/кэш**: `.memory/index.db`, пересобирается из
  markdown командой `mcli rebuild`, удаление ничего не ломает, стоит в .gitignore.
- **«Сон»** — LLM-процесс консолидации daily-заметок в семантическую память
  (topics/procedures), отбраковка логируется в `archive/rejected.md`.
- **Поиск** — гибрид: BM25 (FTS5) + метаданные-скор, склейка через RRF (k=60).
  Веса захардкожены; запросы логируются в `.memory/search_log.jsonl` для будущего обучения.

Два vault'а одного формата:

- **Проектный** — `memory/` в корне проекта, едет в git.
- **Личный** — `~/ai-memory/`, глобальные вещи (предпочтения, паттерны, общие
  сущности). Создаётся при первом использовании; cross-vault wiki-links запрещены,
  ссылки между vault'ами — текстовые упоминания вида `~/ai-memory/topics/x.md`.

## Карта тем

### Протокол и состояние (существуют)

- [[RULES]] — протокол памяти агента: чтение после compact, запись, сон, поиск.
- [[active/CURRENT]] — рабочая память: текущее состояние, решения, след. шаги.

### Семантическая память (создано сном, фаза 2)

- [[topics/storage-principles]] — markdown — истина, индекс — кэш, ничего не удалять физически, rejected.md.
- [[topics/two-vaults]] — проектный и личный vault'ы, правила связей между ними.
- [[topics/rust-toolchain]] — только стабильный Rust, зависимости rusqlite + clap.
- [[topics/search-ranking]] — BM25 + метаданные-скор, RRF k=60, формат search_log.

### Планы (фаза 2–3, частично покрыто темами выше)

- vault-structure — два vault'а, каталоги active/daily/topics/procedures/archive,
  шаблоны `_TEMPLATE.md`, правила frontmatter (tags/importance/created/last_used/
  access_count/confidence).
- sleep — процесс консолидации: критерии отбраковки, archive/rejected.md,
  пометка sleep_processed, ротация daily старше 30 дней.

### Инструмент mcli (план фазы 3, Rust)

- mcli — CLI: rebuild / search / touch / stats; rusqlite (bundled, FTS5) + clap;
  `--vault <path>` по умолчанию `$AI_MEMORY_VAULT` или `./memory`.
- search-ranking — метаданные-скор `0.5*recency + 0.3*importance + 0.2*utility`,
  recency с exp-decay 30 дней; RRF-фьюжн наборов A (bm25) и B (метаданные).
- search-log — формат `.memory/search_log.jsonl`; обучение весов — фаза 4.

## Состояние проекта

- 2026-12-13 — фаза 1 (структура и файлы) завершена.
- 2026-12-13 — фаза 2 (сон) завершена: команда .zed/commands/sleep.md, тестовая
  консолидация daily 2026-12-12/2026-12-13, созданы topics/, заполнен archive/rejected.md.
- Фаза 3 (mcli) — следующая; чек-лист в MEMORY_TASKS.md.
- Фаза 4 (эмбеддинги, context-conditioning, обучение весов) — не делать.

## Сущности

- **mcli** — бинарь индекса и поиска (стабильный Rust через rustup; nightly-фичи запрещены).
- **vault project** — `./memory` (git); **vault personal** — `~/ai-memory` (кэш-индекс не переносится,
  на новой машине `mcli rebuild --vault ~/ai-memory`).
- **сон** — процедура консолидации daily в topics/procedures (см. sleep, тема выше).

## Соглашения

- Файлы заметок — lowercase с дефисами: `topics/search-ranking.md`.
- Daily — `daily/YYYY-MM-DD.md`, создаётся из `_TEMPLATE.md`.
- Frontmatter — простой YAML: `ключ: значение`, списки `[a, b]`; тяжёлые крейты не тянуть.
- Ничего не удалять физически: мёртвое → `archive/` с пометкой причины.
