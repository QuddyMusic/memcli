//! Context-conditioning (фаза 4, микрошаг 4.1): классификация типа запроса
//! и подстройка весов ранжирования под тип («что решали?» → выше recency;
//! «как делать?» → выше importance/utility). Эвристики намеренно простые:
//! ключевые слова, без ML и без новых зависимостей. Первым шагом
//! conditioning'а был множитель 0.9 для личного vault'а в `--all` (фаза 3).

/// Тип запроса для выбора весов ранжирования.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryKind {
    /// «Что решали?» — важна свежесть.
    Decision,
    /// «Как делать X?» — важны значимость и полезность.
    Procedure,
    /// Всё остальное — нейтральные веса (дефолт фазы 3).
    Neutral,
}

impl QueryKind {
    /// Короткая метка для диагностики (stderr, future search_log).
    pub fn label(self) -> &'static str {
        match self {
            QueryKind::Decision => "decision",
            QueryKind::Procedure => "procedure",
            QueryKind::Neutral => "neutral",
        }
    }

    /// Метаданные-веса (набор B) для этого типа запроса. Сумма = 1.0.
    pub fn meta_weights(self) -> MetaWeights {
        match self {
            QueryKind::Decision => MetaWeights {
                recency: 0.7,
                importance: 0.2,
                utility: 0.1,
            },
            QueryKind::Procedure => MetaWeights {
                recency: 0.3,
                importance: 0.4,
                utility: 0.3,
            },
            QueryKind::Neutral => MetaWeights::default(),
        }
    }

    /// Веса наборов в RRF-fusion: относительный вклад набора A (bm25)
    /// и набора B (метаданные). Для решений доверяем метаданным (свежесть);
    /// для процедур — лексике: заметка-процедура должна буквально содержать
    /// ключевые слова «как делать».
    pub fn set_weights(self) -> SetWeights {
        match self {
            QueryKind::Decision => SetWeights {
                fts: 1.0,
                meta: 1.2,
            },
            QueryKind::Procedure => SetWeights {
                fts: 1.2,
                meta: 1.0,
            },
            QueryKind::Neutral => SetWeights::default(),
        }
    }
}

/// Веса метаданных-скора (набор B): `recency*R + importance*I + utility*U`.
pub struct MetaWeights {
    pub recency: f64,
    pub importance: f64,
    pub utility: f64,
}

impl Default for MetaWeights {
    fn default() -> Self {
        Self {
            recency: 0.5,
            importance: 0.3,
            utility: 0.2,
        }
    }
}

impl MetaWeights {
    /// Сумма весов (санити-проверка: 1.0 у всех типов); только для тестов.
    #[cfg(test)]
    pub fn sum(&self) -> f64 {
        self.recency + self.importance + self.utility
    }
}

/// Относительные веса наборов A (bm25) и B (метаданные) в RRF-фьюжне.
pub struct SetWeights {
    pub fts: f64,
    pub meta: f64,
}

impl Default for SetWeights {
    fn default() -> Self {
        Self {
            fts: 1.0,
            meta: 1.0,
        }
    }
}

/// Маркеры типа «решение» (нижний регистр; совпадение подстрокой по
/// нормализованному пробелам запросу).
const DECISION_MARKERS: &[&str] = &[
    "что решали",
    "что решили",
    "какое решение",
    "какие решения",
    "приняли решение",
    "почему",
    "зачем",
    "что выбрали",
    "какой вариант",
    "какие были варианты",
    "что отклонили",
    "что назвали",
    "какое имя",
];

/// Маркеры типа «процедура».
const PROCEDURE_MARKERS: &[&str] = &[
    "как делать",
    "как правильно",
    "как настро",
    "как собрать",
    "как запуст",
    "как использовать",
    "как установить",
    "как обновить",
    "паттерн",
    "процедура",
    "инструкция",
    "графли",
    "грабли",
    "пошагово",
    "шаг к шагу",
    "шаги",
];

/// Классифицирует тип запроса. Решение проверяется раньше процедуры:
/// «почему так делают» — про решение, а не про процедуру. Одиночное «как»
/// ищется по границам слов, чтобы не ловить «однако»/«также».
pub fn classify(query: &str) -> QueryKind {
    let q = query
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let words: Vec<&str> = q.split(' ').collect();

    if DECISION_MARKERS.iter().any(|m| q.contains(m)) {
        return QueryKind::Decision;
    }
    if PROCEDURE_MARKERS.iter().any(|m| q.contains(m)) || words.contains(&"как") {
        return QueryKind::Procedure;
    }
    QueryKind::Neutral
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_decision() {
        assert_eq!(classify("что решали по имени проекта"), QueryKind::Decision);
        assert_eq!(classify("почему memcli, а не memrist"), QueryKind::Decision);
        assert_eq!(
            classify("какое решение приняли по RRF"),
            QueryKind::Decision
        );
        assert_eq!(classify("что выбрали для индекса"), QueryKind::Decision);
    }

    #[test]
    fn classify_procedure() {
        assert_eq!(classify("как делать rebuild индекса"), QueryKind::Procedure);
        assert_eq!(
            classify("паттерн работы с frontmatter"),
            QueryKind::Procedure
        );
        assert_eq!(classify("графли кавычек в yaml"), QueryKind::Procedure);
        assert_eq!(classify("как запустить mcli search"), QueryKind::Procedure);
    }

    #[test]
    fn classify_neutral() {
        assert_eq!(classify("хранение векторов в sqlite"), QueryKind::Neutral);
        assert_eq!(classify("memcli vs memrist"), QueryKind::Neutral);
        // «однако»/«также» не должны ловиться как «как» (граница слов)
        assert_eq!(classify("однако это сложно"), QueryKind::Neutral);
        assert_eq!(classify("также нужно проверить"), QueryKind::Neutral);
    }

    #[test]
    fn decision_takes_priority_over_procedure() {
        assert_eq!(classify("почему так делают"), QueryKind::Decision);
    }

    #[test]
    fn weights_sum_to_one() {
        for kind in [
            QueryKind::Decision,
            QueryKind::Procedure,
            QueryKind::Neutral,
        ] {
            assert!((kind.meta_weights().sum() - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn weights_per_kind() {
        let d = QueryKind::Decision.meta_weights();
        assert!(d.recency > d.importance && d.recency > d.utility);
        let p = QueryKind::Procedure.meta_weights();
        assert!(p.importance > p.recency && p.importance > p.utility);
        let n = QueryKind::Neutral.meta_weights();
        assert!((n.recency - 0.5).abs() < 1e-12);
        assert!((QueryKind::Decision.set_weights().meta - 1.2).abs() < 1e-12);
        assert!((QueryKind::Procedure.set_weights().fts - 1.2).abs() < 1e-12);
        assert!((QueryKind::Neutral.set_weights().fts - 1.0).abs() < 1e-12);
    }
}
