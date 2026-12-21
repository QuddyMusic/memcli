# CURRENT.md — рабочая память

> Перезаписывается ЦЕЛИКОМ в конце каждого этапа. Актуальное состояние, не патчи.

## Текущая задача

Проект **memcli** (бинарь **mcli**) — система памяти агента. Фазы 1–4 (активный объём)
сданы, запушены на GitHub (`git@github.com:QuddyMusic/memcli.git`, sha256, HEAD 97d6232).

**Текущая фаза 5 — MCP-сервер `mcli mcp`** (открыта 2026-12-21): превратить систему в
MCP-сервер, чтобы тулзы были всегда в контексте модели (модель забывает протокол),
sleep — как MCP prompt, vault_init — создание структуры по запросу без AGENTS.md в
каждом проекте. Чек-лист микрошагов 5.0–5.11 — в MEMORY_TASKS.md (раздел «Фаза 5»).
Статус: 5.0 закрыт (чек-лист + решения записаны), следующий — 5.1 (зависимости
serde+serde_json).

## Состояние

- 2026-12-13 — фазы 1–3 и /sleep завершены (структура vault'а; консолидация daily;
  бинарь mcli: rebuild/search/touch/stats, RRF, search_log; skill .agents/skills/sleep).
- 2026-12-14 — фаза 4 (активный объём): 4.1 context-conditioning, 4.2 дедупликация
  search, 4.3 датасет (search_log+touch), 4.6 UTC-фикс; 42/42 cargo test; имя проекта
  — memcli, бинарь — mcli (финально); /sleep консолидировал daily/2026-12-14.
- 2026-12-14 — пуш на GitHub (вариант B): репо sha256, история конвертирована
  fast-import (метаданные сохранены), HEAD-коммит кода 48b8f2a; хеши в памяти обновлены;
  коммит памяти 97d6232; временные артефакты удалены. Репозиторий чистый, синхрон с origin.
- 2026-12-21 — **открыта фаза 5 (MCP)**: обсуждены и зафиксированы решения (см. ниже);
  чек-лист 5.0–5.11 в MEMORY_TASKS.md; 5.0 закрыт; решения — в daily/2026-12-21.md.

## Ключевые решения

- **Имя проекта — memcli**; бинарь — mcli, финально (не переименовывать).
- Markdown — истина; `.memory/index.db` — кэш (topics/storage-principles.md).
- Два vault'а: проектный в git, личный `~/ai-memory/` — **схема сохранена в MCP-мире**.
- Сон: консолидация daily в topics/procedures, отбраковка в rejected.md, ничего не удаляем.
- Поиск: RRF k=60; метаданные-скор параметризован типом запроса (topics/search-ranking.md).
- mcli: стабильный Rust, edition 2024; зависимости rusqlite (bundled) + clap +
  **serde/serde_json (добро пользователя 2026-12-21, исключение ради MCP)**.
- /sleep — нативный skill Zed (topics/zed-skills.md); frontmatter со спецсимволами —
  в кавычках (procedures/yaml-frontmatter.md).
- topics/ и procedures/ плоские; заметка >~150 строк — сплит.
- Фаза 4: 4.1–4.3 сданы; 4.4/4.5 (эмбеддинги, обучение весов) отложены.
- **Фаза 5 (MCP)**: `mcli mcp` stdio JSON-RPC 2.0; тулзы search/touch/rebuild/stats/
  vault_init + хелперы сна (daily_list_unprocessed, daily_mark_processed,
  rejected_append, daily_rotate); sleep = MCP prompt; сервер для любых MCP-клиентов;
  приватность per-device (vault локален, наружу только git push).
- **Фаза 5.1 (после 5, по команде)**: `mcli serve` Streamable HTTP на 127.0.0.1
  (свой минимальный HTTP, zero-deps сверх serde_json); вариант (a): только эндпоинт,
  без встроенного UI.

## Открытые вопросы

- Проверить поддержку `instructions` сервера в Zed при интеграции (микрошаг 5.10).

## След. шаги

1. Микрошаг 5.1: serde + serde_json в mcli/Cargo.toml, cargo check.
2. Далее по чек-листу 5.2–5.11 (один микрошаг — один ответ).
3. Бэклог (не прыгать без добро): 4.4 эмбеддинги, 4.5 обучение весов.
