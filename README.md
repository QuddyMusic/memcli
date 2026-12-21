# memcli

Слоистая, переносимая система памяти агента для длинных проектов.

**Markdown — источник истины. SQLite — производный кэш. «Сон» — LLM-консолидация
заметок. Поиск — гибридный: BM25 (FTS5) + метаданные-скор, fusion через RRF (k=60).**

## Зачем

После сжатия контекста (`/compact`) агент теряет состояние работы и начинает
заново. memcli хранит состояние в файлах, которые едут вместе с проектом: агент
читает always-loaded `MEMORY.md` и `active/CURRENT.md`, а темы подтягивает лениво
через поиск.

## Принципы

- **Markdown — правда.** `.memory/index.db` — кэш: его удаление ничего не ломает,
  `mcli rebuild` восстанавливает его из markdown. Кэш — в `.gitignore`.
- **Ничего не удаляется физически.** Мёртвое → `archive/` с пометкой причины.
  Сон логирует отбраковку в `archive/rejected.md`.
- **Стандартные эвристики.** RRF (k=60) для fusion, exp decay (30 дней) для
  recency. Веса захардкожены; запросы логируются в `search_log.jsonl` — материал
  для будущего обучения весов.
- **Контекст ограничен слоями.** Always-loaded — только `MEMORY.md` + `CURRENT.md`
  (50–100 строк). Темы — лениво через `mcli search` (путь | score | title |
  2 строки контекста).

## Структура

Два vault'а одного формата:

- **Проектный** — `memory/` в корне репозитория, едет в git.
- **Личный** — `~/ai-memory/`: глобальные вещи (предпочтения, паттерны, общие
  сущности). Создаётся при первом использовании. Cross-vault wiki-links
  запрещены; ссылки между vault'ами — текстовые упоминания
  вида `~/ai-memory/topics/x.md`.

```
memory/
  MEMORY.md            # always-loaded индекс: карта тем и wiki-links
  RULES.md             # протокол памяти агента
  active/CURRENT.md    # рабочая память: состояние, решения, след. шаги
  daily/               # YYYY-MM-DD.md — кратковременная память (_TEMPLATE.md)
  topics/              # семантическая память: 1 заметка = 1 тема/сущность
  procedures/          # как делать: команды, паттерны, грабли
  archive/             # затухшее и отбраковка сна; не чистить руками
```

## Сон

`/sleep` — нативная слэш-команда (агентский skill, `.agents/skills/sleep/SKILL.md`):
консолидирует необработанные daily-заметки (`sleep_processed: false`) в `topics/`
и `procedures/`, отбраковку логирует в `archive/rejected.md`, ротирует daily
старше 30 дней в `archive/`, обновляет `MEMORY.md` и запускает `mcli rebuild`.

## Инструмент mcli

Rust-бинарь (стабильный тулчейн, edition 2024). Зависимости — `rusqlite`
(bundled, FTS5), `clap` и `serde`/`serde_json` (последние — только для MCP-сервера).

```sh
cargo run -q -- rebuild                        # пересобрать .memory/index.db из markdown
cargo run -q -- search "запрос" --limit 5      # гибрид: BM25 + метаданные-скор, RRF
cargo run -q -- search "запрос" --all          # проектный vault + ~/ai-memory
cargo run -q -- search "запрос" --topic topics # фильтр по каталогу
cargo run -q -- touch memory/topics/x.md       # пометить заметку использованной
cargo run -q -- stats                          # число заметок, дата сборки индекса
```

`--vault <path>` — путь к vault'у; по умолчанию `$AI_MEMORY_VAULT`, иначе `./memory`.
Каждый `search` и `touch` дописывается в `<vault>/.memory/search_log.jsonl`:
для search — тип запроса, effective-веса и полный ранжированный список (не
обрезанный `--limit`); для touch — отметка «использовано». Это датасет для
будущего обучения весов.

## MCP

`mcli mcp` — MCP-сервер (JSON-RPC 2.0, stdio): тулзы и prompt памяти доступны
любому MCP-клиенту (Zed, opencode, Claude Code и т.д.) без AGENTS.md в каждом
проекте — протокол приходит через `initialize.instructions`.

**Тулзы:** `memory_search`, `memory_rebuild`, `memory_stats`, `memory_touch`,
`vault_init` (идемпотентно создаёт структуру vault'а по запросу), хелперы сна:
`daily_list_unprocessed`, `daily_mark_processed`, `rejected_append`, `daily_rotate`.
**Prompt:** `sleep` — инструкции консолидации daily-заметок для модели (сон —
LLM-процесс; его детерминированные шаги — тулзы выше).

Пример регистрации (Zed, `~/.config/zed/settings.json`; аналогично в других клиентах):

```json
"context_servers": {
  "memcli": {
    "enabled": true,
    "command": "/абсолютный/путь/до/memcli/target/release/mcli",
    "args": ["mcp"],
    "env": {}
  }
}
```

Vault сервера: аргумент `vault` у каждого тулза, иначе `$AI_MEMORY_VAULT`,
иначе `./memory` (cwd сервера). Память per-device: vault живёт на машине
пользователя, наружу не уходит ничего, кроме явного `git push`.

### Streamable HTTP — `mcli serve` (фаза 5.1)

Второй транспорт для браузерных и не-stdio клиентов — свой минимальный
HTTP/1.1 (zero-deps сверх serde_json), bind только loopback:

```sh
cargo run -q -- serve --addr 127.0.0.1:8765  # эндпоинт http://127.0.0.1:8765/mcp
```

Протокол (MCP Streamable HTTP): `POST /mcp` — JSON-RPC (`initialize` выдаёт
`Mcp-Session-Id`, последующие запросы — с ним, иначе 404); уведомления — 202;
`GET /mcp` — 405 (исходящий стрим не предлагаем); `DELETE /mcp` — завершение
сессии; `OPTIONS` — CORS preflight; batch — 400.

Безопасность: bind только loopback; проверка Host-заголовка (защита от DNS
rebinding). Компромисс: CORS `*` — интринсивно браузерного доступа к памяти
(любая вкладка браузера на машине пользователя может достучаться до сервера;
так же делает llama.cpp).

## Сборка и тесты

```sh
cargo build
cargo test    # юнит-тесты: парсер frontmatter, скоринг, RRF, даты
```

## Дорожная карта (бэклог)

Закрыто в фазе 4: **context-conditioning** (4.1), **дедупликация результатов
search** (4.2), **датасет** (4.3: search_log — тип запроса, effective-веса,
полные ранги + отметка «использовано» через touch).

Открыто (отложено):

- **Эмбеддинги** (4.4): третий кандидат в RRF-fusion (локальная embedding-модель;
  хранение — BLOB + cosine, либо sqlite-vec при росте корпуса).
- **Обучение весов** (4.5) по датасету из `search_log.jsonl` + touch-отметок
  (pairwise ranking loss).

## Статус

Фазы 1–3 завершены: структура vault'а, сон, mcli (rebuild/search/touch/stats).
Фаза 4: 4.1–4.3 завершены (context-conditioning, дедупликация, датасет);
эмбеддинги и обучение весов отложены. Фаза 5: MCP-сервер `mcli mcp` (тулзы,
sleep-prompt, vault_init) + фаза 5.1: `mcli serve` (Streamable HTTP на loopback).
Подробности — в `MEMORY_TASKS.md`.
