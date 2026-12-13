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

Rust-бинарь (стабильный тулчейн, edition 2024). Зависимости — только `rusqlite`
(bundled, FTS5) и `clap`.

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
эмбеддинги и обучение весов отложены. Подробности — в `MEMORY_TASKS.md`.
