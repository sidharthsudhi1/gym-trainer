//! Everything the app stores, plus JSON backup and restore.

use crate::log::WorkoutLog;
use crate::memory::CoachMemory;
use crate::program::{Plan, Settings};
use serde::{Deserialize, Serialize};

pub const DATA_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppData {
    /// Required, so a stray JSON file can't pass as an empty backup.
    pub version: u32,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub plan: Option<Plan>,
    /// Index of the session that comes next in the rotation.
    #[serde(default)]
    pub next_session: usize,
    #[serde(default)]
    pub logs: Vec<WorkoutLog>,
    /// The workout in progress, saved after every set so a reload loses nothing.
    #[serde(default)]
    pub active: Option<WorkoutLog>,
    #[serde(default)]
    pub last_backup_ms: Option<i64>,
    /// Coach notes and the chat archive.
    #[serde(default)]
    pub coach: CoachMemory,
    /// When settings, plan, rotation or the workout in progress last changed.
    /// Merging takes those from whichever copy changed last.
    #[serde(default)]
    pub updated_ms: i64,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            version: DATA_VERSION,
            settings: Settings::default(),
            plan: None,
            next_session: 0,
            logs: Vec::new(),
            active: None,
            last_backup_ms: None,
            coach: CoachMemory::default(),
            updated_ms: 0,
        }
    }
}

impl AppData {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("app data always serialises")
    }

    pub fn from_json(json: &str) -> Result<Self, String> {
        let data: Self =
            serde_json::from_str(json).map_err(|e| format!("Not a Gym Trainer backup: {e}"))?;
        if data.version != DATA_VERSION {
            return Err(format!("Backup version {} is not supported.", data.version));
        }
        Ok(data)
    }

    /// The parts that merge by "changed last": when this text changes, the
    /// app stamps `updated_ms`.
    pub fn changed_last_key(&self) -> String {
        serde_json::to_string(&(
            &self.settings,
            &self.plan,
            self.next_session,
            &self.active,
            self.last_backup_ms,
        ))
        .expect("app data always serialises")
    }

    pub fn start_workout(&mut self, session_index: usize, now_ms: i64) {
        let Some(session) = self
            .plan
            .as_ref()
            .and_then(|p| p.sessions.get(session_index))
        else {
            return;
        };
        self.active = Some(WorkoutLog::start(
            session,
            session_index,
            &self.logs,
            now_ms,
        ));
    }

    /// Saves completed sets to the log and moves the rotation on.
    /// A workout with no completed sets is dropped and the rotation stays put.
    pub fn finish_workout(&mut self) {
        let Some(done) = self.active.take().and_then(WorkoutLog::finished) else {
            return;
        };
        let count = self.plan.as_ref().map_or(0, |p| p.sessions.len());
        if count > 0 {
            self.next_session = (done.session_index + 1) % count;
        }
        self.logs.push(done);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::generate;

    fn with_plan() -> AppData {
        let settings = Settings::default();
        let plan = generate(&settings);
        AppData {
            settings,
            plan: Some(plan),
            ..AppData::default()
        }
    }

    #[test]
    fn finishing_keeps_done_sets_and_advances_rotation() {
        let mut data = with_plan();
        data.start_workout(0, 1_000);
        let first = &mut data.active.as_mut().unwrap().exercises[0].sets[0];
        first.weight_kg = 80.0;
        first.reps = 8;
        first.done = true;
        data.finish_workout();
        assert!(data.active.is_none());
        assert_eq!(data.logs.len(), 1);
        assert_eq!(data.logs[0].exercises.len(), 1);
        assert_eq!(data.logs[0].exercises[0].sets.len(), 1);
        assert_eq!(data.next_session, 1);
    }

    #[test]
    fn empty_workout_is_dropped() {
        let mut data = with_plan();
        data.start_workout(2, 1_000);
        data.finish_workout();
        assert!(data.logs.is_empty());
        assert_eq!(data.next_session, 0);
    }

    #[test]
    fn next_workout_starts_from_last_weight() {
        let mut data = with_plan();
        data.start_workout(0, 1_000);
        let first = &mut data.active.as_mut().unwrap().exercises[0].sets[0];
        first.weight_kg = 82.5;
        first.reps = 8;
        first.done = true;
        data.finish_workout();
        // Same session again, so the same first exercise.
        data.start_workout(0, 2_000);
        assert_eq!(data.active.unwrap().exercises[0].sets[0].weight_kg, 82.5);
    }

    #[test]
    fn backup_round_trips() {
        let mut data = with_plan();
        data.start_workout(0, 1_000);
        let restored = AppData::from_json(&data.to_json()).unwrap();
        assert_eq!(restored, data);
    }

    #[test]
    fn backups_from_before_coach_memory_still_load() {
        let old = r#"{"version":1,"settings":{"goal":"Hypertrophy","days":4,"session_minutes":60,"weekly_sets":10,"equipment":[]},"plan":null,"next_session":0,"logs":[],"active":null,"last_backup_ms":null}"#;
        let data = AppData::from_json(old).unwrap();
        assert!(data.coach.notes.is_empty() && data.coach.chat.is_empty());
        assert_eq!(data.updated_ms, 0);
    }

    #[test]
    fn rejects_files_that_are_not_backups() {
        assert!(AppData::from_json("not json").is_err());
        assert!(AppData::from_json("{}").is_err());
        assert!(AppData::from_json(r#"{"version": 99}"#).is_err());
    }
}
