//! Детерминированные хелперы сна (консолидации daily-заметок).
//! Сама консолидация — LLM-процесс (prompt «sleep»); эти функции выполняют
//! её шаги: поиск необработанных daily, пометка, отбраковка, ротация в archive/.
//! Ничего не удаляем физически: только пометки и перенос в archive/.

use crate::dates;
use crate::frontmatter;
use std::fs;
use std::io::Write;
use std::path::Path;

/// Daily-заметки с `sleep_processed: false`: (имя файла, created). Отсортированы.
pub fn list_unprocessed(vault: &Path) -> Result<Vec<(String, String)>, String> {
    let daily_dir = daily_dir(vault)?;
    let mut out = Vec::new();
    for (name, path) in daily_files(&daily_dir)? {
        let content = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let note = frontmatter::parse_note(&content);
        let processed = note
            .frontmatter
            .get("sleep_processed")
            .map(|v| v.trim() == "true")
            .unwrap_or(false);
        if !processed {
            let created = note.frontmatter.get("created").unwrap_or("?").to_string();
            out.push((name, created));
        }
    }
    out.sort();
    Ok(out)
}

/// Пометить daily обработанной: sleep_processed: true.
pub fn mark_processed(vault: &Path, rel: &str) -> Result<String, String> {
    let path = vault_daily_file(vault, rel)?;
    let content = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let updated = frontmatter::set_fields(&content, &[("sleep_processed".into(), "true".into())]);
    fs::write(&path, updated).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(format!("sleep_processed: true → {rel}"))
}

/// Дописать пункт отбраковки в archive/rejected.md (создавая файл при необходимости).
pub fn append_rejected(vault: &Path, item: &str, reason: &str) -> Result<String, String> {
    let item = item.trim();
    let reason = reason.trim();
    if item.is_empty() || reason.is_empty() {
        return Err("item и reason не могут быть пустыми".to_string());
    }
    let archive = vault.join("archive");
    fs::create_dir_all(&archive).map_err(|e| format!("{}: {e}", archive.display()))?;
    let path = archive.join("rejected.md");
    if !path.exists() {
        fs::write(&path, crate::mcp::vault::REJECTED_TEMPLATE)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let date = dates::format_ymd(dates::today_days());
    let line = format!("- «{item}» — {reason} — {date}.");
    let mut f = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    writeln!(f, "{line}").map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(format!("archive/rejected.md: {line}"))
}

/// Перенести в archive/ daily старше max_age_days с sleep_processed: true.
/// Возвращает список перенесённых имён.
pub fn rotate(vault: &Path, max_age_days: i64) -> Result<Vec<String>, String> {
    let daily_dir = daily_dir(vault)?;
    let archive = vault.join("archive");
    fs::create_dir_all(&archive).map_err(|e| format!("{}: {e}", archive.display()))?;
    let today = dates::today_days();
    let mut moved = Vec::new();
    for (name, path) in daily_files(&daily_dir)? {
        let stem = name.strip_suffix(".md").unwrap_or("");
        let Some(file_days) = dates::parse_ymd(stem) else {
            continue;
        };
        if today - file_days <= max_age_days {
            continue;
        }
        let content = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let note = frontmatter::parse_note(&content);
        let processed = note
            .frontmatter
            .get("sleep_processed")
            .map(|v| v.trim() == "true")
            .unwrap_or(false);
        if !processed {
            continue; // необработанную daily не ротруем — сначала сон
        }
        let dest = archive.join(&name);
        if dest.exists() {
            // Ничего не удаляем: коллизию фиксируем как пропуск.
            eprintln!("ротация: archive/{name} уже существует — пропуск");
            continue;
        }
        fs::rename(&path, &dest).map_err(|e| format!("{}: {e}", path.display()))?;
        moved.push(name);
    }
    moved.sort();
    Ok(moved)
}

fn daily_dir(vault: &Path) -> Result<std::path::PathBuf, String> {
    let dir = vault.join("daily");
    if !dir.is_dir() {
        return Err(format!(
            "каталог daily не найден ({}); инициализируй vault_init",
            dir.display()
        ));
    }
    Ok(dir)
}

/// daily/*.md без _TEMPLATE.md: (имя, путь), отсортировано по имени.
fn daily_files(dir: &Path) -> Result<Vec<(String, std::path::PathBuf)>, String> {
    let mut out = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = entry.path();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if !name.ends_with(".md") || name == "_TEMPLATE.md" {
            continue;
        }
        out.push((name, path));
    }
    out.sort();
    Ok(out)
}

