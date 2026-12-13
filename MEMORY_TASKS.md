# MEMORY_TASKS.md — чек-лист задачи «система памяти агента»

> Единственный источник правды о прогрессе. Не держать в голове.
> Протокол: план (2–3 предложения в ответе) → выполнение микрошага → проверка → `[x]` → строка результата.
> После каждой фазы — остановка и отчёт. В фазу 4 не прыгать.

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

- [ ] 2.1 Команда /sleep: .zed/commands/sleep.md — текст процесса консолидации по ТЗ (формат кастомных слэш-команд Zed уточнить по докам)
- [ ] 2.2 Тестовые daily-заметки (2–3 шт., sleep_processed: false, с намеренным мусором: дубли, чистый лог действий, устаревшее, тривиальное)
- [ ] 2.3 Прогнать /sleep: отбраковка → archive/rejected.md (пункт+причина+дата), слияние в topics/procedures, обновление MEMORY.md, archive старых daily, sleep_processed: true
- [ ] 2.4 Проверка: rejected.md заполнен, topics/procedures обновлены, флаги выставлены
- [ ] 2.5 Стоп и отчёт по фазе

## Фаза 3 — индекс и поиск (Rust, бинарь mcli)

- [ ] 3.1 rustup update stable; rustup default stable (иначе переключить). Cargo workspace (корень проекта), member `mcli`; CLI-скелет на clap: rebuild/search/touch/stats, --vault <path> по умолчанию $AI_MEMORY_VAULT или ./memory → cargo check
- [ ] 3.2 Парсер YAML-фронтматтера (свой минимальный: ключ: значение, списки [a, b], комментарии #) + unit-тесты → cargo test
- [ ] 3.3 mcli rebuild: таблица notes(path,title,tags,importance,created,last_used,access_count,confidence,body) + FTS5 по title+tags+body;重建 с нуля из markdown → cargo test + прогон
- [ ] 3.4 Метадата-скор: 0.5*recency + 0.3*importance + 0.2*utility; recency = exp(-ln(2)*days/30); utility = ln(1+access)/ln(1+max_access) → cargo test
- [ ] 3.5 mcli search: RRF-фьюжн (k=60) наборов A (FTS5 bm25()) и B (метаданные); --limit, --topic, --all (общий fusion; кандидаты личного vault при явном --vault проектного — множитель 0.9); вывод путь|score|title|2 строки контекста → cargo test
- [ ] 3.6 mcli touch <path> (access_count+1, last_used=сегодня) и mcli stats (число заметок, дата сборки индекса)
- [ ] 3.7 Лог: каждый search дописывает .memory/search_log.jsonl {ts, query, results:[{path,score,rank_fts,rank_meta}]}
- [ ] 3.8 Прогон на реальном memory/; .memory/ в .gitignore; обновить RULES.md и AGENTS.md (mcli search/rebuild/touch)
- [ ] 3.9 Стоп и отчёт по фазе

## Фаза 4 — бэклог (НЕ делать сейчас)

1. Эмбеддинги: sqlite-vec, третий кандидат в RRF-fusion.
2. Context-conditioning: разные веса наборов A/B под тип запроса («что решали» → recency; «как делать» → importance/utility). Первый шаг — множитель 0.9 в --all — сделан в фазе 3.
3. Датасет из search_log.jsonl + отметок «использовано» → обучение весов (pairwise ranking loss).

## Принятые решения (не пересматривать без причины)

- Markdown — истина; .memory/index.db — кэш, пересобирается `mcli rebuild`, стоит в .gitignore.
- Ничего не удалять физически; мёртвое → archive/ с причиной; отбраковка сна → archive/rejected.md.
- Личный vault ~/ai-memory/ создаётся при первом использовании (mcli/sleep), в фазе 1 не создаётся.
- Интра-vault ссылки — wiki-links [[...]]; меж-vault — текстовые упоминания ~/ai-memory/topics/x.md.
- Веса RRF k=60 и формулы метаданных захардкожены; обучение — только фаза 4.
- Зависимости mcli: только rusqlite (bundled, FTS5) и clap; Rust стабильный, edition 2024 (или 2021, если тулчейн старее).
