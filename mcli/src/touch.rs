//! `mcli touch <path>` — пометка заметки использованной.
//! Markdown — источник истины: сперва обновляется frontmatter файла
//! (access_count += 1, last_used = сегодня), затем синхронизируется строка в БД.

use crate::dates;
use crate::frontmatter;
use rusqlite::{Connection, params};
use std::fs;
use std::path::Path;

/// Итог пометки «использовано» — для печати в CLI и ответа MCP-тулза.
pub struct TouchResult {
    /// Относительный путь заметки внутри vault'а.
    pub rel: String,
    pub access_count: i64,
    pub last_used: String,
}

pub fn touch(vault: &Path, given: &Path) -> Result<TouchResult, Box<dyn std::error::Error>> {
    // Резолвим путь: как дан (относительно cwd), иначе относительно vault'а.
    let resolved = if given.exists() {
        given.to_path_buf()
    } else {
        let joined = vault.join(given);
        if joined.exists() {
            joined
        } else {
            return Err(format!(
                "файл не найден: {} (проверен также {})",
                given.display(),
                vault.display()
            )
            .into());
        }
    };

    let vault_abs = fs::canonicalize(vault)?;
    let file_abs = fs::canonicalize(&resolved)?;
    let rel = file_abs
        .strip_prefix(&vault_abs)
        .map_err(|_| format!("заметка вне vault'а: {}", file_abs.display()))?;
    let rel_str = rel.to_string_lossy().replace('\\', "/");
    let today = dates::format_ymd(dates::today_days());

    // 1. Файл (источник истины).
    let content = fs::read_to_string(&file_abs)?;
    let note = frontmatter::parse_note(&content);
    let new_access = note.frontmatter.get_i64("access_count").unwrap_or(0) + 1;
    let updated = frontmatter::set_fields(
        &content,
        &[
            ("access_count".to_string(), new_access.to_string()),
            ("last_used".to_string(), today.clone()),
        ],
    );
    fs::write(&file_abs, updated)?;

    // 2. Индекс (производный) — синхронизируем, если он существует.
    let db_path = vault.join(".memory").join("index.db");
    if db_path.is_file() {
        let conn = Connection::open(&db_path)?;
        let changed = conn.execute(
            "UPDATE notes SET access_count = ?1, last_used = ?2 WHERE path = ?3",
            params![new_access, today, rel_str],
        )?;
        if changed == 0 {
            eprintln!(
                "Предупреждение: заметки {} нет в индексе — выполните `mcli rebuild`",
                rel_str
            );
        }
    }

    // 3. Датасет (4.3): событие «использовано» в search_log.jsonl — склейка
    // с search-событиями даёт датасет обучения весов (4.5).
    if let Err(e) = crate::search_log::log_touch(vault, &rel_str) {
        eprintln!("Предупреждение: не удалось записать touch в search_log: {e}");
    }

    Ok(TouchResult {
        rel: rel_str,
        access_count: new_access,
        last_used: today,
    })
}
