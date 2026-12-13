//! Гибридный поиск. Набор A — FTS5-поиск, ранжируется bm25(); набор B — те же
//! записи, ранжируются метаданным скором. Fusion — Reciprocal Rank Fusion
//! (RRF, k=60; запись, отсутствующая в одном наборе, получает 0 за него).
//!
//! `--all` ищет в проектом и личном (`~/ai-memory`) vault'ах с общим fusion;
//! при явном заданном `--vault` проектного кандидаты личного получают множитель
//! 0.9 к fusion-скору — задел под context-conditioning (фаза 4).

use crate::dates;
use crate::meta_score;
use rusqlite::{Connection, params};
use std::path::Path;

/// Константа RRF (стандартная эвристика, захардкожена по протоколу).
pub const RRF_K: f64 = 60.0;

/// Сколько кандидатов берём из набора A каждого vault'а.
const CANDIDATE_K: i64 = 100;

pub struct SearchHit {
    pub path: String,
    pub score: f64,
    pub title: String,
    pub context: String,
    pub rank_fts: usize,
    pub rank_meta: usize,
}

struct Candidate {
    path: String,
    title: String,
    body: String,
    importance: f64,
    last_used: Option<String>,
    created: Option<String>,
    access_count: i64,
    fts_score: f64,
    max_access: i64,
    multiplier: f64,
}

/// Пользовательский запрос → FTS5 MATCH: каждый токен в кавычках (OR-склейка),
/// внутренние кавычки удваиваются — защита от спецсимволов синтаксиса MATCH.
pub fn build_match_expr(query: &str) -> Result<String, String> {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
        .collect();
    if tokens.is_empty() {
        return Err("пустой запрос".to_string());
    }
    Ok(tokens.join(" OR "))
}

/// RRF: score = 1/(k+rank_a) + 1/(k+rank_b); отсутствующий набор даёт 0.
pub fn rrf_score(rank_a: Option<usize>, rank_b: Option<usize>) -> f64 {
    let mut s = 0.0;
    if let Some(r) = rank_a {
        s += 1.0 / (RRF_K + r as f64);
    }
    if let Some(r) = rank_b {
        s += 1.0 / (RRF_K + r as f64);
    }
    s
}

/// Дней с момента использования (last_used, иначе created).
/// Нет дат — бесконечность (recency → 0).
fn days_since_note(last_used: &Option<String>, created: &Option<String>, today: i64) -> f64 {
    let s = last_used.as_deref().or(created.as_deref());
    match s.and_then(dates::parse_ymd) {
        Some(d) => (today - d).max(0) as f64,
        None => f64::INFINITY,
    }
}

/// 2 строки контекста: линия с первым вхождением токена запроса, иначе
/// первые непустые строки тела (заголовки пропускаются).
fn context_snippet(body: &str, tokens: &[String]) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let mut start = None;
    'outer: for (i, line) in lines.iter().enumerate() {
        let ll = line.to_lowercase();
        if ll.starts_with('#') || ll.trim().is_empty() {
            continue;
        }
        for t in tokens {
            if ll.contains(&t.to_lowercase()) {
                start = Some(i);
                break 'outer;
            }
        }
    }
    let start = start.unwrap_or(0);
    let mut out: Vec<&str> = Vec::new();
    for line in lines.into_iter().skip(start) {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        out.push(line.trim());
        if out.len() == 2 {
            break;
        }
    }
    out.join(" / ")
}

fn fetch_candidates(
    vault: &Path,
    match_expr: &str,
    topic: Option<&str>,
    multiplier: f64,
    path_prefix: &str,
) -> Result<Vec<Candidate>, Box<dyn std::error::Error>> {
    let db_path = vault.join(".memory").join("index.db");
    if !db_path.is_file() {
        return Ok(Vec::new());
    }
    let conn = Connection::open(&db_path)?;
    let max_access: i64 = conn.query_row(
        "SELECT COALESCE(MAX(access_count), 0) FROM notes",
        [],
        |r| r.get(0),
    )?;
    let topic_pat = topic
        .map(|t| format!("{}%", t.trim_end_matches('/')))
        .unwrap_or_else(|| "%".to_string());
    let sql = "SELECT n.path, n.title, n.body, n.importance, n.last_used, n.created, n.access_count, bm25(notes_fts) AS fts
               FROM notes_fts JOIN notes n ON n.rowid = notes_fts.rowid
               WHERE notes_fts MATCH ?1 AND n.path LIKE ?2
               ORDER BY fts LIMIT ?3";
    let mut stmt = conn.prepare(sql)?;
    let out = stmt
        .query_map(params![match_expr, topic_pat, CANDIDATE_K], |r| {
            Ok(Candidate {
                path: format!("{}{}", path_prefix, r.get::<_, String>(0)?),
                title: r.get::<_, String>(1)?,
                body: r.get::<_, String>(2)?,
                importance: r.get::<_, f64>(3)?,
                last_used: r.get::<_, Option<String>>(4)?,
                created: r.get::<_, Option<String>>(5)?,
                access_count: r.get::<_, i64>(6)?,
                fts_score: r.get::<_, f64>(7)?,
                max_access,
                multiplier,
            })
        })?
        .collect::<Result<Vec<_>, rusqlite::Error>>()?;
    Ok(out)
}

