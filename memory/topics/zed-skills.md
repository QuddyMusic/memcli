---
tags: [zed, skills, рабочий-процесс]
importance: 0.7
created: 2026-12-13
last_used: 2026-12-13
access_count: 1
confidence: high
---
# Zed skills — нативные слэш-команды

- В Zed skills — единственный нативный механизм слэш-команд; каталога
  `.zed/commands/` как фичи Zed не существует (проверено по docs/ai/skills.md).
- Вызов: `/` в message editor → выбрать skill по имени; альтернатива — @-mention
  `@skill`. Оба способа добавляют инструкции скилла в контекст.
- Формат: папка с `SKILL.md` — YAML-frontmatter (`name`, `description`, опц.
  `disable-model-invocation`) + тело-инструкции.
- Расположение: project-local — `.agents/skills/<name>/` в проекте; глобальный —
  `~/.agents/skills/<name>/`. Project-local подхватывается только из
  доверенных (trusted) worktree.
- `description` со спецсимволами (`:`, кавычки) — всегда в двойных кавычках:
  см. [[procedures/yaml-frontmatter]].
- Пример: `/sleep` — консолидация памяти (`.agents/skills/sleep/SKILL.md`).

Источники: [[daily/2026-12-13]].
