//! Пересборка `.memory/index.db` с нуля из markdown vault'а.
//! Индексируются active/, daily/, topics/, procedures/; `_TEMPLATE.md` и
//! `archive/` пропускаются (архив — мёртвая память, в поиск попадать не должен).

use crate::dates;
use crate::frontmatter::parse_note;
use rusqlite::{Connection, params};
use std::fs;
use std::path::Path;

const INDEX_DIRS: [&str; 4] = ["active", "daily", "topics", "procedures"];

pub fn rebuild(vault: &Path) -> Result<usize, Box<dyn std::error::Error>> {
    let mem_dir = vault.join(".memory");
    fs::create_dir_all(&mem_dir)?;
    let db_path = mem_dir.join("index.db");
    let conn = Connection::open(&db_path)?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         DROP TABLE IF EXISTS notes;
         DROP TABLE IF EXISTS notes_fts;
         DROP TABLE IF EXISTS meta;
         CREATE TABLE notes(
             path TEXT PRIMARY KEY,
             title TEXT NOT NULL DEFAULT '',
             tags TEXT NOT NULL DEFAULT '',
             importance REAL NOT NULL DEFAULT 0.5,
             created TEXT,
             last_used TEXT,
             access_count INTEGER NOT NULL DEFAULT 0,
             confidence TEXT,
             body TEXT NOT NULL DEFAULT ''
         );
         CREATE VIRTUAL TABLE notes_fts USING fts5(title, tags, body);
         CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);",
    )?;

    let mut count = 0usize;
    for dir in INDEX_DIRS {
        let dir_path = vault.join(dir);
        if !dir_path.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir_path)? {
            let entry = entry?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.extension().and_then(|e| e.to_str()) != Some("md")
                || name == "_TEMPLATE.md"
                || name.starts_with('.')
            {
                continue;
            }
            let content = fs::read_to_string(&path)?;
            let note = parse_note(&content);
            let rel = path
                .strip_prefix(vault)?
                .to_string_lossy()
                .replace('\\', "/");
            let title = extract_title(&note.body, &name);
            let tags = note.frontmatter.get_list("tags").join(", ");
            let fm = &note.frontmatter;
            conn.execute(
                "INSERT INTO notes(path, title, tags, importance, created, last_used, access_count, confidence, body)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    rel,
                    title,
                    tags,
                    fm.get_f64("importance").unwrap_or(0.5),
                    fm.get("created"),
                    fm.get("last_used"),
                    fm.get_i64("access_count").unwrap_or(0),
                    fm.get("confidence"),
                    note.body,
                ],
            )?;
            let rowid = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO notes_fts(rowid, title, tags, body) VALUES (?1, ?2, ?3, ?4)",
                params![rowid, title, tags, note.body],
            )?;
            count += 1;
        }
    }

    conn.execute(
        "INSERT OR REPLACE INTO meta(key, value) VALUES ('built_at_days', ?1)",
        params![dates::today_days()],
    )?;
    Ok(count)
}

/// Заголовок заметки: первый H1 в теле, иначе имя файла без расширения.
fn extract_title(body: &str, file_name: &str) -> String {
    body.lines()
        .find_map(|l| l.strip_prefix("# "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| file_name.trim_end_matches(".md").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_from_h1() {
        assert_eq!(extract_title("# Принципы хранилища\n\ntекст", "file.md"), "Принципы хранилища");
    }

    #[test]
    fn title_fallback_to_filename() {
        assert_eq!(extract_title("## H2 only\nтекст", "2026-12-13.md"), "2026-12-13");
    }
}
