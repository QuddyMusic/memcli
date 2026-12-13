# CURRENT.md — рабочая память

> Перезаписывается ЦЕЛИКОМ в конце каждого этапа. Актуальное состояние, не патчи.

## Текущая задача

Строится система памяти агента для длинных проектов (чек-лист: MEMORY_TASKS.md в корне проекта).
Проект называется **memcli**, бинарь — **mcli** (финально). Фазы 1–3 и /sleep сданы и
закоммичены (HEAD dd9509b). Фаза 4 открыта: активны 4.1–4.3, эмбеддинги (4.4/4.5) и
обучение весов отложены.

## Состояние

- 2026-12-13 — фаза 1 завершена: структура vault'а, шаблоны, MEMORY/RULES/CURRENT;
  инициализирован git-репозиторий (main, .gitignore с `.memory/`), коммит 95bfb2e.
- 2026-12-13 — фаза 2 завершена: тестовая консолидация daily 2026-12-12/2026-12-13;
  созданы topics/{storage-principles,two-vaults,rust-toolchain,search-ranking}.md;
  archive/rejected.md — отбраковка.
- 2026-12-13 — фаза 3 завершена: бинарь `mcli` (workspace в корне, member mcli/;
  stable rustc 1.100.1, edition 2024; rusqlite bundled + clap): rebuild, search
  (BM25 + метаданные-скор, RRF k=60, --limit/--topic/--all), touch, stats;
  search_log.jsonl; 27/27 cargo test; коммиты 258313f, ff6486c.
- 2026-12-13 — /sleep — нативная slash-команда Zed (skill .agents/skills/sleep/
  SKILL.md); проверен живым запуском: консолидация daily/2026-12-13 выполнена,
  созданы topics/zed-skills.md и procedures/yaml-frontmatter.md, rejected.md
  дополнен, индекс пересобран.
- 2026-12-14 — согласован объём фазы 4: активны 4.1 (context-conditioning),
  4.2 (дедупликация search), 4.3 (датасет: search_log + touch). Эмбеддинги (4.4/4.5)
  и обучение весов отложены. Ноль новых зависимостей (только rusqlite bundled + clap).
- 2026-12-14 — имя проекта утверждено: **memcli** (решение пользователя; сравнение
  кандидатов memrist/mcli/memcli — в daily/2026-12-14.md и чек-листе 0.6).
  README.md и файлы памяти поправлены.
- 2026-12-14 — бинарь — **mcli, финально**, НЕ переименовывать (прямая воля пользователя).
- 2026-12-14 — создан README.md; .gitignore расширен для паблика (*.bak*, *.tmp, *.swp);
  приватный адрес llama.cpp в MEMORY_TASKS.md заменён плейсхолдером.
- Не закоммичено: README.md, MEMORY_TASKS.md, .gitignore, memory/MEMORY.md,
  memory/active/CURRENT.md, memory/daily/2026-12-14.md. HEAD = dd9509b.

## Ключевые решения

- **Имя проекта — memcli** (решение пользователя 2026-12-14); бинарь — mcli, финально.
- Markdown — истина; `.memory/index.db` — кэш (подробнее: topics/storage-principles.md).
- Два vault'а: проектный в git, личный `~/ai-memory/` локально (topics/two-vaults.md).
- Сон: консолидация daily в topics/procedures, отбраковка в rejected.md, физически ничего не удаляем.
- Поиск: RRF k=60, веса захардкожены, лог запросов для фазы 4 (topics/search-ranking.md).
- mcli: только стабильный Rust, rusqlite (bundled) + clap (topics/rust-toolchain.md);
  workspace в корне проекта, member mcli/.
- /sleep — нативный skill Zed (единственный механизм слэш-команд; topics/zed-skills.md);
  frontmatter-строки со спецсимволами — в кавычках (procedures/yaml-frontmatter.md).
- topics/ и procedures/ плоские, без поддиректорий на темы; заметка >~150 строк — сплит.
- Фаза 4: активны только 4.1–4.3; ноль новых зависимостей; HTTP и embedding-сервер
  не поднимаем (решения 4.0).

## Открытые вопросы

(нет)

## След. шаги

1. Закоммитить пакет (README, MEMORY_TASKS, .gitignore, MEMORY.md, CURRENT, daily) — по добро пользователя.
2. Микрошаг 4.1 (context-conditioning) → 4.2 (дедупликация) → 4.3 (датасет);
   после фазы — стоп и отчёт. Beyond объёма фазы 4 не прыгать.
