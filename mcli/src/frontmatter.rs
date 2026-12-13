//! Минимальный парсер YAML-фронтматтера для формата памяти.
//! Формат простой: `ключ: значение`, списки `[a, b]`, комментарии `#`.
//! Тяжёлые крейты не используем — это требование протокола (MEMORY_TASKS.md).

use std::collections::BTreeMap;

#[derive(Debug, Clone, Default)]
pub struct Frontmatter {
    fields: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct Note {
    pub frontmatter: Frontmatter,
    pub body: String,
}

impl Frontmatter {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields.get(key).map(|s| s.as_str())
    }

    /// Значение-список: `[a, b]` → ["a", "b"]; скаляр — список из одного
    /// элемента; отсутствующий ключ или `[]` — пустой список.
    pub fn get_list(&self, key: &str) -> Vec<String> {
        match self.get(key) {
            None => Vec::new(),
            Some(v) => {
                let v = v.trim();
                let inner = v
                    .strip_prefix('[')
                    .and_then(|s| s.strip_suffix(']'))
                    .unwrap_or(v);
                inner
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
        }
    }

    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.get(key)?.trim().parse().ok()
    }

    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.get(key)?.trim().parse().ok()
    }
}

/// Разбивает заметку на frontmatter (если он корректно закрыт) и тело.
/// Файл без frontmatter или с незакрытым `---` целиком считается телом.
pub fn parse_note(content: &str) -> Note {
    let mut lines = content.lines().peekable();
    if lines.peek().map(|l| l.trim_end_matches('\r')) != Some("---") {
        return Note {
            frontmatter: Frontmatter::default(),
            body: content.to_string(),
        };
    }
    lines.next();

    let mut fields = BTreeMap::new();
    let mut body = String::new();
    let mut closed = false;
    for line in lines {
        let line = line.trim_end_matches('\r');
        if closed {
            body.push_str(line);
            body.push('\n');
        } else if line == "---" {
            closed = true;
        } else if let Some((key, value)) = parse_field(line) {
            fields.insert(key, value);
        }
    }
    if !closed {
        return Note {
            frontmatter: Frontmatter::default(),
            body: content.to_string(),
        };
    }
    Note {
        frontmatter: Frontmatter { fields },
        body,
    }
}

fn parse_field(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let (key, value) = trimmed.split_once(':')?;
    let key = key.trim();
    if key.is_empty() {
        return None;
    }
    Some((key.to_string(), clean_value(value)))
}

/// Убирает инлайн-комментарий: у списков — всё после закрывающей `]`,
/// у скаляров — всё после первого ` #`. `#` без пробела (например, `c#`) — часть значения.
fn clean_value(value: &str) -> String {
    let v = value.trim();
    if v.starts_with('[') {
        match v.find(']') {
            Some(end) => v[..=end].to_string(),
            None => v.to_string(),
        }
    } else {
        match v.find(" #") {
            Some(pos) => v[..pos].trim_end().to_string(),
            None => v.to_string(),
        }
    }
}

/// Устанавливает/обновляет поля frontmatter, возвращает обновлённый текст файла.
/// Если frontmatter отсутствует — создаёт его в начале файла.
/// Используется `mcli touch`: markdown — источник истины.
pub fn set_fields(content: &str, updates: &[(String, String)]) -> String {
    let mut lines: Vec<String> = content.split('\n').map(|s| s.to_string()).collect();
    if lines.first().map(|l| l.trim() == "---").unwrap_or(false) {
        let close = lines
            .iter()
            .skip(1)
            .position(|l| l.trim() == "---")
            .map(|p| p + 1);
        if let Some(close_idx) = close {
            for (key, value) in updates {
                let line = format!("{}: {}", key, value);
                let mut placed = false;
                for i in 1..close_idx {
                    if lines[i].split(':').next().map(str::trim) == Some(key.as_str()) {
                        lines[i] = line.clone();
                        placed = true;
                        break;
                    }
                }
                if !placed {
                    lines.insert(close_idx, line);
                }
            }
            return lines.join("\n");
        }
    }
    let mut out = String::from("---\n");
    for (key, value) in updates {
        out.push_str(&format!("{}: {}\n", key, value));
    }
    out.push_str("---\n");
    out.push_str(content);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_fields_updates_existing() {
        let out = set_fields(
            "---\na: 1\nb: 2\n---\ntext",
            &[("a".to_string(), "9".to_string())],
        );
        assert_eq!(out, "---\na: 9\nb: 2\n---\ntext");
    }

    #[test]
    fn set_fields_adds_new_before_close() {
        let out = set_fields(
            "---\na: 1\n---\ntext",
            &[("last_used".to_string(), "2026-12-13".to_string())],
        );
        assert_eq!(out, "---\na: 1\nlast_used: 2026-12-13\n---\ntext");
    }

    #[test]
    fn set_fields_creates_missing_frontmatter() {
        let out = set_fields("text", &[("a".to_string(), "1".to_string())]);
        assert_eq!(out, "---\na: 1\n---\ntext");
    }

    #[test]
    fn parses_frontmatter_and_body() {
        let note = parse_note(
            "---\ncreated: 2026-12-13\nsleep_processed: false\n---\n## Секция\n- пункт\n",
        );
        assert_eq!(note.frontmatter.get("created"), Some("2026-12-13"));
        assert_eq!(note.frontmatter.get("sleep_processed"), Some("false"));
        assert!(note.body.contains("## Секция"));
        assert!(note.body.contains("- пункт"));
    }

    #[test]
    fn no_frontmatter() {
        let note = parse_note("# Просто тело\n");
        assert!(note.frontmatter.get("created").is_none());
        assert_eq!(note.body, "# Просто тело\n");
    }

    #[test]
    fn unclosed_frontmatter_treated_as_body() {
        let note = parse_note("---\ncreated: 2026-12-13\n");
        assert!(note.frontmatter.get("created").is_none());
        assert!(note.body.starts_with("---"));
    }

    #[test]
    fn inline_comments_stripped() {
        let note = parse_note(
            "---\nimportance: 0.5        # 0..1, выставляет агент\nconfidence: high|medium|low\n---\n",
        );
        assert_eq!(note.frontmatter.get_f64("importance"), Some(0.5));
        assert_eq!(note.frontmatter.get("confidence"), Some("high|medium|low"));
    }

    #[test]
    fn full_line_comment_skipped() {
        let note = parse_note("---\n# комментарий строкой\ncreated: 2026-12-13\n---\n");
        assert_eq!(note.frontmatter.get("created"), Some("2026-12-13"));
    }

    #[test]
    fn lists() {
        let note = parse_note("---\ntags: [память, vault, структура]\nempty: []\n---\n");
        assert_eq!(
            note.frontmatter.get_list("tags"),
            vec![
                "память".to_string(),
                "vault".to_string(),
                "структура".to_string()
            ]
        );
        assert!(note.frontmatter.get_list("empty").is_empty());
        assert!(note.frontmatter.get_list("missing").is_empty());
    }

    #[test]
    fn list_with_comment() {
        let note = parse_note("---\ntags: [a, b] # комментарий\n---\n");
        assert_eq!(
            note.frontmatter.get_list("tags"),
            vec!["a".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn numeric_getters() {
        let note = parse_note("---\naccess_count: 3\nimportance: not_a_number\n---\n");
        assert_eq!(note.frontmatter.get_i64("access_count"), Some(3));
        assert_eq!(note.frontmatter.get_f64("importance"), None);
        assert_eq!(note.frontmatter.get_f64("missing"), None);
    }
}
