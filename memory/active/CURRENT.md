# CURRENT.md — рабочая память

> Перезаписывается ЦЕЛИКОМ в конце каждого этапа. Актуальное состояние, не патчи.

## Текущая задача

Проект **memcli** (бинарь **mcli**) — система памяти агента для длинных проектов.

**Фаза 5 (MCP-сервер) реализована 2026-12-21**: `mcli mcp` — JSON-RPC 2.0 по stdio
с тулзами памяти, хелперами сна, vault_init и prompt «sleep». Зарегистрирован в Zed
(нужен перезапуск, чтобы тулзы появились в сессиях). Осталось только подтверждение
пользователя, что тулзы видны модели.

GitHub: `git@github.com:QuddyMusic/memcli.git` (sha256). Локальные коммиты фазы 5
(9492bde…ea20111 + память) — НЕ запушены (ожидает команды пользователя).

## Состояние

- 2026-12-13/14 — фазы 1–4 (активный объём) завершены: vault, сон (/sleep — skill Zed),
  mcli (rebuild/search/touch/stats, RRF, search_log, context-conditioning, дедуп,
  датасет, UTC-фикс); 42/42 тестов тогда.
- 2026-12-14 — пуш на GitHub (вариант B): репо sha256, история конвертирована
  fast-import; хеши в памяти обновлены; HEAD-коммит кода 48b8f2a.
- 2026-12-21 — фаза 5 открыта: решения зафиксированы (serde/serde_json разрешены;
  сон = prompt + хелперы; двухуровневая схема vault'ов; клиент-независимость;
  приватность per-device). Чек-лист 5.0–5.11 — MEMORY_TASKS.md.
- 2026-12-21 — **фаза 5 реализована**: `mcli mcp` (mcli/src/mcp/: rpc, server, tools,
  vault, sleep, prompts). Тулзы: memory_search/rebuild/stats/touch, vault_init,
  daily_list_unprocessed, daily_mark_processed, rejected_append, daily_rotate.
  Prompt «sleep». 77/77 cargo test; смоук-сеанс на временном vault — корректен.
  Коммиты: 9492bde (зависимости), 23178b5 (5.2–5.3), 5a9dcea (5.4–5.6),
  a0e0e3e (5.7), ea20111 (5.8); README/память — финальный коммит фазы.
- 2026-12-21 — Zed: context_servers.memcli прописан (target/release/mcli mcp);
  бэкап конфига: .memory/zed-settings.json.bak-20261221. Грабли: sed-паттерн без
  anchor вставил блок в 6 мест — откатано, повтор с `^  "context_servers": {$`,
  проверено diff'ом (файл = бэкап + 10 строк).

## Ключевые решения

- **Имя проекта — memcli**; бинарь — mcli, финально (не переименовывать).
- Markdown — истина; `.memory/index.db` — кэш (topics/storage-principles.md).
- Два vault'а: проектный в git, личный `~/ai-memory/` (topics/two-vaults.md);
  схема сохранена в MCP-мире.
- Сон: консолидация daily в topics/procedures, отбраковка в rejected.md, ничего не удаляем.
- Поиск: RRF k=60; метаданные-скор по типу запроса (topics/search-ranking.md).
- mcli: стабильный Rust, edition 2024; rusqlite (bundled) + clap + serde/serde_json
  (исключение 2026-12-21, только для MCP) (topics/rust-toolchain.md).
- topics/ и procedures/ плоские; заметка >~150 строк — сплит.
- **MCP (topics/mcp-server.md)**: `mcli mcp` stdio; ошибки тулз — результат с
  isError: true; vault — аргумент тулза > $AI_MEMORY_VAULT > ./memory; rebuild
  индексирует только active/daily/topics/procedures (MEMORY/RULES — always-loaded,
  archive — мёртвая память).
- Фаза 4: 4.4/4.5 (эмбеддинги, обучение весов) — отложены.
- Фаза 5.1 (после подтверждения): `mcli serve` Streamable HTTP на 127.0.0.1,
  свой минимальный HTTP, вариант (a) — только эндпоинт, без встроенного UI.

## Открытые вопросы

- Видны ли тулзы memcli модели после перезапуска Zed? Поддерживает ли Zed
  `initialize.instructions` (если нет — протокол добирается описаниями тулз;
  они уже самодостаточны).

## След. шаги

1. Пользователь: перезапустить Zed, проверить тулзы в новой сессии (микрошаг 5.10a).
2. Пуш фазы 5 на GitHub — по команде пользователя.
3. Фаза 5.1 (`mcli serve`, Streamable HTTP) — по отдельной команде.
4. Бэклог: 4.4 эмбеддинги, 4.5 обучение весов.
