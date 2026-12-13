//! Метаданные-скор (набор B): `R*recency + I*importance + U*utility`.
//! Эвристики стандартные (протокол: не изобретаем своё): exp-decay для recency,
//! лог-нормировка для utility. Веса приходят из типа запроса
//! (context-conditioning, crate::context); нейтральный тип — 0.5/0.3/0.2.
//! Обучение — фаза 4.

use crate::context;

/// Полураспад recency в днях: скор редевает вдвое за 30 дней.
pub const RECENCY_HALF_LIFE_DAYS: f64 = 30.0;

/// recency = exp(-ln(2) * days_since / 30)
pub fn recency(days_since: f64) -> f64 {
    (-std::f64::consts::LN_2 * days_since / RECENCY_HALF_LIFE_DAYS).exp()
}

/// utility = ln(1+access_count) / ln(1+max_access_count).
/// Если информации об обращениях нет вовсе (max=0), utility = 0 у всех —
/// ранжирование не искажается.
pub fn utility(access_count: i64, max_access_count: i64) -> f64 {
    if max_access_count <= 0 {
        return 0.0;
    }
    let a = (1 + access_count.max(0)) as f64;
    let m = (1 + max_access_count) as f64;
    a.ln() / m.ln()
}

/// Метаданные-скор; importance защитно клампится в 0..1 (по ТЗ он в этом диапазоне).
pub fn meta_score(
    importance: f64,
    days_since: f64,
    access_count: i64,
    max_access_count: i64,
    w: &context::MetaWeights,
) -> f64 {
    w.recency * recency(days_since.max(0.0))
        + w.importance * importance.clamp(0.0, 1.0)
        + w.utility * utility(access_count, max_access_count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn recency_half_life() {
        assert!(approx(recency(0.0), 1.0));
        assert!(approx(recency(30.0), 0.5));
        assert!(approx(recency(60.0), 0.25));
    }

    #[test]
    fn utility_basics() {
        assert!(approx(utility(0, 0), 0.0));
        assert!(approx(utility(5, 5), 1.0));
        assert!(approx(utility(0, 5), 0.0));
        assert!(utility(3, 10) > utility(1, 10));
    }

    #[test]
    fn meta_score_all_maxima_is_one() {
        let w = context::MetaWeights::default();
        assert!(approx(meta_score(1.0, 0.0, 10, 10, &w), 1.0));
    }

    #[test]
    fn meta_score_clamps_importance() {
        let w = context::MetaWeights::default();
        let clamped = meta_score(5.0, 30.0, 0, 0, &w);
        let manual = 0.5 * 0.5 + 0.3 * 1.0;
        assert!(approx(clamped, manual));
    }

    #[test]
    fn query_type_flips_precedence() {
        // Свежая заметка (0 дней, importance 0.2, без обращений) против
        // старой (120 дней, importance 1.0, max-обращения).
        let fresh = (0.0_f64, 0.2, 0_i64, 1_i64);
        let old = (120.0, 1.0, 1, 1);
        let dec = context::QueryKind::Decision.meta_weights();
        let proc = context::QueryKind::Procedure.meta_weights();
        let f_dec = meta_score(fresh.1, fresh.0, fresh.2, fresh.3, &dec);
        let o_dec = meta_score(old.1, old.0, old.2, old.3, &dec);
        assert!(f_dec > o_dec, "тип decision: свежая побеждает");
        let f_proc = meta_score(fresh.1, fresh.0, fresh.2, fresh.3, &proc);
        let o_proc = meta_score(old.1, old.0, old.2, old.3, &proc);
        assert!(
            o_proc > f_proc,
            "тип procedure: старая+важная+используемая побеждает"
        );
    }
}
