# CURRENT.md — рабочая память

> Перезаписывается ЦЕЛИКОМ в конце каждого этапа. Актуальное состояние, не патчи.

## Текущая задача

Строится система памяти агента для длинных проектов (чек-лист: MEMORY_TASKS.md в корне проекта).
Проект называется **memcli**, бинарь — **mcli** (финально). Фазы 1–3 и /sleep сданы и
закоммичены (HEAD 52849a9 — 4.1+4.2). Фаза 4: 4.1–4.3 сданы (4.3 НЕ закоммичена);
эмбеддинги (4.4/4.5) и обучение весов отложены. Активный объём фазы 4 завершён.

## Состояние

- 2026-12-13 — фаза 1 завершена: структура vault'а, шаблоны, MEMORY/RULES/CURRENT;
  git-репозиторий (main, .gitignore с `.memory/`), коммит 95bfb2e.
- 2026-12-13 — фаза 2 завершена: консолидация daily 2026-12-12/2026-12-13;
  topics/{storage-principles,two-vaults,rust-toolchain,search-ranking}.md;
  archive/rejected.md.
- 2026-12-13 — фаза 3 завершена: бинарь `mcli` (workspace в корне, member mcli/;
  stable rustc 1.100.1, edition 2024; rusqlite bundled + clap): rebuild, search
  (BM25 + метаданные-скор, RRF k=60, --limit/--topic/--all), touch, stats;
  search_log.jsonl; коммиты 258313f, ff6486c.
- 2026-12-13 — /sleep — нативная slash-команда Zed (skill .agents/skills/sleep/
  SKILL.md); проверен живым запуском (topics/zed-skills, procedures/yaml-frontmatter).
- 2026-12-14 — имя проекта утверждено: **memcli** (решение пользователя; сравнение
  кандидатов memrist/mcli/memcli — в daily/2026-12-14.md и чек-листе 0.6);
  бинарь — **mcli, финально** (не переименовывать). README + память поправлены,
  коммит 0d36953.
- 2026-12-14 — согласован объём фазы 4: активны 4.1, 4.2 (дедупликация search),
  4.3 (датасет). Эмбеддинги (4.4/4.5) и обучение весов отложены; ноль новых
  зависимостей; HTTP/embedding-сервер не поднимаем (решения 4.0).
- 2026-12-14 — **микрошаг 4.1 (context-conditioning) сдан**: mcli/src/context.rs —
  QueryKind{Decision,Procedure,Neutral} + classify() по ключевым словам (решение
  проверяется раньше процедуры; «как» — по границам слов). Мета-веса набора B:
  D=0.7/0.2/0.1, P=0.3/0.4/0.3, N=0.5/0.3/0.2. RRF-веса наборов A/B: D=1.0/1.2,
  P=1.2/1.0, N=1.0/1.0. meta_score/rrf_score параметризованы весами; тип запроса
  печатается в stderr (stdout-формат не изменён). Проверка: 35/35 cargo test,
  build без warnings, живой прогон: «что решали…»→decision, «как делать…»→procedure.
- 2026-12-14 — **микрошаг 4.2 (дедупликация search) сдан**: dedup_keep (search.rs) —
  дубль = одинаковый относительный путь + одинаковое тело (один документ в двух
  vault'ах при --all; внутри vault'а дубли невозможны — path PRIMARY KEY).
  Дедупликация до truncate(limit), пропущенные дубли → stderr, stdout не изменён.
  Проверка: 39/39 cargo test, build без warnings; живой smoke (--all): оставлен
  проектный хит, дубль ~/ai-memory пропущен (множитель 0.9).
- 2026-12-14 — 4.1+4.2 закоммичены (52849a9).
- 2026-12-14 — **микрошаг 4.3 (датасет) сдан**: search-событие лога — {ts, query,
  kind, weights:{meta,set}, results:[{path, score, fts, meta, rank_fts, rank_meta}]},
  полный ранжированный список (не обрезается --limit — limit только для отображения
  в main); touch дописывает {ts, event:"touch", path} в тот же лог — склейка по path
  даст датасет для обучения весов (4.5). SearchOutput{kind, meta_w, set_w, hits};
  log_search/log_touch. Проверка: 41/41 cargo test, build без warnings; smoke на
  временном vault (kind/weights/полные ранги + touch-событие) и реальный поиск
  (stdout не изменён). Наблюдение: даты mcli — UTC, вечером по MSK last_used
  отстаёт на день (поведение фазы 3; зафиксировано, не чинилось).
- Не закоммичено (после 52849a9): mcli/src/{search,search_log,touch,main}.rs (4.3),
  MEMORY_TASKS.md, README.md, memory/ (topics/search-ranking — формат лога).
  HEAD = 52849a9.

## Ключевые решения

- **Имя проекта — memcli**; бинарь — mcli, финально (не переименовывать).
- Markdown — истина; `.memory/index.db` — кэш (topics/storage-principles.md).
- Два vault'а: проектный в git, личный `~/ai-memory/` локально (topics/two-vaults.md).
- Сон: консолидация daily в topics/procedures, отбраковка в rejected.md, ничего не удаляем.
- Поиск: RRF k=60; метаданные-скор параметризован типом запроса (topics/search-ranking.md).
- mcli: только стабильный Rust, rusqlite (bundled) + clap (topics/rust-toolchain.md);
  workspace в корне проекта, member mcli/.
- /sleep — нативный skill Zed (topics/zed-skills.md); frontmatter-строки со
  спецсимволами — в кавычках (procedures/yaml-frontmatter.md).
- topics/ и procedures/ плоские; заметка >~150 строк — сплит.
- Фаза 4: 4.1–4.3 сданы (активный объём завершён); ноль новых зависимостей; без HTTP/серверов.
- 4.3: --limit только для отображения; в search_log — полный ранжированный список
  + touch-события (датасет для 4.5).
- Дедупликация (4.2): ключ — (относительный путь, хэш тела); разные тела — не дубль,
  одинаковые тела в разных путях — забота сна, не поиска.
- Context-conditioning (4.1): веса по типу запроса — D: мета 0.7/0.2/0.1, наборы 1.0/1.2;
  P: мета 0.3/0.4/0.3, наборы 1.2/1.0; N — дефолт фазы 3 (0.5/0.3/0.2, 1.0/1.0).

## Открытые вопросы

(нет)

## След. шаги

1. Закоммитить 4.3 (mcli/src/{search,search_log,touch,main}.rs + MEMORY_TASKS.md +
   README.md + memory/) — по добро пользователя (перед коммитом cargo test).
2. Активный объём фазы 4 (4.1–4.3) завершён → стоп и отчёт по протоколу.
   4.4 (эмбеддинги) и 4.5 (обучение весов) — отложены, не прыгать.
3. Опционально (решение пользователя): локальные даты в today_days (UTC-нюанс
   last_used вечером по MSK).
