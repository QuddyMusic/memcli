# MEMORY_TASKS.md — чек-лист задачи «система памяти агента»

> Единственный источник правды о прогрессе. Не держать в голове.
> Протокол: план (2–3 предложения в ответе) → выполнение микрошага → проверка → `[x]` → строка результата.
> После каждой фазы — остановка и отчёт. В фазу 4 не прыгать.

## Запросы пользователя (вне фаз)

- [x] 0.1 git init (запрос пользователя 2026-12-13) → репозиторий создан (ветка main), .gitignore с `.memory/`, коммит 95bfb2e (фаза 1).
- [x] 0.2 /sleep — нативная команда (запрос пользователя 2026-12-13) → в Zed skills И есть нативный механизм слэш-команд (docs/ai/skills.md: «type / in the message editor and select a skill by name»); создан skill .agents/skills/sleep/SKILL.md, старый .zed/commands/sleep.md удалён; исправлен битый YAML (закрывающая » была ASCII ", description в кавычках); проверено: PyYAML парсит frontmatter OK; ссылки в RULES/AGENTS/CURRENT обновлены.
- [x] 0.3 имя проекта — memrist (запрос пользователя 2026-12-14) → кандидаты проверены на crates.io (mnemo/mneme/memex/engram заняты AI-memory проектами); memrist свободен (0 крейтов); одобрен пользователем. Бинарь пока mcli — переименование отдельным микрошагом. (Позже пересмотрено пользователем — финальное имя: memcli, см. 0.6.)
- [x] 0.4 README.md + подготовка к паблику (запрос пользователя 2026-12-14) → README.md создан (public-safe: без адресов серверов и ключей); из MEMORY_TASKS.md убран URL llama.cpp (заменён плейсхолдером); .gitignore дополнен (*.bak*, *.bak-*, *.tmp, *.swp).
- [x] 0.5 Бинарь — **mcli, финально** (прямая воля пользователя 2026-12-14: «Бинарь не переименовывай. Мне нравится mcli больше») → переименование вне объёма задачи; заголовок README об именах проекта не меняет имя бинаря.
- [x] 0.6 Имя проекта — **memcli** (решение пользователя 2026-12-14). Проверка кандидатов: memrist — чист (crates.io: 0 крейтов; GitHub: точного совпадения нет); mcli — занят (сквот-крейт + waneck/mcli, dormant); memcli — crates.io свободен, на GitHub есть Strawberry-Study-Group/memcli (та же ниша, dormant с 2026-05) — риск коллизии при паблике озвучен, пользователь выбрал memcli. Рекомендация была memrist. Финально: проект — memcli, бинарь — mcli (0.5). README и файлы памяти поправлены.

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

## Фаза 4 — расширение индекса (открыта 2026-12-13, добро пользователя)

Приоритет исходного бэклога: 1) эмбеддинги, 2) context-conditioning, 3) обучение.
Эмбеддинги (4.4/4.5) отложены: embedding-сервер подниматься не будет (решение 4.0).
Активные шаги: 4.1, 4.2, 4.3 — чистая логика, ноль новых зависимостей.

### 4.0 РЕШЕНИЯ — ПРИНЯТЫ 2026-12-14 (подтверждено пользователем)

- (а) имя проекта: **memcli** (решение пользователя 2026-12-14; факты проверки
  кандидатов — микрошаг 0.6). Бинарь — mcli, финально (0.5).
- (б) эмбеддинги (4.4/4.5): **отложены**. Второй embedding-сервер не поднимается;
  вернуться к пункту при появлении локальной embedding-модели.
- (в) HTTP: **не нужен** — требовался только для эмбеддингов-эндпоинта.
- (г) зависимости фазы 4: **ноль новых** — 4.1–4.3 на rusqlite + clap.
  Хранение векторов (BLOB+cosine vs sqlite-vec) — вопрос отложен вместе с 4.4.
- Справка (не для публичного репозитория): llama.cpp пользователя — http://<host>:<port>
  (конфиг Zed), требует API-ключ; это чат-сервер, одна модель на инстанс.

### Микрошаги

- [x] 4.1 Context-conditioning: классификация типа запроса («что решали» → выше
      recency; «как делать» → выше importance/utility) и подстройка весов наборов
      A/B. Первый шаг (множитель 0.9 в --all) сделан в фазе 3. Проверка: cargo test.
      → готов: mcli/src/context.rs — QueryKind{Decision,Procedure,Neutral}, classify()
      по ключевым словам («как» — по границам слов, чтобы не ловить «однако/также»;
      решение проверяется раньше процедуры). Мета-веса: D=0.7/0.2/0.1, P=0.3/0.4/0.3,
      N=0.5/0.3/0.2; RRF-веса наборов A/B: D=1.0/1.2 (доверяем свежести), P=1.2/1.0
      (доверяем лексике). meta_score/rrf_score параметризованы весами; тип запроса
      печатается в stderr (stdout-формат не изменён). Проверка: 35/35 cargo test,
      warnings нет; живой прогон: «что решали…»→decision, «как делать…»→procedure.
