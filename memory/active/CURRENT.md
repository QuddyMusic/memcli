# CURRENT.md — рабочая память

> Перезаписывается ЦЕЛИКОМ в конце каждого этапа. Актуальное состояние, не патчи.

## Текущая задача

Проект **memcli** (бинарь **mcli**) — система памяти агента для длинных проектов.

**Фазы 5 и 5.1 завершены (2026-12-21)**: MCP-сервер `mcli mcp` (stdio) проверен
живьём через Zed — тулзы видны модели, все прогнаны (включая негативные тесты);
`mcli serve` (Streamable HTTP на loopback) реализован, протестирован (85/85
cargo test + curl-смоук). Активной задачи нет.

GitHub: `git@github.com:QuddyMusic/memcli.git` (sha256). Коммиты фаз 5/5.1
(9492bde…1504f2e + финальный) — **не запушены** (ожидает команды пользователя).

## Состояние

- 2026-12-13/14 — фазы 1–4 (активный объём): vault, сон (/sleep — skill Zed),
  mcli (rebuild/search/touch/stats, RRF, search_log, context-conditioning, дедуп,
  датасет, UTC-фикс); пуш на GitHub (вариант B, sha256, HEAD-коммит кода 48b8f2a).
- 2026-12-21 — фаза 5 реализована: `mcli mcp` — JSON-RPC 2.0 stdio; тулзы
  memory_search/rebuild/stats/touch, vault_init, daily_list_unprocessed,
  daily_mark_processed, rejected_append, daily_rotate; prompt «sleep»
  (mcli/src/mcp/: rpc, server, tools, vault, sleep, prompts). Коммиты 9492bde,
  23178b5, 5a9dcea, 6f62231, a0e0e3e, ea20111, 1504f2e.
- 2026-12-21 — Zed: context_servers.memcli прописан (target/release/mcli mcp);
  пользователь перезапустил Zed — **тулзы видны модели (5.10a закрыта)**, живой
  прогон всех тулз через MCP выполнен, запись — только на временном vault'е,
  реальный не тронут (кроме touch mcp-server.md и search-логов).
- 2026-12-21 — **фаза 5.1 реализована**: `mcli serve --addr 127.0.0.1:8765` —
  Streamable HTTP MCP (mcli/src/mcp/http.rs): свой HTTP/1.1 на std::net (zero-deps
  сверх serde_json), сессии Mcp-Session-Id, initialize→200+сессия, уведомления→202,
  GET→405, DELETE→завершение, OPTIONS→CORS preflight, batch→400, Host-проверка
  (DNS rebinding), bind только loopback. Диспетчеризация — через тот же handle_line.
  85/85 cargo test (8 HTTP-тестов); curl-смоук живьём successful.
- 2026-12-21 — .agents/skills/sleep/SKILL.md переведён на MCP-тулзы как основной
  путь (CLI — фолбэк). Коммит 829dda1.

## Ключевые решения

- **Имя проекта — memcli**; бинарь — mcli, финально (не переименовывать).
- Markdown — истина; `.memory/index.db` — кэш (topics/storage-principles.md).
- Два vault'а: проектный в git, личный `~/ai-memory/` (topics/two-vaults.md).
- Сон: консолидация daily в topics/procedures, отбраковка в rejected.md, ничего не удаляем.
- Поиск: RRF k=60; метаданные-скор по типу запроса (topics/search-ranking.md).
- mcli: стабильный Rust, edition 2024; rusqlite (bundled) + clap + serde/serde_json
  (исключение 2026-12-21, только для MCP) (topics/rust-toolchain.md).
- topics/ и procedures/ плоские; заметка >~150 строк — сплит.
- **MCP (topics/mcp-server.md)**: два транспорта — stdio (`mcli mcp`) и Streamable
  HTTP (`mcli serve`); ядро диспетчеризации одно (handle_line); ошибки тулз —
  результат с isError: true; rebuild индексирует только active/daily/topics/procedures.
- **Приватность**: память per-device; HTTP-bind только loopback; CORS `*` —
  осознанный компромисс браузерного доступа (как у llama.cpp), зафиксирован в README.
- Фаза 4: 4.4/4.5 (эмбеддинги, обучение весов) — отложены.

## Открытые вопросы

- Подхватывает ли Zed `initialize.instructions` в сессиях (тулзы работают —
  подтверждено; инструкции — под вопросом, не критично: описания тулз самодостаточны).

## След. шаги

1. Пуш фаз 5/5.1 на GitHub (HEAD 829dda1) — по команде пользователя.
2. Бэклог (не прыгать без добро): 4.4 эмбеддинги, 4.5 обучение весов; консолидация
   daily/2026-12-21 через /sleep (накопилось много записей) — по команде.
