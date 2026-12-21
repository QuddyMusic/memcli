//! `mcli stats` — число заметок в индексе и дата его сборки.
//! stats_data — данные для других потребителей (MCP-тулз); stats — печать в stdout.

use crate::dates;
use rusqlite::Connection;
use std::path::Path;

pub struct StatsData {
    pub count: i64,
    /// Дата сборки индекса в формате YYYY-MM-DD (или «неизвестно»).
    pub built: String,
}

pub fn stats_data(vault: &Path) -> Result<StatsData, Box<dyn std::error::Error>> {
    let db_path = vault.join(".memory").join("index.db");
    if !db_path.is_file() {
        return Err(format!(
            "индекс не найден ({}) — выполните `mcli rebuild`",
            db_path.display()
        )
        .into());
    }
    let conn = Connection::open(&db_path)?;
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM notes", [], |r| r.get(0))?;
    let built: Option<String> = conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'built_at_days'",
            [],
            |r| r.get(0),
        )
        .ok();
    let built_str = built
        .as_deref()
        .and_then(|s| s.parse::<i64>().ok())
        .map(dates::format_ymd)
        .unwrap_or_else(|| "неизвестно".to_string());
    Ok(StatsData {
        count,
        built: built_str,
    })
}

pub fn stats(vault: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let data = stats_data(vault)?;
    println!("Vault: {}", vault.display());
    println!("Заметок в индексе: {}", data.count);
    println!("Индекс собран: {}", data.built);
    Ok(())
}
