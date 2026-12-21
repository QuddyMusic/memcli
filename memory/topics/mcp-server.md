---
tags: [mcp, phase5, mcli]
importance: 0.8
created: 2026-12-21
last_used: 2026-12-21
access_count: 1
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

## Бэклог

- Фаза 5.1: `mcli serve` — Streamable HTTP MCP на 127.0.0.1 (свой минимальный HTTP,
  zero-deps сверх serde_json); для браузерных клиентов — только эндпоинт, без UI (вариант (a)).
- Проверить поддержку `initialize.instructions` в Zed после перезапуска.
