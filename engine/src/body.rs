//! Bodyweight and tape measurements.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Measure {
    Bodyweight,
    Waist,
    Chest,
    Arm,
    Thigh,
}

impl Measure {
    pub const ALL: [Measure; 5] = [
        Measure::Bodyweight,
        Measure::Waist,
        Measure::Chest,
        Measure::Arm,
        Measure::Thigh,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Measure::Bodyweight => "Bodyweight",
            Measure::Waist => "Waist",
            Measure::Chest => "Chest",
            Measure::Arm => "Arm",
            Measure::Thigh => "Thigh",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Measure::Bodyweight => "kg",
            _ => "cm",
        }
    }

    /// Values outside this range are typing mistakes.
    pub fn valid(self, value: f32) -> bool {
        let (lo, hi) = match self {
            Measure::Bodyweight => (20.0, 400.0),
            _ => (10.0, 250.0),
        };
        value.is_finite() && (lo..=hi).contains(&value)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BodyEntry {
    pub id: String,
    pub at_ms: i64,
    pub measure: Measure,
    pub value: f32,
    /// Deleted: kept as a marker so merging doesn't revive it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
}

/// Entries for `measure` still in use, oldest first.
pub fn series(entries: &[BodyEntry], measure: Measure) -> Vec<&BodyEntry> {
    let mut out: Vec<&BodyEntry> = entries
        .iter()
        .filter(|e| e.measure == measure && !e.deleted)
        .collect();
    out.sort_by_key(|e| e.at_ms);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, at_ms: i64, measure: Measure, value: f32) -> BodyEntry {
        BodyEntry {
            id: id.into(),
            at_ms,
            measure,
            value,
            deleted: false,
        }
    }

    #[test]
    fn series_sorts_by_date_and_skips_other_measures_and_deleted_entries() {
        let mut gone = entry("c", 1, Measure::Bodyweight, 90.0);
        gone.deleted = true;
        let all = [
            entry("a", 30, Measure::Bodyweight, 80.0),
            entry("b", 10, Measure::Bodyweight, 81.0),
            entry("w", 20, Measure::Waist, 85.0),
            gone,
        ];
        let ids: Vec<&str> = series(&all, Measure::Bodyweight)
            .iter()
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(ids, ["b", "a"]);
    }

    #[test]
    fn typing_mistakes_are_caught() {
        assert!(Measure::Bodyweight.valid(80.5));
        assert!(!Measure::Bodyweight.valid(8.0));
        assert!(!Measure::Waist.valid(850.0));
        assert!(!Measure::Arm.valid(f32::NAN));
    }
}
