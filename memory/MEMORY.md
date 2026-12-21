# MEMORY.md — always-loaded индекс проекта memcli

> Читать в начале сессии и ОБЯЗАТЕЛЬНО после compact (вместе с active/CURRENT.md).
> Протокол: [[RULES]]. Рабочее состояние: [[active/CURRENT]]. Чек-лист задачи: MEMORY_TASKS.md (корень проекта).
> Держать 50–100 строк и актуальность: новые темы — сюда вики-ссылкой, устаревшие — в archive/.

## О проекте

**memcli** (бинарь **mcli**) — слоистая, переносимая система памяти агента для
длинных проектов, доступная моделям через MCP.

- **Markdown — источник истины**: читается, diff-ится, версионируется в git.
- **SQLite — производный индекс/кэш**: `.memory/index.db`, пересобирается из
  markdown командой `mcli rebuild`, удаление ничего не ломает, стоит в .gitignore.
- **«Сон»** — LLM-процесс консолидации daily-заметок в семантическую память
  (topics/procedures), отбраковка логируется в `archive/rejected.md`.
- **Поиск** — гибрид: BM25 (FTS5) + метаданные-скор, склейка через RRF (k=60);
  веса подстраиваются под тип запроса; запросы логируются в `.memory/search_log.jsonl`.
- **MCP** — тулзы памяти постоянно в контексте модели (`mcli mcp` stdio; `mcli serve`
  — Streamable HTTP на loopback).

Два vault'а одного формата:

- **Проектный** — `memory/` в корне проекта, едет в git.
- **Личный** — `~/ai-memory/`, глобальные вещи (предпочтения, паттерны, общие
  сущности). Память per-device; cross-vault wiki-links запрещены, ссылки между
  vault'ами — текстовые упоминания вида `~/ai-memory/topics/x.md`.

## Карта тем

### Протокол и состояние

- [[RULES]] — протокол памяти агента: чтение после compact, запись, сон, поиск.
- [[active/CURRENT]] — рабочая память: текущее состояние, решения, след. шаги.

### Семантическая память (создано сном)

- [[topics/storage-principles]] — markdown — истина, индекс — кэш, ничего не удалять физически, rejected.md.
- [[topics/two-vaults]] — проектный и личный vault'ы, правила связей между ними.
- [[topics/rust-toolchain]] — стабильный Rust, edition 2024; rusqlite (bundled) + clap (+ serde/serde_json — только MCP); workspace в корне (member mcli/).
- [[topics/search-ranking]] — BM25 + метаданные-скор, RRF k=60, context-conditioning, датасет обучения.
- [[topics/zed-skills]] — skills = нативные слэш-команды Zed; формат, вызов через `/`, trusted worktree.
- [[topics/mcp-server]] — `mcli mcp` / `mcli serve`: JSON-RPC 2.0, тулзы, sleep-prompt; два транспорта, одно ядро handle_line.

### Процедуры

- [[procedures/yaml-frontmatter]] — frontmatter со спецсимволами — в двойных кавычках, проверка парсером до коммита.
- [[procedures/json-config-edits]] — sed-правки JSON: якорить паттерны по началу строки, бэкап + diff-проверка.

## Инструмент mcli

- CLI: rebuild / search / touch / stats; `--vault <path>` по умолчанию
  `$AI_MEMORY_VAULT` или `./memory`.
- rebuild индексирует только active/daily/topics/procedures (MEMORY/RULES/archive — нет).
- search: RRF k=60; метаданные-скор `0.5*recency + 0.3*importance + 0.2*utility`
  (exp-decay 30 дней); веса по типу запроса (mcli/src/context.rs); дедуп по
  путь+хэш тела при `--all`.
- search_log.jsonl: kind, effective-веса, полные ранги + touch-события — датасет
  для обучения весов (фаза 4.5, бэклог).
- MCP-тулзы: memory_search/rebuild/stats/touch, vault_init, хелперы сна
  (daily_list_unprocessed, daily_mark_processed, rejected_append, daily_rotate) + prompt «sleep».

## Состояние проекта

- 2026-12-13/14 — фазы 1–4 (активный объём): vault, сон (/sleep — skill Zed),
  mcli CLI (RRF, search_log); 4.1–4.3 (context-conditioning, дедуп, датасет);
  имя проекта — memcli, README; пуш на GitHub (вариант B, sha256).
- 2026-12-21 — фаза 5: MCP-сервер `mcli mcp` (stdio): 9 тулз + prompt «sleep»;
  зарегистрирован в Zed (target/release-путь), тулзы проверены живьём с моделью.
- 2026-12-21 — фаза 5.1: `mcli serve` — Streamable HTTP MCP на loopback
  (свой HTTP/1.1, сессии, CORS `*` — компромисс браузерного доступа); 85/85 тестов.
- 2026-12-21 — push на GitHub (HEAD 58a37d1); /sleep переведён на MCP-тулзы (829dda1).
- 4.4/4.5 (эмбеддинги sqlite-vec, обучение весов) — бэклог, не трогать без добро.

## Сущности

- **mcli** — бинарь индекса, поиска и MCP-сервера (стабильный Rust; nightly-фичи запрещены).
- **vault project** — `./memory` (git); **vault personal** — `~/ai-memory`
  (кэш-индекс не переносится; на новой машине `mcli rebuild --vault ~/ai-memory`).
- **сон** — консолидация daily в topics/procedures; `/sleep` (skill + MCP prompt).

## Соглашения

- Файлы заметок — lowercase с дефисами: `topics/search-ranking.md`.
- Daily — `daily/YYYY-MM-DD.md`, создаётся из `_TEMPLATE.md`.
- Frontmatter — простой YAML: `ключ: значение`, списки `[a, b]`; тяжёлые крейты не тянуть.
- Ничего не удалять физически: мёртвое → `archive/` с пометкой причины.