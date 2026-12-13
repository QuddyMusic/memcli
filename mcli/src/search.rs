//! Гибридный поиск. Набор A — FTS5-поиск, ранжируется bm25(); набор B — те же
//! записи, ранжируются метаданным скором. Fusion — Reciprocal Rank Fusion
//! (RRF, k=60; запись, отсутствующая в одном наборе, получает 0 за него).
//!
//! `--all` ищет в проектом и личном (`~/ai-memory`) vault'ах с общим fusion;
//! при явном заданном `--vault` проектного кандидаты личного получают множитель
//! 0.9 к fusion-скору. Context-conditioning (микрошаг 4.1): тип запроса →
//! веса метанабора и наборов A/B (crate::context).

use crate::context;
use crate::dates;
use crate::meta_score;
use rusqlite::{Connection, params};
use std::path::Path;

/// Константа RRF (стандартная эвристика, захардкожена по протоколу).
pub const RRF_K: f64 = 60.0;

/// Сколько кандидатов берём из набора A каждого vault'а.
const CANDIDATE_K: i64 = 100;

/// Префикс пути хитов личного vault'а; одновременно ключ «срезания» префикса
/// при дедупликации (микрошаг 4.2).
const PERSONAL_PREFIX: &str = "~/ai-memory/";

pub struct SearchHit {
    pub path: String,
    pub score: f64,
    pub title: String,
    pub context: String,
    pub rank_fts: usize,
    pub rank_meta: usize,
    /// Сырой bm25 (набор A) — датасет обучения весов (микрошаг 4.3).
    pub fts_score: f64,
    /// Сырой метаданные-скор (набор B) — датасет (4.3).
    pub meta_score: f64,
}

