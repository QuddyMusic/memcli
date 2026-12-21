---
tags: [mcp, phase5, mcli]
importance: 0.8
created: 2026-12-21
last_used: 2026-12-21
access_count: 4
confidence: high
---

# MCP-сервер memcli (`mcli mcp`)

Мотив (решение пользователя 2026-12-21, daily/2026-12-21): система работает только
когда модель реально использует её, а она забывает протокол. MCP даёт тулзы модели
постоянно в контексте; протокол приезжает через `initialize.instructions` —
AGENTS.md в каждом проекте больше не нужен.

## Состав (фаза 5, реализовано)

- Транспорт: JSON-RPC 2.0 по stdio (newline-delimited), `mcli mcp` — подкоманда бинаря.
- Тулзы: `memory_search`, `memory_rebuild`, `memory_stats`, `memory_touch`,
  `vault_init` (идемпотентное создание структуры vault'а, `personal: true` → ~/ai-memory),
  хелперы сна: `daily_list_unprocessed`, `daily_mark_processed`, `rejected_append`,
  `daily_rotate`.
- Prompt `sleep`: инструкции консолидации (адаптация .agents/skills/sleep/SKILL.md);
  сам сон — LLM-процесс, его шаги — детерминированные тулзы.
- Vault: аргумент `vault` у каждого тулза → иначе `$AI_MEMORY_VAULT` → `./memory`.
- Ошибки тулз — результат с `isError: true` (правило MCP), не JSON-RPC error.
- rebuild индексирует только active/daily/topics/procedures — MEMORY.md, RULES.md и
  archive/ в индекс не попадают (by design; замечено на смоук-сеансе 2026-12-21).
- Код: mcli/src/mcp/{rpc,server,tools,vault,sleep,prompts}.rs; 77/77 cargo test.

## Решения

- Зависимости: serde + serde_json — исключение из правила «только rusqlite+clap»
  (добро пользователя, вариант (a)).
- Сон = MCP prompt + хелпер-тулзы (не один тулз).
- Двухуровневая схема vault'ов сохранена (проектный + личный).
- Клиент-независимость: сервер пригоден для Zed/opencode/Claude Code и прочих.
- Приватность: память per-device (vault локален, наружу только явный git push).

## Связи

- [[storage-principles]], [[two-vaults]], [[search-ranking]], [[zed-skills]].
- Регистрация в Zed: `~/.config/zed/settings.json`, context_servers.memcli →
  `target/release/mcli mcp` (бэкап: .memory/zed-settings.json.bak-20261221).

## Фаза 5.1 — `mcli serve` (реализовано 2026-12-21)

- Streamable HTTP MCP на loopback (`mcli/src/mcp/http.rs`): свой минимальный
  HTTP/1.1 на std::net, zero-deps сверх serde_json; вариант (a) — эндпоинт без UI.
- POST /mcp → JSON-RPC через тот же `handle_line` (stdio-ядро не задвоено);
  initialize выдаёт `Mcp-Session-Id`; уведомления — 202; GET — 405; DELETE —
  завершение сессии; OPTIONS — CORS preflight; batch — 400.
- Приватность: bind только loopback; проверка Host (DNS rebinding); компромисс —
  CORS `*` (интринсивно браузерного доступа, как у llama.cpp).
- `--addr` по умолчанию `127.0.0.1:8765`. 85/85 cargo test; curl-смоук живьём.

## Бэклог

- Проверить, подхватывает ли Zed `initialize.instructions` (тулзы работают —
  проверено живьём 2026-12-21; инструкции в сессиях не подтверждены).