/// Файл daily по относительному пути с защитой от выхода за пределы vault'а.
fn vault_daily_file(vault: &Path, rel: &str) -> Result<std::path::PathBuf, String> {
    if rel.contains("..") || std::path::Path::new(rel).is_absolute() {
        return Err(format!("путь недопустим: {rel}"));
    }
    let path = vault.join(rel);
    if !path.is_file() {
        return Err(format!("файл не найден: {}", path.display()));
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_vault() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "mcli-sleep-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(dir.join("daily")).unwrap();
        dir
    }

    fn write_daily(dir: &Path, name: &str, processed: bool) {
        let content = format!(
            "---\ncreated: {}\nsleep_processed: {}\n---\n## События\n- пункт\n",
            name.trim_end_matches(".md"),
            processed
        );
        fs::write(dir.join("daily").join(name), content).unwrap();
    }

    #[test]
    fn list_unprocessed_skips_processed_and_template() {
        let dir = temp_vault();
        fs::write(dir.join("daily/_TEMPLATE.md"), "---\n---\n").unwrap();
        write_daily(&dir, "2026-12-20.md", true);
        write_daily(&dir, "2026-12-21.md", false);
        let list = list_unprocessed(&dir).unwrap();
        assert_eq!(
            list,
            vec![("2026-12-21.md".to_string(), "2026-12-21".to_string())]
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn mark_processed_flips_flag() {
        let dir = temp_vault();
        write_daily(&dir, "2026-12-21.md", false);
        mark_processed(&dir, "daily/2026-12-21.md").unwrap();
        let list = list_unprocessed(&dir).unwrap();
        assert!(list.is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn mark_processed_rejects_traversal() {
        let dir = temp_vault();
        assert!(mark_processed(&dir, "../evil.md").is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn append_rejected_creates_file_and_appends() {
        let dir = temp_vault();
        append_rejected(&dir, "пункт A", "дублирует").unwrap();
        append_rejected(&dir, "пункт B", "тривиальное").unwrap();
        let content = fs::read_to_string(dir.join("archive/rejected.md")).unwrap();
        assert!(content.starts_with("# Отбраковка сна"), "{content}");
        assert!(content.contains("«пункт A» — дублирует —"), "{content}");
        assert!(content.contains("«пункт B» — тривиальное —"), "{content}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn append_rejected_rejects_empty() {
        let dir = temp_vault();
        assert!(append_rejected(&dir, "", "причина").is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rotate_moves_only_old_processed() {
        let dir = temp_vault();
        let today = dates::today_days();
        let old1 = dates::format_ymd(today - 40); // старая обработанная → ротация
        let old2 = dates::format_ymd(today - 35); // старая, но НЕ обработана → остаётся
        let fresh = dates::format_ymd(today - 5);
        write_daily(&dir, &format!("{old1}.md"), true);
        write_daily(&dir, &format!("{old2}.md"), false);
        write_daily(&dir, &format!("{fresh}.md"), true);
        fs::write(dir.join("daily/_TEMPLATE.md"), "---\n---\n").unwrap();

        let moved = rotate(&dir, 30).unwrap();
        assert_eq!(moved, vec![format!("{old1}.md")]);
        assert!(dir.join("archive").join(format!("{old1}.md")).is_file());
        assert!(dir.join("daily").join(format!("{old2}.md")).is_file());
        assert!(dir.join("daily").join(format!("{fresh}.md")).is_file());
        fs::remove_dir_all(&dir).unwrap();
    }
}
