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

### Семантическая память (создано сном)

- [[topics/storage-principles]] — markdown — истина, индекс — кэш, ничего не удалять физически, rejected.md.
- [[topics/two-vaults]] — проектный и личный vault'ы, правила связей между ними.
- [[topics/rust-toolchain]] — только стабильный Rust, зависимости rusqlite + clap, workspace в корне (member mcli/).
- [[topics/search-ranking]] — BM25 + метаданные-скор, RRF k=60, формат search_log.
- [[topics/zed-skills]] — skills = нативные слэш-команды Zed; формат, вызов через `/`, trusted worktree.

### Процедуры

- [[procedures/yaml-frontmatter]] — грабли кавычек в frontmatter: строки со спецсимволами в двойных кавычках, проверка парсером до коммита.

### Инструмент mcli (фазы 3–5 — реализовано)

- mcli — CLI: rebuild / search / touch / stats; rusqlite (bundled, FTS5) + clap
  (+ serde/serde_json с фазы 5); `--vault <path>` по умолчанию `$AI_MEMORY_VAULT` или `./memory`.
- search-ranking — метаданные-скор `0.5*recency + 0.3*importance + 0.2*utility`,
  recency с exp-decay 30 дней; RRF-фьюжн наборов A (bm25) и B (метаданные).
- search-log — формат `.memory/search_log.jsonl`; обучение весов — фаза 4.
- [[topics/mcp-server]] — `mcli mcp`: MCP-сервер (JSON-RPC 2.0, stdio): тулзы
  memory_search/rebuild/stats/touch, vault_init, хелперы сна + prompt «sleep».
  Память per-device; клиент-независим (Zed/opencode/Claude Code).
  С микрошага 4.1 веса подстраиваются под тип запроса (mcli/src/context.rs).
- search-log — формат `.memory/search_log.jsonl`: search-события (kind,
  effective-веса, полный ранжированный список) + touch-события «использовано»;
  датасет для обучения весов (фаза 4).

## Состояние проекта

- 2026-12-13 — фаза 1 (структура и файлы) завершена.
- 2026-12-13 — фаза 2 (сон) завершена; тестовая консолидация daily 2026-12-12/2026-12-13,
  созданы topics/, заполнен archive/rejected.md.
- 2026-12-13 — фаза 3 (mcli) завершена: rebuild/search/touch/stats, BM25+метаданные
  через RRF, search_log.jsonl; коммиты 24d96ee, bcb4633.
- 2026-12-13 — /sleep переведён в нативную slash-команду Zed (skill
  .agents/skills/sleep/SKILL.md); проверен живым запуском.
- 2026-12-21 — фаза 5 (MCP-сервер `mcli mcp`) реализована: тулзы, sleep-prompt,
  vault_init; 77/77 cargo test; зарегистрирован в Zed (нужен перезапуск).
  Фаза 5.1 (Streamable HTTP) — бэклог.
- 2026-12-14 — фаза 4, активный объём (4.1 context-conditioning, 4.2 дедуп,
  4.3 датасет search+touch) сдан и закоммичен (72084c4, b6888c4); имя проекта —
  **memcli** (804d009), бинарь mcli финально; 4.6 UTC-фикс: локальные даты в mcli.
- 4.4/4.5 (эмбеддинги, обучение весов) — бэклог, отложены (см. [[topics/search-ranking]]).
- 2026-12-14 — сон daily/2026-12-14 выполнен: обновлён topics/search-ranking
  (локальные даты, бэклог-статус 4.4/4.5), отбраковка в archive/rejected.md.
- 2026-12-14 — фаза 4 открыта: активны 4.1 (context-conditioning), 4.2 (дедупликация
  search), 4.3 (датасет: search_log + touch); эмбеддинги (4.4/4.5) и обучение весов
  отложены; ноль новых зависимостей (только rusqlite bundled + clap).
- 2026-12-14 — имя проекта — **memcli** (решение пользователя, чек-лист 0.6);
  создан README.md; бинарь — mcli (финально, не переименовывать); коммит 804d009.
- 2026-12-14 — 4.1 (context-conditioning) сдан: QueryKind + веса по типу запроса
  (meta_score/rrf_score параметризованы, тип — в stderr); 35/35 cargo test;
  изменения 4.1 не закоммичены.
- 2026-12-14 — 4.2 (дедупликация search) сдан: дубль = (относительный путь + хэш
  тела), один документ в двух vault'ах при --all → один хит; 39/39 cargo test.
- 2026-12-14 — 4.1–4.3 закоммичены (72084c4, b6888c4): context-conditioning,
  дедупликация search, датасет (search_log с kind/effective-веса/полными рангами
  + touch-события); 41/41 cargo test. Активный объём фазы 4 завершён.

## Сущности

- **mcli** — бинарь индекса и поиска (стабильный Rust через rustup; nightly-фичи запрещены).
- **vault project** — `./memory` (git); **vault personal** — `~/ai-memory` (кэш-индекс не переносится,
  на новой машине `mcli rebuild --vault ~/ai-memory`).
- **сон** — процедура консолидации daily в topics/procedures; нативная slash-команда
  `/sleep` (skill, см. [[topics/zed-skills]]).

## Соглашения

- Файлы заметок — lowercase с дефисами: `topics/search-ranking.md`.
- Daily — `daily/YYYY-MM-DD.md`, создаётся из `_TEMPLATE.md`.
- Frontmatter — простой YAML: `ключ: значение`, списки `[a, b]`; тяжёлые крейты не тянуть.
- Ничего не удалять физически: мёртвое → `archive/` с пометкой причины.
