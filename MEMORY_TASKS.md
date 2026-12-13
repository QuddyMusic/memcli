# MEMORY_TASKS.md — чек-лист задачи «система памяти агента»

> Единственный источник правды о прогрессе. Не держать в голове.
> Протокол: план (2–3 предложения в ответе) → выполнение микрошага → проверка → `[x]` → строка результата.
> После каждой фазы — остановка и отчёт. В фазу 4 не прыгать.

## Запросы пользователя (вне фаз)

- [x] 0.1 git init (запрос пользователя 2026-12-13) → репозиторий создан (ветка main), .gitignore с `.memory/`, коммит 95bfb2e (фаза 1).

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
