//! Workout logging: starting a session, finishing it, and reading history.

use crate::program::{PlannedExercise, Session};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SetLog {
    pub weight_kg: f32,
    pub reps: u8,
    /// Reps in reserve: how many more reps were left in the tank.
    pub rir: Option<u8>,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExerciseLog {
    pub planned: PlannedExercise,
    pub sets: Vec<SetLog>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkoutLog {
    pub started_ms: i64,
    pub session_index: usize,
    pub session_name: String,
    pub exercises: Vec<ExerciseLog>,
}

impl WorkoutLog {
    /// A fresh workout for `session`. Weights start at what was used last time.
    pub fn start(
        session: &Session,
        session_index: usize,
        history: &[WorkoutLog],
        now_ms: i64,
    ) -> Self {
        let exercises = session
            .exercises
            .iter()
            .map(|pe| {
                let weight_kg = last_sets(history, &pe.exercise_id)
                    .and_then(|sets| sets.first())
                    .map_or(0.0, |s| s.weight_kg);
                ExerciseLog {
                    planned: pe.clone(),
                    sets: vec![
                        SetLog {
                            weight_kg,
                            ..SetLog::default()
                        };
                        usize::from(pe.sets)
                    ],
                }
            })
            .collect();
        Self {
            started_ms: now_ms,
            session_index,
            session_name: session.name.clone(),
            exercises,
        }
    }

    /// Keeps only completed sets. `None` if nothing was completed.
    pub fn finished(mut self) -> Option<Self> {
        for e in &mut self.exercises {
            e.sets.retain(|s| s.done);
        }
        self.exercises.retain(|e| !e.sets.is_empty());
        (!self.exercises.is_empty()).then_some(self)
    }
}

/// Sets from the most recent workout that included this exercise.
pub fn last_sets<'a>(history: &'a [WorkoutLog], exercise_id: &str) -> Option<&'a [SetLog]> {
    history
        .iter()
        .rev()
        .flat_map(|w| &w.exercises)
        .find(|e| e.planned.exercise_id == exercise_id)
        .map(|e| e.sets.as_slice())
}

/// Estimated one-rep max (Epley), counting reps in reserve as reps still available.
pub fn e1rm(set: &SetLog) -> f32 {
    if set.reps == 0 || set.weight_kg <= 0.0 {
        return 0.0;
    }
    let reps = f32::from(set.reps) + f32::from(set.rir.unwrap_or(0));
    set.weight_kg * (1.0 + reps / 30.0)
}

pub struct HistoryEntry {
    pub started_ms: i64,
    pub best: SetLog,
    pub e1rm: f32,
}

/// One entry per workout that included the exercise, oldest first.
/// Best set: highest estimated 1RM, then most reps (for bodyweight work).
pub fn exercise_history(history: &[WorkoutLog], exercise_id: &str) -> Vec<HistoryEntry> {
    history
        .iter()
        .filter_map(|w| {
            let e = w
                .exercises
                .iter()
                .find(|e| e.planned.exercise_id == exercise_id)?;
            let best = e
                .sets
                .iter()
                .max_by(|a, b| e1rm(a).total_cmp(&e1rm(b)).then(a.reps.cmp(&b.reps)))?;
            Some(HistoryEntry {
                started_ms: w.started_ms,
                best: best.clone(),
                e1rm: e1rm(best),
            })
        })
        .collect()
}

/// Total weight moved in completed sets: kg × reps.
pub fn volume_kg(workout: &WorkoutLog) -> f32 {
    workout
        .exercises
        .iter()
        .flat_map(|e| &e.sets)
        .filter(|s| s.done)
        .map(|s| s.weight_kg * f32::from(s.reps))
        .sum()
}

/// Completed sets in a workout.
pub fn sets_done(workout: &WorkoutLog) -> usize {
    workout
        .exercises
        .iter()
        .flat_map(|e| &e.sets)
        .filter(|s| s.done)
        .count()
}

/// Exercises where `workout` beat every earlier estimated max, with the new best.
/// A first attempt sets no record, because there is nothing to beat yet.
pub fn personal_records(history: &[WorkoutLog], workout: &WorkoutLog) -> Vec<(String, f32)> {
    workout
        .exercises
        .iter()
        .filter_map(|e| {
            let id = &e.planned.exercise_id;
            let best = e
                .sets
                .iter()
                .filter(|s| s.done)
                .map(e1rm)
                .fold(0.0, f32::max);
            let before = exercise_history(history, id)
                .iter()
                .map(|h| h.e1rm)
                .reduce(f32::max)?;
            (before > 0.0 && best > before + 0.01).then(|| (id.clone(), best))
        })
        .collect()
}

