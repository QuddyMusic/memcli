---
tags: [sed, json, config, грабли]
importance: 0.6
created: 2026-12-21
last_used: 2026-12-21
access_count: 0
confidence: high
---
# Правки JSON/JSONC-конфигов через sed

- Грабли (реальный кейс 2026-12-21, Zed settings.json): unanchored-паттерн
  `"context_servers": {` матчит и вложенные `"context_servers": {}` — sed-вставка
  продублировалась 6 раз.
- Правило: паттерны якорить по началу строки (`^  "context_servers": {$`) с
  точным учётом отступа.
- Перед правкой важного конфига — бэкап (`cp file file.bak-YYYYMMDD`); после —
  проверка `diff` бэкапа с новой версией (ожидаемый блок), а не «на глаз».
- При откате: восстановить из бэкапа, повторить с исправленным якорем.

Источники: [[daily/2026-12-21]], [[topics/mcp-server]].