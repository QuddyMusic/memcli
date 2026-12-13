---
tags: [yaml, frontmatter, грабли]
importance: 0.6
created: 2026-12-13
last_used: 2026-12-13
access_count: 0
confidence: high
---
# YAML-frontmatter: кавычки и спецсимволы

- Грабли (реальный кейс 2026-12-13): закрывающая `»` (U+00BB) в нецитированной
  YAML-строке была записана как ASCII `"` — это обрывало строку `description`
  посередине и ломало frontmatter скилла («Invalid YAML frontmatter», skill не
  подгружался).
- Правило: значения frontmatter, содержащие `: `, кавычки (`"`, `«»`) или иные
  спецсимволы, — всегда брать в двойные кавычки.
- Проверка после правки frontmatter: распарсить YAML (PyYAML или `mcli`) до
  коммита, а не по факту ошибки в рантайме.

Источники: [[daily/2026-12-13]], [[topics/zed-skills]].
