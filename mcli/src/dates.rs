//! Работа с датами `YYYY-MM-DD` без внешних крейтов.
//! Дни исчисляются от 1970-01-01 (civil-алгоритм Хауарда Хиннанта).

/// Дата → дни от эпохи.
pub fn ymd_to_days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Дни от эпохи → дата.
pub fn days_to_ymd(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// `YYYY-MM-DD` → дни от эпохи; None если формат не распознан.
pub fn parse_ymd(s: &str) -> Option<i64> {
    let mut parts = s.trim().split('-');
    let y = parts.next()?.trim().parse().ok()?;
    let m = parts.next()?.trim().parse().ok()?;
    let d = parts.next()?.trim().parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(ymd_to_days(y, m, d))
}

pub fn format_ymd(days: i64) -> String {
    let (y, m, d) = days_to_ymd(days);
    format!("{:04}-{:02}-{:02}", y, m, d)
}

/// Сегодня (дни от эпохи по локальным системным часам; фолбэк — UTC).
pub fn today_days() -> i64 {
    #[cfg(unix)]
    if let Some(days) = local_today_via_date() {
        return days;
    }
    utc_today_days()
}

///UTC-дни от эпохи.
pub fn utc_today_days() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64 / 86400)
        .unwrap_or(0)
}

/// Локальная дата из системной `date +%Y-%m-%d` (учитывает TZ); None при сбое.
#[cfg(unix)]
fn local_today_via_date() -> Option<i64> {
    let out = std::process::Command::new("date")
        .arg("+%Y-%m-%d")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_ymd(String::from_utf8_lossy(&out.stdout).trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_anchors() {
        assert_eq!(ymd_to_days(1970, 1, 1), 0);
        assert_eq!(ymd_to_days(2000, 1, 1), 10957);
    }

    #[test]
    fn roundtrip() {
        for days in [0, 1, 10957, 19_000, 20_845, 30_000] {
            let (y, m, d) = days_to_ymd(days);
            assert_eq!(ymd_to_days(y, m, d), days);
        }
    }

    #[test]
    fn today_days_sane_vs_utc() {
        // Локальная дата может отличаться от UTC на ±1 день (таймзона).
        let local = today_days();
        let utc = utc_today_days();
        assert!((local - utc).abs() <= 1);
    }

    #[test]
    fn parse_and_format() {
        let days = ymd_to_days(2026, 12, 13);
        assert_eq!(parse_ymd("2026-12-13"), Some(days));
        assert_eq!(format_ymd(days), "2026-12-13");
        assert_eq!(parse_ymd("not-a-date"), None);
        assert_eq!(parse_ymd("2026-13-01"), None);
    }
}