/// Weeks in a row with at least one workout, counting back from `this_week`.
/// The current week can only add to the streak: it isn't broken until the week ends.
pub fn week_streak(weeks: &[i64], this_week: i64) -> u32 {
    let mut week = if weeks.contains(&this_week) {
        this_week
    } else {
        this_week - 1
    };
    let mut streak = 0;
    while weeks.contains(&week) {
        streak += 1;
        week -= 1;
    }
    streak
}

/// Exercise ids in the log, most recently trained first.
pub fn logged_exercise_ids(history: &[WorkoutLog]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for e in history.iter().rev().flat_map(|w| &w.exercises) {
        if !ids.contains(&e.planned.exercise_id) {
            ids.push(e.planned.exercise_id.clone());
        }
    }
    ids
}

/// "60" or "62.5".
pub fn fmt_kg(kg: f32) -> String {
    let r = (kg * 100.0).round() / 100.0;
    if r.fract() == 0.0 {
        format!("{r:.0}")
    } else {
        format!("{r}")
    }
}

/// "60 kg × 8", or "12 reps" for bodyweight sets.
pub fn fmt_set(set: &SetLog) -> String {
    if set.weight_kg > 0.0 {
        format!("{} kg × {}", fmt_kg(set.weight_kg), set.reps)
    } else {
        format!("{} reps", set.reps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(weight_kg: f32, reps: u8, rir: Option<u8>) -> SetLog {
        SetLog {
            weight_kg,
            reps,
            rir,
            done: true,
        }
    }

    #[test]
    fn e1rm_counts_reps_in_reserve() {
        assert!((e1rm(&set(100.0, 5, Some(0))) - 116.666_67).abs() < 0.01);
        assert!((e1rm(&set(100.0, 5, Some(2))) - 123.333_33).abs() < 0.01);
        assert_eq!(e1rm(&set(0.0, 12, None)), 0.0);
    }

    fn workout(id: &str, sets: Vec<SetLog>) -> WorkoutLog {
        WorkoutLog {
            started_ms: 0,
            session_index: 0,
            session_name: "Upper A".into(),
            exercises: vec![ExerciseLog {
                planned: PlannedExercise {
                    exercise_id: id.into(),
                    sets: 3,
                    rep_min: 6,
                    rep_max: 10,
                    rir_min: 1,
                    rir_max: 3,
                    rest_s: 120,
                },
                sets,
            }],
        }
    }

    #[test]
    fn volume_and_set_count_skip_unfinished_sets() {
        let mut undone = set(100.0, 5, None);
        undone.done = false;
        let w = workout(
            "bench-press",
            vec![set(60.0, 10, None), set(0.0, 15, None), undone],
        );
        assert_eq!(volume_kg(&w), 600.0);
        assert_eq!(sets_done(&w), 2);
    }

    #[test]
    fn records_need_an_earlier_best_to_beat() {
        let old = vec![workout("bench-press", vec![set(60.0, 8, Some(2))])];
        let better = workout("bench-press", vec![set(62.5, 8, Some(2))]);
        let same = workout("bench-press", vec![set(60.0, 8, Some(2))]);
        let new_lift = workout("back-squat", vec![set(100.0, 5, None)]);
        let records = personal_records(&old, &better);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].0, "bench-press");
        assert!((records[0].1 - e1rm(&set(62.5, 8, Some(2)))).abs() < 0.01);
        assert!(personal_records(&old, &same).is_empty());
        assert!(personal_records(&old, &new_lift).is_empty());
        // Bodyweight sets have no estimated max, so they never count as records.
        let pushups = vec![workout("push-up", vec![set(0.0, 10, None)])];
        assert!(
            personal_records(&pushups, &workout("push-up", vec![set(0.0, 20, None)])).is_empty()
        );
    }

    #[test]
    fn streak_counts_back_from_this_week_or_last() {
        assert_eq!(week_streak(&[], 10), 0);
        assert_eq!(week_streak(&[8, 9, 10], 10), 3);
        // Nothing yet this week: last week's run still counts.
        assert_eq!(week_streak(&[7, 8, 9], 10), 3);
        // A missed week ends the streak.
        assert_eq!(week_streak(&[5, 6, 8, 10], 10), 1);
        assert_eq!(week_streak(&[6, 7], 10), 0);
    }

    #[test]
    fn formats_weights_and_sets() {
        assert_eq!(fmt_kg(60.0), "60");
        assert_eq!(fmt_kg(62.5), "62.5");
        assert_eq!(fmt_set(&set(60.0, 8, None)), "60 kg × 8");
        assert_eq!(fmt_set(&set(0.0, 12, None)), "12 reps");
    }
}
