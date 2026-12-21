//! vault_init — идемпотентное создание структуры vault'а памяти.
//! Создаются только отсутствующие файлы/каталоги; существующие не трогаются
//! (markdown — источник истины, чужую историю не перезаписываем).

use std::fs;
use std::path::Path;

pub struct InitReport {
    /// Созданные пути (относительно vault'а; каталоги — с кончающим '/').
    pub created: Vec<String>,
    /// Уже существовавшие пути.
    pub existed: Vec<String>,
}

const MEMORY_TEMPLATE: &str = r#"# MEMORY.md — always-loaded индекс

> Читать в начале сессии и ОБЯЗАТЕЛЬНО после compact (вместе с active/CURRENT.md).
> Протокол: [[RULES]]. Рабочее состояние: [[active/CURRENT]].
> Держать 50–100 строк и актуальность: новые темы — сюда вики-ссылкой, устаревшие — в archive/.

## О проекте

(Заполнить: что за проект, ключевые механизмы, два ли vault'а используются.)

## Карта тем

### Протокол и состояние

- [[RULES]] — протокол памяти агента.
- [[active/CURRENT]] — рабочая память: текущее состояние, решения, след. шаги.

### Семантическая память (создаётся сном)

(Пусто — заметки topics/ и procedures/ появляются при консолидации daily.)

## Состояние проекта

(Актуальное состояние — обновлять по мере выполнения задач.)

## Сущности

(Ключевые люди/сервисы/объекты — по строке на сущность.)
"#;

const RULES_TEMPLATE: &str = r#"# RULES.md — протокол памяти агента

## Чтение

- В начале сессии и ОБЯЗАТЕЛЬНО после compact: прочитать MEMORY.md и
  active/CURRENT.md обоих vault'ов (проектный — если есть; личный ~/ai-memory/).
- Поиск по памяти — через инструмент memory_search (или `mcli search`,
  кросс-vault: `--all`). Не grep-ить vault'ы вручную.
- Читать только результаты поиска и заметки, на которые они указывают
  (плюс wiki-links уже открытой заметки); каталоги vault'ов целиком не читать.
- Заметка, переросшая ~150 строк, — сплит на несколько со wiki-links
  (это делает сон при консолидации).
- Использованная заметка — memory_touch (или `mcli touch <path>`).

## Запись

- В конце каждого этапа задачи: перезаписать active/CURRENT.md ЦЕЛИКОМ
  (актуальное состояние, не патчами).
- В течение работы:
  - наблюдения — в daily-заметку за сегодня (`daily/YYYY-MM-DD.md`; создать из
    `daily/_TEMPLATE.md`, если нет);
  - устойчивое и проектное — в `topics/` или `procedures/` (из `_TEMPLATE.md`),
    с wiki-links на источники, без дублирования текста;
  - глобальное (предпочтения пользователя, переиспользуемые паттерны, общие
    сущности) — в личный vault `~/ai-memory/`.
- После любых изменений в `memory/` — memory_rebuild (или `mcli rebuild`).

## Хранение

- Markdown — источник истины. `.memory/index.db` — кэш: его удаление не должно
  ничего ломать, rebuild восстанавливает из markdown.
- Каждый поиск дописывает запрос и результаты в `.memory/search_log.jsonl`
  (датасет для будущего обучения весов).
- Ничего не удалять физически. Мёртвое — в `archive/` с пометкой причины.
- Сон логирует отбраковку в `archive/rejected.md` (пункт + причина + дата).

## Сон (консолидация)

- Консолидация daily-заметок с `sleep_processed: false` в семантическую память
  (topics/procedures) — LLM-процесс (prompt «sleep» / skill /sleep); его
  детерминированные шаги — тулзы daily_list_unprocessed, daily_mark_processed,
  rejected_append, daily_rotate.
- Критерии отбраковки: дублирует topics/procedures; чистый лог действий без
  вывода; устаревшее против более свежего; тривиальное. Всё отброшенное —
  в `archive/rejected.md`.
- Daily старше 30 дней с `sleep_processed: true` — в `archive/`.
- Обработанные daily помечаются `sleep_processed: true`.

## Связи

- Интра-vault: wiki-links `[[topics/x]]`, `[[procedures/y]]`.
- Меж-vault: текстовые упоминания `~/ai-memory/topics/x.md`. Cross-vault
  wiki-links НЕ использовать.
- Не плодить новых тем, если тема уже покрыта существующей заметкой — обновлять её.
"#;

const CURRENT_TEMPLATE: &str = r#"# CURRENT.md — рабочая память

> Перезаписывается ЦЕЛИКОМ в конце каждого этапа. Актуальное состояние, не патчи.

## Текущая задача

(Vault инициализирован; задача ещё не поставлена.)

## Состояние

- (дата) — vault создан (vault_init).

## Ключевые решения

(пока нет)

## Открытые вопросы

(нет)

## След. шаги

1. (Определить первую задачу.)
"#;

const DAILY_TEMPLATE: &str = r#"---
created: YYYY-MM-DD
sleep_processed: false
---
## События и наблюдения
- [теги: ...] пункт

## Решения
- ...

## Открытые вопросы
- [ ] ...
"#;

pub(crate) const REJECTED_TEMPLATE: &str = r#"# Отбраковка сна

Формат: пункт — причина — дата отбраковки. Записи только добавлять; существующие не удалять.
"#;

/// Идемпотентная инициализация структуры vault'а.
pub fn init(vault: &Path) -> Result<InitReport, String> {
    let mut created = Vec::new();
    let mut existed = Vec::new();

    for (rel, dir) in [
        ("", ""),
        ("active", "active"),
        ("daily", "daily"),
        ("topics", "topics"),
        ("procedures", "procedures"),
        ("archive", "archive"),
    ] {
        let path = vault.join(dir);
        let label = if rel.is_empty() {
            vault.display().to_string()
        } else {
            format!("{rel}/")
        };
        if path.is_dir() {
            existed.push(label);
        } else {
            fs::create_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            created.push(label);
        }
    }

    for (rel, content) in [
        ("MEMORY.md", MEMORY_TEMPLATE),
        ("RULES.md", RULES_TEMPLATE),
        ("active/CURRENT.md", CURRENT_TEMPLATE),
        ("daily/_TEMPLATE.md", DAILY_TEMPLATE),
        ("archive/rejected.md", REJECTED_TEMPLATE),
    ] {
        let path = vault.join(rel);
        if path.exists() {
            existed.push(rel.to_string());
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))?;
            created.push(rel.to_string());
        }
    }

    Ok(InitReport { created, existed })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_vault() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "mcli-vault-init-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn creates_full_structure() {
        let dir = temp_vault();
        let report = init(&dir).unwrap();
        for expected in [
            "MEMORY.md",
            "RULES.md",
            "active/CURRENT.md",
            "daily/_TEMPLATE.md",
            "archive/rejected.md",
        ] {
            assert!(dir.join(expected).is_file(), "нет файла {expected}");
            assert!(report.created.contains(&expected.to_string()));
        }
        for d in ["active", "daily", "topics", "procedures", "archive"] {
            assert!(dir.join(d).is_dir(), "нет каталога {d}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn idempotent_second_run_changes_nothing() {
        let dir = temp_vault();
        init(&dir).unwrap();
        let report = init(&dir).unwrap();
        assert!(report.created.is_empty(), "второй прогон ничего не создаёт");
        assert!(!report.existed.is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn existing_file_not_overwritten() {
        let dir = temp_vault();
        fs::write(dir.join("MEMORY.md"), "МОЯ РУКОПИСНАЯ ИСТОРИЯ").unwrap();
        init(&dir).unwrap();
        let content = fs::read_to_string(dir.join("MEMORY.md")).unwrap();
        assert_eq!(content, "МОЯ РУКОПИСНАЯ ИСТОРИЯ");
        fs::remove_dir_all(&dir).unwrap();
    }
}
