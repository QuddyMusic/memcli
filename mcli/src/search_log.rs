//! Лог каждого `mcli search` и `mcli touch` — датасет для обучения весов
//! (фаза 4, сейчас только пишем). По одной строке JSON на событие в
//! `<vault>/.memory/search_log.jsonl`:
//!
//! - search: `{"ts","query","kind","weights":{"meta":{recency,importance,utility},
//!   "set":{fts,meta}},"results":[{"path","score","fts","meta","rank_fts",
//!   "rank_meta"}]}` — полный ранжированный список (не обрезанный --limit);
//! - touch: `{"ts","event":"touch","path"}` — отметка «использовано»; датасет
//!   (4.5) собирается склейкой search- и touch-событий по path.
//!
//! Сериализация ручная: по протоколу зависимостей у mcli больше двух быть не может.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::dates;
use crate::search::SearchOutput;

/// Запись search-события: тип запроса, effective-веса и полный ранжированный
/// список хитов (микрошаг 4.3).
pub fn log_search(
    vault: &Path,
    query: &str,
    out: &SearchOutput,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut line = String::new();
    line.push_str(&format!(
        "{{\"ts\":\"{}\",\"query\":\"{}\",\"kind\":\"{}\",\"weights\":{{\"meta\":{{\"recency\":{},\"importance\":{},\"utility\":{}}},\"set\":{{\"fts\":{},\"meta\":{}}}}},\"results\":[",
        utc_timestamp(),
        json_escape(query),
        out.kind.label(),
        out.meta_w.recency,
        out.meta_w.importance,
        out.meta_w.utility,
        out.set_w.fts,
        out.set_w.meta
    ));
    for (i, h) in out.hits.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        line.push_str(&format!(
            "{{\"path\":\"{}\",\"score\":{:.6},\"fts\":{:.6},\"meta\":{:.6},\"rank_fts\":{},\"rank_meta\":{}}}",
            json_escape(&h.path),
            h.score,
            h.fts_score,
            h.meta_score,
            h.rank_fts,
            h.rank_meta
        ));
    }
    line.push_str("]}\n");
    append_line(vault, &line)
}

/// Отметка «использовано» (микрошаг 4.3): `touch` дописывает событие в тот же
/// лог; датасет обучения весов (4.5) собирается склейкой search и touch по path.
pub fn log_touch(vault: &Path, rel_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let line = format!(
        "{{\"ts\":\"{}\",\"event\":\"touch\",\"path\":\"{}\"}}\n",
        utc_timestamp(),
        json_escape(rel_path)
    );
    append_line(vault, &line)
}

fn append_line(vault: &Path, line: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mem_dir = vault.join(".memory");
    std::fs::create_dir_all(&mem_dir)?;
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(mem_dir.join("search_log.jsonl"))?;
    file.write_all(line.as_bytes()).map_err(Into::into)
}

/// ISO-8601 UTC: `YYYY-MM-DDTHH:MM:SSZ` (без внешних крейтов).
fn utc_timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        dates::format_ymd(days),
        rem / 3600,
        (rem % 3600) / 60,
        (rem % 3600) % 60
    )
}

/// Минимальное JSON-экранирование строк.
fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::QueryKind;
    use crate::search::{SearchHit, SearchOutput};

    fn test_hit(path: &str) -> SearchHit {
        SearchHit {
            path: path.to_string(),
            score: 0.032812,
            title: "T".to_string(),
            context: "к".to_string(),
            rank_fts: 1,
            rank_meta: 2,
            fts_score: -1.5,
            meta_score: 0.4,
        }
    }

    fn test_output(kind: QueryKind, hits: Vec<SearchHit>) -> SearchOutput {
        SearchOutput {
            kind,
            meta_w: kind.meta_weights(),
            set_w: kind.set_weights(),
            hits,
        }
    }

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("mcli-log-test-{}-{}", std::process::id(), tag));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn escapes_special_chars() {
        assert_eq!(json_escape("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
        assert_eq!(json_escape("просто"), "просто");
    }

    #[test]
    fn logs_one_json_line() {
        let dir = temp_dir("search");
        let out = test_output(QueryKind::Neutral, vec![test_hit("topics/x\"y.md")]);
        log_search(&dir, "запрос \"кавычки\"", &out).unwrap();
        let content = std::fs::read_to_string(dir.join(".memory/search_log.jsonl")).unwrap();
        assert!(content.starts_with("{\"ts\":\""));
        assert!(content.contains("\"query\":\"запрос \\\"кавычки\\\"\""));
        assert!(content.contains("\"kind\":\"neutral\""));
        assert!(content.contains(
            "\"weights\":{\"meta\":{\"recency\":0.5,\"importance\":0.3,\"utility\":0.2},\"set\":{\"fts\":1,\"meta\":1}}"
        ));
        assert!(content.contains("\"path\":\"topics/x\\\"y.md\""));
        assert!(content.contains("\"score\":0.032812,\"fts\":-1.500000,\"meta\":0.400000"));
        assert!(content.contains("\"rank_fts\":1,\"rank_meta\":2"));
        assert!(content.ends_with("]}\n"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn logs_kind_and_weights_per_query() {
        let dir = temp_dir("kind");
        let out = test_output(QueryKind::Decision, vec![test_hit("topics/d.md")]);
        log_search(&dir, "что решали", &out).unwrap();
        let content = std::fs::read_to_string(dir.join(".memory/search_log.jsonl")).unwrap();
        assert!(content.contains("\"kind\":\"decision\""));
        assert!(content.contains("\"recency\":0.7"));
        assert!(content.contains("\"set\":{\"fts\":1,\"meta\":1.2}"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn logs_touch_event() {
        let dir = temp_dir("touch");
        log_touch(&dir, "topics/x.md").unwrap();
        let content = std::fs::read_to_string(dir.join(".memory/search_log.jsonl")).unwrap();
        assert!(content.starts_with("{\"ts\":\""));
        assert!(content.contains("\"event\":\"touch\""));
        assert!(content.contains("\"path\":\"topics/x.md\""));
        assert!(content.ends_with("}\n"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