- [x] 4.2 Дедупликация результатов search: группировка пересекающихся хитов одной
      заметки (решение 2026-12-13). Проверка: cargo test.
      → готов: дубль = одинаковый относительный путь + одинаковое тело (один документ
      в двух vault'ах при --all; внутри одного vault'а дубли невозможны — path
      PRIMARY KEY). Чистая функция dedup_keep + body_hash (search.rs, std-хэш,
      ноль новых зависимостей); дедупликация до truncate(limit), пропущенные дубли —
      в stderr, формат stdout не изменён. Проверка: 39/39 cargo test, build без
      warnings; живой smoke (--all, идентичная заметка в двух vault'ах): оставлен
      проектный хит (0.0328), дубль ~/ai-memory/topics/x.md пропущен (0.0290,
      множитель 0.9). Не закоммичено (вместе с 4.1).
- [x] 4.3 Датасет: расширить search_log.jsonl (тип запроса, effective-веса, полные
      ранги) + отметка «использовано» через touch → датасет для обучения.
      → готов: search-событие лога — {ts, query, kind, weights:{meta, set},
      results:[{path, score, fts, meta, rank_fts, rank_meta}]} — полный ранжированный
      список, не обрезанный --limit (limit применяется только к отображению в main);
      touch дописывает {ts, event:"touch", path} в тот же лог — склейка по path
      даёт датасет для 4.5. SearchOutput{kind, meta_w, set_w, hits} (search.rs);
      log_search/log_touch (search_log.rs). Проверка: 41/41 cargo test, build без
      warnings; живой smoke (временной vault): в логе kind/weights/полные ранги,
      touch-событие на месте; реальный поиск в проектном vault — формат stdout не
      изменён. Наблюдение: даты в mcli — UTC (today_days), вечером по MSK last_used
      отстаёт от локальной даты на день (поведение фазы 3, внутренне непротиворечиво;
      зафиксировано, не чинилось — вне объёма 4.3).
- [x] 4.6 UTC-фикс: today_days() теперь берёт локальную дату через системную
      `date +%Y-%m-%d` (учитывает TZ), фолбэк UTC (utc_today_days); sanity-тест
      today_days vs UTC ±1 день. Файл: mcli/src/dates.rs. Проверка: 42/42 cargo
      test, build без warnings, rebuild+stats → «Индекс собран: 2026-12-14»
      (локальная дата MSK). Решает наблюдение из 4.3: recency/last_used/built_at
      теперь по локальной дате, вровень с датами frontmatter.
- [ ] 4.4 (ОТЛОЖЕНО — без embedding-сервера) векторы: BLOB+cosine или sqlite-vec +
      третий кандидат в RRF-fusion. Проверка: cargo test + rebuild + search.
- [ ] 4.5 (ОТЛОЖЕНО вместе с 4.4) Обучение весов (pairwise ranking loss) — когда
      датасет наберёт достаточно примеров (search_log + touch-отметки).

## Фаза 5 — MCP-сервер `mcli mcp` (открыта 2026-12-21, добро пользователя)

Мотив: система работает только когда модель реально использует её; модель забывает.
MCP даёт инструменты модели постоянно в контексте + sleep как MCP prompt (slasher-команда)
+ vault_init (структура создаётся по запросу, без AGENTS.md в каждом проекте).

### Решения фазы 5 (2026-12-21, подтверждено пользователем)

- Зависимости: serde + serde_json РАЗРЕШЕНЫ (исключение из правила «только rusqlite+clap», вариант (a)).
- Сон = MCP prompt (инструкция консолидации) + детерминированные хелпер-тулзы (не один тулз).
- Двухуровневая схема vault'ов СОХРАНЯЕТСЯ: проектный + личный ~/ai-memory; --all остаётся.
- Транспорт: фаза 5 = stdio (Zed, opencode, Claude Code и прочие); сервер должен быть
  пригоден для других клиентов (не только Zed). Фаза 5.1 (ПОСЛЕ, последовательно) =
  Streamable HTTP на 127.0.0.1 для браузерных клиентов; вариант (a): только эндпоинт,
  БЕЗ встроенного UI; изоляция памяти по устройствам — каждый device со своим сервером и vault.
- Конфиг Zed: агент сам прописывает в ~/.config/zed/settings.json (с бэкапом перед правкой).

### Микрошаги

- [x] 5.0 Чек-лист фазы 5 в MEMORY_TASKS.md + решения в daily/2026-12-21 + rebuild.
- [x] 5.1 Зависимости serde + serde_json в mcli/Cargo.toml. Проверка: cargo check.
      Коммит 9492bde; предупреждения unused-dep до подключения (ожидаемы).
- [x] 5.2 Типы JSON-RPC 2.0 (Request/Notification, RequestId untagged num/str, коды ошибок,
      success/error-конструкторы) — mcli/src/mcp/rpc.rs. Проверка: 7 юнит-тестов (коммит 23178b5).
- [x] 5.3 stdio-транспорт — mcli/src/mcp/server.rs: цикл stdin→dispatch→stdout, notifications
      без ответа, initialize (эхо protocolVersion, capabilities tools+prompts, serverInfo,
      instructions), ping, неизвестный метод → -32601. Проверка: тесты + echo-сеанс живьём.
- [x] 5.4 Реестр тулз + tools/list + tools/call: memory_search (query/limit/topic/all/vault),
      Session::vault_for (vault-override в аргументах), search_log пишется. Проверка: тесты +
      ручной вызов через echo-сеанс (коммит 5a9dcea).
- [x] 5.5 tools/call: memory_rebuild/memory_stats/memory_touch; рефакторинг stats.rs
      (stats_data) и touch.rs (TouchResult) для переиспользования без печати в stdout.
- [x] 5.6 vault_init — mcli/src/mcp/vault.rs: идемпотентно (существующее не перезаписывает),
      встроенные шаблоны (MEMORY/RULES/CURRENT/_TEMPLATE/rejected-заголовок), personal:true →
      ~/ai-memory. Проверка: 3 юнит-теста + тест диспетчера + смоук на /tmp (коммит 5a9dcea…
      → a0e0e3e).
- [x] 5.7 Хелперы сна — mcli/src/mcp/sleep.rs: list_unprocessed/mark_processed (защита от
      path traversal)/append_rejected/rotate (только processed, старше N дней, коллизии —
      пропуск без удаления). Проверка: 6 юнит-тестов + dispatch-тест; 74/74 (коммит a0e0e3e).
- [x] 5.8 prompts/list + prompts/get — mcli/src/mcp/prompts.rs: prompt «sleep» (адаптация
      SKILL.md под MCP-тулзы, ссылается на все хелперы), аргумент vault (optional).
      Проверка: 3 юнит-теста + ручной вызов; 77/77 (коммит ea20111).
- [x] 5.9 Смоук: полный сеанс initialize→tools/list→vault_init(/tmp)→rebuild→search→
      daily_list→stats — все ответы корректны (1 заметка в свежем vault — by design:
      индексируются только active/daily/topics/procedures); 77/77 cargo test.
- [x] 5.10 Zed: бэкап settings.json → .memory/zed-settings.json.bak-20261221; блок memcli
      вставлен в context_servers (anchor по началу строки; проверено diff'ом: файл = бэкап
      + 10 строк блока). Ловушка: первый sed вставил блок и в вложенные "context_servers": {}
      — откатано из бэкапа. Проверка «тулзы видны модели» — после перезапуска Zed (пользователь).
- [x] 5.10a Проверено 2026-12-21 после перезапуска Zed: тулзы memcli видны модели;
      живой прогон всех тулз (search/stats/vault_init idempotent/rejected_append/
      rebuild/touch + негативные: mark_processed на несуществующий файл).
- [x] 5.11 README: раздел «MCP» (тулзы, prompt, пример конфига Zed, privacy per-device);
      зависимости и статус обновлены. Коммит — в конце микрошага.

### Фаза 5.1 (выполнена 2026-12-21 по команде пользователя)

- [x] `mcli serve` — Streamable HTTP MCP на 127.0.0.1 (свой минимальный HTTP/1.1
      на std::net, zero-deps сверх serde_json; вариант (a) — эндпоинт без UI).
      mcli/src/mcp/http.rs: POST /mcp → JSON-RPC через тот же handle_line (stdio-ядро
      не задвоено); initialize выдаёт Mcp-Session-Id, остальные запросы без валидной
      сессии — 404; уведомления — 202; GET → 405 (исходящий стрим не предлагаем);
      DELETE → завершение сессии; OPTIONS → CORS preflight; проверка Host — защита
      от DNS rebinding; batch → 400. --addr по умолчанию 127.0.0.1:8765.
      Проверка: 85/85 cargo test (8 HTTP-тестов на ephemeral-порту); живой curl-смоук:
      initialize (сессия+CORS+instructions) → tools/call search (реальные результаты)
      → DELETE 200. Компромисс зафиксирован: CORS * (интринсивно браузерного доступа,
      как у llama.cpp); bind только loopback.

## Принятые решения (не пересматривать без причины)

- Markdown — истина; .memory/index.db — кэш, пересобирается `mcli rebuild`, стоит в .gitignore.
- Ничего не удалять физически; мёртвое → archive/ с причиной; отбраковка сна → archive/rejected.md.
- Личный vault ~/ai-memory/ создаётся при первом использовании (mcli/sleep), в фазе 1 не создаётся.
- Интра-vault ссылки — wiki-links [[...]]; меж-vault — текстовые упоминания ~/ai-memory/topics/x.md.
- Веса RRF k=60 и формулы метаданных захардкожены; обучение — только фаза 4.
- Зависимости mcli: только rusqlite (bundled, FTS5) и clap; Rust стабильный, edition 2024 (или 2021, если тулчейн старее).
  Исключение (добро пользователя 2026-12-21): serde + serde_json — ради MCP-сервера (фаза 5).
- Поддиректории на темы — НЕ вводим: topics/ и procedures/ плоские; одна заметка = одна тема/сущность; заметка >~150 строк — сплит с wiki-links (делает сон). контекст ограничен слоями: always-loaded только MEMORY.md+CURRENT.md, темы — лениво через mcli search (путь|score|title|2 строки). Решение 2026-12-13, подтверждено пользователем.