pub fn search(
    vault: &Path,
    vault_explicit: bool,
    query: &str,
    limit: usize,
    topic: Option<&str>,
    all: bool,
) -> Result<Vec<SearchHit>, Box<dyn std::error::Error>> {
    let match_expr =
        build_match_expr(query).map_err(|e| format!("{e} (переформулируйте запрос)"))?;
    let tokens: Vec<String> = query.split_whitespace().map(String::from).collect();

    let mut candidates = fetch_candidates(vault, &match_expr, topic, 1.0, "")?;
    if all {
        if let Some(home) = std::env::var_os("HOME") {
            let personal = std::path::PathBuf::from(home).join("ai-memory");
            if personal.is_dir() {
                let mult = if vault_explicit { 0.9 } else { 1.0 };
                candidates.extend(fetch_candidates(
                    &personal,
                    &match_expr,
                    topic,
                    mult,
                    "~/ai-memory/",
                )?);
            }
        }
    }

    let today = dates::today_days();
    // Глобальный ранг A: bm25 по возрастанию (чем больше отрицателен, тем лучше).
    let mut by_fts: Vec<usize> = (0..candidates.len()).collect();
    by_fts.sort_by(|&a, &b| {
        candidates[a]
            .fts_score
            .partial_cmp(&candidates[b].fts_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut rank_a = vec![0usize; candidates.len()];
    for (rank, idx) in by_fts.iter().enumerate() {
        rank_a[*idx] = rank + 1;
    }
    // Глобальный ранг B: метаданные-скор по убыванию.
    let mut metas: Vec<(usize, f64)> = candidates
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let m = meta_score::meta_score(
                c.importance,
                days_since_note(&c.last_used, &c.created, today),
                c.access_count,
                c.max_access,
            );
            (i, m)
        })
        .collect();
    metas.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let mut rank_b = vec![0usize; candidates.len()];
    for (rank, (idx, _)) in metas.iter().enumerate() {
        rank_b[*idx] = rank + 1;
    }

    let mut scored: Vec<(f64, usize)> = candidates
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let s = rrf_score(Some(rank_a[i]), Some(rank_b[i])) * c.multiplier;
            (s, i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(limit);

    Ok(scored
        .into_iter()
        .map(|(score, i)| {
            let c = &candidates[i];
            SearchHit {
                path: c.path.clone(),
                score,
                title: c.title.clone(),
                context: context_snippet(&c.body, &tokens),
                rank_fts: rank_a[i],
                rank_meta: rank_b[i],
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::ymd_to_days;

    #[test]
    fn match_expr_quotes_and_or() {
        assert_eq!(
            build_match_expr("rust mcli"),
            Ok("\"rust\" OR \"mcli\"".to_string())
        );
        assert!(build_match_expr("   ").is_err());
        // кавычки внутри токена удваиваются
        assert_eq!(build_match_expr("a\"b"), Ok("\"a\"\"b\"".to_string()));
    }

    #[test]
    fn rrf_math() {
        let both = rrf_score(Some(1), Some(1));
        assert!((both - 2.0 / 61.0).abs() < 1e-12);
        assert!((rrf_score(Some(1), None) - 1.0 / 61.0).abs() < 1e-12);
        assert_eq!(rrf_score(None, None), 0.0);
        // ранг 1 всегда лучше ранга 2
        assert!(rrf_score(Some(1), None) > rrf_score(Some(2), None));
    }

    #[test]
    fn days_since_uses_last_used_then_created() {
        let today = ymd_to_days(2026, 12, 13);
        let d = days_since_note(
            &Some("2026-12-12".to_string()),
            &Some("2026-01-01".to_string()),
            today,
        );
        assert_eq!(d, 1.0);
        let d = days_since_note(&None, &Some("2026-12-13".to_string()), today);
        assert_eq!(d, 0.0);
        assert!(days_since_note(&None, &None, today).is_infinite());
        // будущая дата не даёт отрицательных дней
        let d = days_since_note(&Some("2099-01-01".to_string()), &None, today);
        assert_eq!(d, 0.0);
    }

    #[test]
    fn snippet_prefers_token_line() {
        let body = "## Заголовок\n\ntекст про RRF и fusion\nвторая строка\nтретья";
        let s = context_snippet(body, &["rrf".to_string()]);
        assert!(s.contains("RRF"));
        assert!(s.contains("вторая строка"));
    }

    #[test]
    fn snippet_fallback_without_token() {
        let body = "первая строка\nвторая";
        let s = context_snippet(body, &["нет_такого".to_string()]);
        assert_eq!(s, "первая строка / вторая");
    }
}