/// Результат поиска: полный ранжированный список (после дедупликации, не
/// обрезанный --limit — обрезание делает отображение в main) + effective-веса
/// для лога (микрошаг 4.3).
pub struct SearchOutput {
    pub kind: context::QueryKind,
    pub meta_w: context::MetaWeights,
    pub set_w: context::SetWeights,
    pub hits: Vec<SearchHit>,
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

impl Candidate {
    /// Относительный путь внутри vault'а — ключ дедупликации: один документ
    /// в проектном и личном vault'ах при --all даёт одинаковый rel.
    fn rel_path(&self) -> &str {
        self.path
            .strip_prefix(PERSONAL_PREFIX)
            .unwrap_or(&self.path)
    }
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

/// RRF с весами наборов: score = w_a/(k+rank_a) + w_b/(k+rank_b);
/// отсутствующий набор даёт 0.
pub fn rrf_score(rank_a: Option<usize>, rank_b: Option<usize>, w: &context::SetWeights) -> f64 {
    let mut s = 0.0;
    if let Some(r) = rank_a {
        s += w.fts / (RRF_K + r as f64);
    }
    if let Some(r) = rank_b {
        s += w.meta / (RRF_K + r as f64);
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

/// Хэш тела заметки — дешёвое сравнение тел при дедупликации (std, без крейтов).
fn body_hash(body: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    body.hash(&mut h);
    h.finish()
}

/// Дедупликация результатов (микрошаг 4.2): хит — дубль более раннего, если
/// совпадают относительный путь и хэш тела (один и тот же документ в двух
/// vault'ах при --all). `scored` отсортирован по убыванию скора, поэтому
/// остаётся первый (наибольший) хит группы. Возвращает позиции оставленных.
fn dedup_keep(scored: &[(f64, usize)], rels: &[&str], hashes: &[u64]) -> Vec<usize> {
    use std::collections::HashSet;
    let mut seen: HashSet<(&str, u64)> = HashSet::new();
    let mut kept = Vec::new();
    for (pos, &(_, ci)) in scored.iter().enumerate() {
        if seen.insert((rels[ci], hashes[ci])) {
            kept.push(pos);
        }
    }
    kept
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
    topic: Option<&str>,
    all: bool,
) -> Result<SearchOutput, Box<dyn std::error::Error>> {
    let match_expr =
        build_match_expr(query).map_err(|e| format!("{e} (переформулируйте запрос)"))?;
    let tokens: Vec<String> = query.split_whitespace().map(String::from).collect();

    // Context-conditioning (4.1): тип запроса → веса ранжирования.
    let kind = context::classify(query);
    let meta_w = kind.meta_weights();
    let set_w = kind.set_weights();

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
                    PERSONAL_PREFIX,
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
    // Глобальный ранг B: метаданные-скор по убыванию. meta_of сохраняем
    // для лога (4.3): сырые компоненты скора нужны датасету обучения.
    let meta_of: Vec<f64> = candidates
        .iter()
        .map(|c| {
            meta_score::meta_score(
                c.importance,
                days_since_note(&c.last_used, &c.created, today),
                c.access_count,
                c.max_access,
                &meta_w,
            )
        })
        .collect();
    let mut by_meta: Vec<usize> = (0..candidates.len()).collect();
    by_meta.sort_by(|&a, &b| {
        meta_of[b]
            .partial_cmp(&meta_of[a])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut rank_b = vec![0usize; candidates.len()];
    for (rank, idx) in by_meta.iter().enumerate() {
        rank_b[*idx] = rank + 1;
    }

    let mut scored: Vec<(f64, usize)> = candidates
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let s = rrf_score(Some(rank_a[i]), Some(rank_b[i]), &set_w) * c.multiplier;
            (s, i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    // Дедупликация (4.2): до truncate, чтобы дубли не съедали слоты выдачи.
    // Внутри одного vault'а дублей нет (path PRIMARY KEY); реальный случай —
    // --all: один документ в проектном и личном vault'ах. Пропущенные дубли —
    // в stderr, формат stdout не меняется.
    let rels: Vec<&str> = candidates.iter().map(|c| c.rel_path()).collect();
    let hashes: Vec<u64> = candidates.iter().map(|c| body_hash(&c.body)).collect();
    let kept = dedup_keep(&scored, &rels, &hashes);
    let kept_set: std::collections::HashSet<usize> = kept.iter().copied().collect();
    for (pos, &(score, ci)) in scored.iter().enumerate() {
        if !kept_set.contains(&pos) {
            eprintln!(
                "Дедупликация: пропущен дубль {} (score {:.4})",
                candidates[ci].path, score
            );
        }
    }
    let hits = kept
        .into_iter()
        .map(|i| {
            let (score, ci) = scored[i];
            let c = &candidates[ci];
            SearchHit {
                path: c.path.clone(),
                score,
                title: c.title.clone(),
                context: context_snippet(&c.body, &tokens),
                rank_fts: rank_a[ci],
                rank_meta: rank_b[ci],
                fts_score: c.fts_score,
                meta_score: meta_of[ci],
            }
        })
        .collect();

    Ok(SearchOutput {
        kind,
        meta_w,
        set_w,
        hits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context;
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
        let w = context::SetWeights::default();
        let both = rrf_score(Some(1), Some(1), &w);
        assert!((both - 2.0 / 61.0).abs() < 1e-12);
        assert!((rrf_score(Some(1), None, &w) - 1.0 / 61.0).abs() < 1e-12);
        assert_eq!(rrf_score(None, None, &w), 0.0);
        // ранг 1 всегда лучше ранга 2
        assert!(rrf_score(Some(1), None, &w) > rrf_score(Some(2), None, &w));
    }

    #[test]
    fn set_weights_shift_order() {
        let neutral = context::SetWeights::default();
        let proc = context::SetWeights {
            fts: 1.2,
            meta: 1.0,
        };
        // doc1: ранг A=2 (сильная лексика), B нет. doc2: ранг B=1, A нет.
        // Нейтрально: doc2 лучше (1/61 > 1/62). Procedure: doc1 лучше (1.2/62 > 1/61).
        assert!(rrf_score(None, Some(1), &neutral) > rrf_score(Some(2), None, &neutral));
        assert!(rrf_score(Some(2), None, &proc) > rrf_score(None, Some(1), &proc));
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

    #[test]
    fn dedup_same_note_in_two_vaults() {
        // Один документ в проектном и личном vault'ах при --all:
        // rel и тело совпадают → остаётся хит с наибольшим скором.
        let scored = vec![(0.05, 0usize), (0.04, 1usize)];
        let rels = vec!["topics/x.md", "topics/x.md"];
        let h = body_hash("одинаковое тело");
        let hashes = vec![h, h];
        assert_eq!(dedup_keep(&scored, &rels, &hashes), vec![0]);
    }

    #[test]
    fn dedup_same_path_different_body_kept() {
        // Одинаковый rel, разные тела — разные заметки с похожими именами.
        let scored = vec![(0.05, 0usize), (0.04, 1usize)];
        let rels = vec!["topics/x.md", "topics/x.md"];
        let hashes = vec![body_hash("тело A"), body_hash("тело B")];
        assert_eq!(dedup_keep(&scored, &rels, &hashes), vec![0, 1]);
    }

    #[test]
    fn dedup_different_paths_same_body_kept() {
        // Разные файлы с одинаковым телом — не дубли поиска (это забота сна).
        let scored = vec![(0.05, 0usize), (0.04, 1usize)];
        let rels = vec!["topics/x.md", "topics/y.md"];
        let h = body_hash("тело");
        let hashes = vec![h, h];
        assert_eq!(dedup_keep(&scored, &rels, &hashes), vec![0, 1]);
    }

    #[test]
    fn rel_path_strips_personal_prefix() {
        let mut c = Candidate {
            path: "~/ai-memory/topics/x.md".to_string(),
            title: String::new(),
            body: String::new(),
            importance: 0.5,
            last_used: None,
            created: None,
            access_count: 0,
            fts_score: 0.0,
            max_access: 0,
            multiplier: 1.0,
        };
        assert_eq!(c.rel_path(), "topics/x.md");
        c.path = "topics/y.md".to_string();
        assert_eq!(c.rel_path(), "topics/y.md");
    }
}
