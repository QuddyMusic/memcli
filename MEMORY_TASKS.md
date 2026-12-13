# MEMORY_TASKS.md — чек-лист задачи «система памяти агента»

> Единственный источник правды о прогрессе. Не держать в голове.
> Протокол: план (2–3 предложения в ответе) → выполнение микрошага → проверка → `[x]` → строка результата.
> После каждой фазы — остановка и отчёт. В фазу 4 не прыгать.

## Запросы пользователя (вне фаз)

- [x] 0.1 git init (запрос пользователя 2026-12-13) → репозиторий создан (ветка main), .gitignore с `.memory/`, коммит 95bfb2e (фаза 1).
- [x] 0.2 /sleep — нативная команда (запрос пользователя 2026-12-13) → в Zed skills И есть нативный механизм слэш-команд (docs/ai/skills.md: «type / in the message editor and select a skill by name»); создан skill .agents/skills/sleep/SKILL.md, старый .zed/commands/sleep.md удалён; исправлен битый YAML (закрывающая » была ASCII ", description в кавычках); проверено: PyYAML парсит frontmatter OK; ссылки в RULES/AGENTS/CURRENT обновлены.

## Фаза 1 — структура и файлы (без кода)

- [x] 1.1 Создать MEMORY_TASKS.md → готов: чек-лист фаз 1–3 + бэклог фазы 4 + принятые решения; проверено существованием файла.
- [x] 1.2 Папки vault'а → созданы memory/{active,daily,topics,procedures,archive}; проверено find -type d.
- [x] 1.3 daily/_TEMPLATE.md → готов по ТЗ (created/sleep_processed, секции События/Решения/Открытые вопросы); проверено wc/ls.
- [x] 1.4 topics/_TEMPLATE.md + procedures/_TEMPLATE.md → готовы: frontmatter tags/importance/created/last_used/access_count/confidence + заголовок; проверено.
- [x] 1.5 MEMORY.md → готов: 67 строк (норма 50–100), карта тем с wiki-links, состояние проекта, сущности, соглашения; проверено wc -l.
- [x] 1.6 RULES.md → готов: чтение после compact, запись (CURRENT целиком, daily, topics, личный vault), mcli search/touch/rebuild, хранение без удаления, сон, связи; проверено.
- [x] 1.7 active/CURRENT.md → готов: состояние «фаза 1 завершена», решения, открытые вопросы, след. шаги; проверено.
- [x] 1.8 Проверка → find: 6 файлов, 6 каталогов; MEMORY.md 67 строк. Фаза 1 завершена, отчёт дан.

## Фаза 2 — «Сон» (консолидация)

- [x] 2.1 Команда /sleep → готов .zed/commands/sleep.md: процесс из 7 шагов ТЗ + отчёт; mcli rebuild в шаге 7 условен (до фазы 3 — пропуск с фиксацией). Проверено существованием файла.
- [x] 2.2 Тестовые daily → созданы daily/2026-12-12.md и daily/2026-12-13.md (sleep_processed: false): реальные факты проекта + намеренный мусор (2 чистых лога ×2, устаревший план nightly, дубль, тривиальность).
- [x] 2.3 Прогнать /sleep → сон выполнен: созданы topics/{storage-principles,two-vaults,rust-toolchain,search-ranking}.md (wiki-links на источники, importance/last_used заполнены); archive/rejected.md — 7 пунктов (устаревшее/дубль/логи/тривиальное); MEMORY.md обновлён (карта тем + состояние); оба daily → sleep_processed: true; ротация >30 дней — нечего; mcli rebuild пропущен (фаза 3 не выполнена, зафиксировано).
- [x] 2.4 Проверка → grep: оба daily true, шаблон false; topics/ — 4 заметки + _TEMPLATE; rejected.md — 7 записей; MEMORY.md — 76 строк (норма 50–100).
- [x] 2.5 Стоп и отчёт по фазе → отчёт дан, остановка.

## Фаза 3 — индекс и поиск (Rust, бинарь mcli)

- [x] 3.1 Тулчейн и скелет → rustup 1.29.3, default stable (rustc 1.100.1, edition 2024), `rustup update stable` = unchanged; создан workspace (корень, members=["mcli"]), member mcli (clap 4.6, derive): rebuild/search{query,--limit,--topic,--all}/touch/stats, глобальный --vault → $AI_MEMORY_VAULT → ./memory; .gitignore + /target; проверено: cargo check OK, --help и заглушки работают.
- [x] 3.2 Парсер фронтматтера → mcli/src/frontmatter.rs: parse_note → Frontmatter(BTreeMap)+body; get_list/get_f64/get_i64; инлайн- и полнострочные комментарии; незакрытый `---` → всё тело; 8 unit-тестов — все ok (cargo test).
- [x] 3.3 mcli rebuild → готов: dates.rs (YM↔дни эпохи, Хиннант), rebuild.rs (схема notes+FTS5+meta, DROP/CREATE с нуля, обход active/daily/topics/procedures, пропуск _TEMPLATE и archive/, title из H1 или имени файла); 13/13 cargo test ok; прогон: «Проиндексировано заметок: 7 → memory/.memory/index.db». Решение: archive/ не индексируется (мёртвая память не должна попадать в поиск).
- [x] 3.4 Метаданные-скор → meta_score.rs: recency=exp(-ln2*d/30), utility=ln(1+access)/ln(1+max) (max=0 → 0 у всех), importance клампится 0..1; 4 unit-теста — ok (всего 17/17).
- [x] 3.5 mcli search → search.rs: набор A (bm25, OR-кавыченные токены — защита от спецсимволов MATCH), набор B (те же записи, метаданные-скор), глобальные ранги + RRF k=60, --limit/--topic (LIKE по префиксу path)/--all (общий fusion, 0.9 для личного при явном --vault; отсутствующего личного vault → пропуск); контекст — 2 строки от первого вхождения токена; 5 unit-тестов (всего 22/22 ok); прогон: top-1 по «markdown источник истины» = topics/storage-principles.md, --topic и --all работают.
- [x] 3.6 touch/stats → touch.rs: резолв пути (cwd → vault), сначала frontmatter файла (access_count+=1, last_used=сегодня; set_fields в парсере + 3 юнит-теста), затем UPDATE в БД (предупреждение при отсутствии строки); stats.rs: COUNT + built_at_days из meta. Проверено: 25/25 cargo test ok; touch topics/storage-principles.md → access_count=1 в файле; stats: 7 заметок, собран 2026-12-13.
- [x] 3.7 Лог search_log.jsonl → search_log.rs: ручной JSON-сериализатор (без serde), utc_timestamp (X в Y, без external crates), json_escape; запись {ts,query,results:[{path,score,rank_fts,rank_meta}]} в <vault>/.memory/search_log.jsonl после каждого search; ошибка записи → warning, search не ломается. Проверено: 27/27 cargo test ok; прогон search «rrf fusion» → JSONL-строка с 3 результатами и рангами.
- [x] 3.8 Прогон на реальном memory/ + правила → полный цикл: rebuild (7 заметок) → search «как сохранять решения» (top: daily-решения) → touch topics/rust-toolchain.md (access_count=1) → stats. .memory/ в .gitignore подтверждён git check-ignore (memory/.memory/index.db и search_log.jsonl игнорируются). RULES.md: добавлена строка про search_log.jsonl; создан AGENTS.md в корне проекта (mcli search/touch/rebuild, /sleep, cargo test перед коммитом).
- [x] 3.9 Стоп и отчёт по фазе → CURRENT.md перезаписан целиком (фаза 3 завершена); cargo test 27/27; rebuild/stats ок; коммит 258313f (исправлен: .gitignore target/ на любой глубине, mcli/target/ убран из индекса amend'ом). Фаза 3 сдана, остановка, отчёт дан. В фазу 4 не прыгать.

## Фаза 4 — бэклог (НЕ делать сейчас)

1. Эмбеддинги: sqlite-vec, третий кандидат в RRF-fusion.
2. Context-conditioning: разные веса наборов A/B под тип запроса («что решали» → recency; «как делать» → importance/utility). Первый шаг — множитель 0.9 в --all — сделан в фазе 3.
3. Датасет из search_log.jsonl + отметок «использовано» → обучение весов (pairwise ranking loss).
4. Дедупликация/группировка пересекающихся результатов search (одна заметка, всплывшая несколько раз на один запрос, — группировать). Решение 2026-12-13, подтверждено пользователем.

## Принятые решения (не пересматривать без причины)

- Markdown — истина; .memory/index.db — кэш, пересобирается `mcli rebuild`, стоит в .gitignore.
- Ничего не удалять физически; мёртвое → archive/ с причиной; отбраковка сна → archive/rejected.md.
- Личный vault ~/ai-memory/ создаётся при первом использовании (mcli/sleep), в фазе 1 не создаётся.
- Интра-vault ссылки — wiki-links [[...]]; меж-vault — текстовые упоминания ~/ai-memory/topics/x.md.
- Веса RRF k=60 и формулы метаданных захардкожены; обучение — только фаза 4.
- Зависимости mcli: только rusqlite (bundled, FTS5) и clap; Rust стабильный, edition 2024 (или 2021, если тулчейн старее).
- Поддиректории на темы — НЕ вводим: topics/ и procedures/ плоские; одна заметка = одна тема/сущность; заметка >~150 строк — сплит с wiki-links (делает сон). контекст ограничен слоями: always-loaded только MEMORY.md+CURRENT.md, темы — лениво через mcli search (путь|score|title|2 строки). Решение 2026-12-13, подтверждено пользователем.
