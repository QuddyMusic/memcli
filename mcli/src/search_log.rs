//! Лог каждого `mcli search` — датасет для обучения весов (фаза 4, сейчас
//! только пишем). Одна строка JSON на запрос:
//! `{ts, query, results:[{path, score, rank_fts, rank_meta}]}` в
//! `<vault>/.memory/search_log.jsonl`. Сериализация ручная: по протоколу
//! зависимостей у mcli больше двух быть не может.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::dates;
use crate::search::SearchHit;

/// Дописывает одну запись поиска; ошибки не должны ломать поиск —
/// вызывающий код выводит предупреждение.
pub fn log_search(
    vault: &Path,
    query: &str,
    hits: &[SearchHit],
) -> Result<(), Box<dyn std::error::Error>> {
    let mem_dir = vault.join(".memory");
    std::fs::create_dir_all(&mem_dir)?;
    let path = mem_dir.join("search_log.jsonl");

    let mut line = String::new();
    line.push_str(&format!(
        "{{\"ts\":\"{}\",\"query\":\"{}\",\"results\":[",
        utc_timestamp(),
        json_escape(query)
    ));
    for (i, h) in hits.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        line.push_str(&format!(
            "{{\"path\":\"{}\",\"score\":{:.6},\"rank_fts\":{},\"rank_meta\":{}}}",
            json_escape(&h.path),
            h.score,
            h.rank_fts,
            h.rank_meta
        ));
    }
    line.push_str("]}\n");

    let mut file = OpenOptions::new().append(true).create(true).open(&path)?;
    file.write_all(line.as_bytes())?;
    Ok(())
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
        rem % 60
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
    use crate::search::SearchHit;

    #[test]
    fn escapes_special_chars() {
        assert_eq!(json_escape("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
        assert_eq!(json_escape("просто"), "просто");
    }

    #[test]
    fn logs_one_json_line() {
        let dir = std::env::temp_dir().join(format!("mcli-log-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let hits = vec![SearchHit {
            path: "topics/x\"y.md".to_string(),
            score: 0.032812,
            title: "Т".to_string(),
            context: "к".to_string(),
            rank_fts: 1,
            rank_meta: 2,
        }];
        log_search(&dir, "запрос \"кавычки\"", &hits).unwrap();
        let content = std::fs::read_to_string(dir.join(".memory/search_log.jsonl")).unwrap();
        assert!(content.starts_with("{\"ts\":\""));
        assert!(content.contains("\"query\":\"запрос \\\"кавычки\\\"\""));
        assert!(content.contains("\"path\":\"topics/x\\\"y.md\""));
        assert!(content.contains("\"rank_fts\":1,\"rank_meta\":2"));
        assert!(content.ends_with("]}\n"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
