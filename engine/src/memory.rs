//! What the coach remembers between conversations, and merging two copies of
//! the app data (this phone and the cloud backup) without losing anything.
//!
//! Workouts, notes, chat messages and body entries are merged item by item,
//! so two devices used offline both keep their entries. Everything else
//! (settings, plan, rotation, workout in progress) comes from whichever copy
//! changed last.

use crate::body::BodyEntry;
use crate::data::AppData;
use crate::log::WorkoutLog;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Notes the coach keeps; older ones are merged or dropped by the coach.
pub const MAX_NOTES: usize = 40;
pub const NOTE_CHARS: usize = 200;
/// Chat messages kept on the phone and in the backup, oldest dropped first.
pub const MAX_CHAT: usize = 1000;
/// A forgotten note is remembered as forgotten this long, so another device's
/// older copy can't bring it back, then dropped.
const TOMBSTONE_MS: i64 = 90 * 24 * 60 * 60 * 1000;

/// A lasting fact from a conversation: an injury, a schedule limit, a preference.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub text: String,
    pub updated_ms: i64,
    /// Forgotten: kept as a marker so merging doesn't revive it.
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Speaker {
    Athlete,
    Coach,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub at_ms: i64,
    pub from: Speaker,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CoachMemory {
    #[serde(default)]
    pub notes: Vec<Note>,
    /// Every exchange, oldest first. Each message has an id and a time, so a
    /// search over old chats can be added later without changing this format.
    #[serde(default)]
    pub chat: Vec<ChatMessage>,
    /// Ids of coach messages whose proposed change was applied.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied: Vec<String>,
}

impl CoachMemory {
    /// Notes in force, oldest first.
    pub fn live_notes(&self) -> impl Iterator<Item = &Note> {
        self.notes.iter().filter(|n| !n.deleted)
    }

    pub fn add_message(&mut self, msg: ChatMessage) {
        self.chat.push(msg);
        let extra = self.chat.len().saturating_sub(MAX_CHAT);
        self.chat.drain(..extra);
        self.drop_stale_applied();
    }

    /// Marks the change proposed in message `id` as applied.
    pub fn mark_applied(&mut self, id: &str) {
        if !self.applied.iter().any(|a| a == id) {
            self.applied.push(id.to_string());
        }
    }

    pub fn is_applied(&self, id: &str) -> bool {
        self.applied.iter().any(|a| a == id)
    }

    /// Forgets applied marks for messages no longer kept.
    fn drop_stale_applied(&mut self) {
        let chat = &self.chat;
        self.applied.retain(|id| chat.iter().any(|m| &m.id == id));
    }

    pub fn forget_note(&mut self, id: &str, now_ms: i64) {
        if let Some(n) = self.notes.iter_mut().find(|n| n.id == id) {
            n.deleted = true;
            n.updated_ms = now_ms;
        }
    }

    /// Replaces the notes with the coach's updated list. Unchanged notes keep
    /// their id; dropped ones are marked forgotten; `new_id` names new ones.
    pub fn apply_notes(
        &mut self,
        texts: &[String],
        now_ms: i64,
        new_id: &mut dyn FnMut() -> String,
    ) {
        let mut wanted: Vec<String> = Vec::new();
        for t in texts {
            let t: String = t.trim().chars().take(NOTE_CHARS).collect();
            if !t.is_empty() && !wanted.contains(&t) && wanted.len() < MAX_NOTES {
                wanted.push(t);
            }
        }
        for n in self.notes.iter_mut().filter(|n| !n.deleted) {
            if !wanted.contains(&n.text) {
                n.deleted = true;
                n.updated_ms = now_ms;
            }
        }
        for t in wanted {
            if !self.notes.iter().any(|n| !n.deleted && n.text == t) {
                self.notes.push(Note {
                    id: new_id(),
                    text: t,
                    updated_ms: now_ms,
                    deleted: false,
                });
            }
        }
        self.prune(now_ms);
    }

    fn prune(&mut self, now_ms: i64) {
        self.notes
            .retain(|n| !n.deleted || now_ms - n.updated_ms < TOMBSTONE_MS);
    }
}

/// Merges two copies of the app data. Workouts are matched by start time,
/// notes and messages by id; the rest comes from the copy changed last.
pub fn merge(local: &AppData, remote: &AppData, now_ms: i64) -> AppData {
    let (base, other) = if remote.updated_ms > local.updated_ms {
        (remote, local)
    } else {
        (local, remote)
    };
    let mut out = base.clone();

    // Workouts: the later edit wins, then the base copy's version. A workout
    // deleted on either side stays deleted.
    let deleted: BTreeSet<i64> = local
        .deleted_logs
        .iter()
        .chain(&remote.deleted_logs)
        .copied()
        .collect();
    let mut logs: BTreeMap<i64, &WorkoutLog> = BTreeMap::new();
    for w in other.logs.iter().chain(&base.logs) {
        match logs.get(&w.started_ms) {
            Some(seen) if seen.edited_ms > w.edited_ms => {}
            _ => {
                logs.insert(w.started_ms, w);
            }
        }
    }
    out.logs = logs
        .into_values()
        .filter(|w| !deleted.contains(&w.started_ms))
        .cloned()
        .collect();
    out.deleted_logs = deleted.into_iter().collect();

    // Body entries never change once added, only get deleted.
    let mut body: BTreeMap<&str, BodyEntry> = BTreeMap::new();
    for e in local.body.iter().chain(&remote.body) {
        body.entry(&e.id)
            .and_modify(|seen| seen.deleted |= e.deleted)
            .or_insert_with(|| e.clone());
    }
    let mut body: Vec<BodyEntry> = body.into_values().collect();
    body.sort_by(|a, b| a.at_ms.cmp(&b.at_ms).then(a.id.cmp(&b.id)));
    out.body = body;

    // Notes: the most recent edit wins, forgetting included.
    let mut notes: BTreeMap<&str, &Note> = BTreeMap::new();
    for n in local.coach.notes.iter().chain(&remote.coach.notes) {
        match notes.get(n.id.as_str()) {
            Some(seen) if seen.updated_ms >= n.updated_ms => {}
            _ => {
                notes.insert(&n.id, n);
            }
        }
    }
    let mut notes: Vec<Note> = notes.into_values().cloned().collect();
    notes.sort_by(|a, b| a.updated_ms.cmp(&b.updated_ms).then(a.id.cmp(&b.id)));
    out.coach.notes = notes;
    out.coach.prune(now_ms);

    let mut chat: BTreeMap<&str, &ChatMessage> = BTreeMap::new();
    for m in local.coach.chat.iter().chain(&remote.coach.chat) {
        chat.entry(&m.id).or_insert(m);
    }
    let mut chat: Vec<ChatMessage> = chat.into_values().cloned().collect();
    chat.sort_by(|a, b| a.at_ms.cmp(&b.at_ms).then(a.id.cmp(&b.id)));
    let extra = chat.len().saturating_sub(MAX_CHAT);
    chat.drain(..extra);
    out.coach.chat = chat;
    // Applied on either phone means applied.
    for id in local.coach.applied.iter().chain(&remote.coach.applied) {
        out.coach.mark_applied(id);
    }
    out.coach.drop_stale_applied();

    out.updated_ms = local.updated_ms.max(remote.updated_ms);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::WorkoutLog;
    use crate::program::{Goal, Settings};

    const DAY: i64 = 24 * 60 * 60 * 1000;

    fn workout(started_ms: i64, name: &str) -> WorkoutLog {
        WorkoutLog {
            started_ms,
            session_index: 0,
            session_name: name.into(),
            exercises: Vec::new(),
            readiness: None,
            deload: false,
            edited_ms: 0,
            warmed_up: false,
        }
    }

    fn note(id: &str, text: &str, at: i64) -> Note {
        Note {
            id: id.into(),
            text: text.into(),
            updated_ms: at,
            deleted: false,
        }
    }

    fn msg(id: &str, at_ms: i64, text: &str) -> ChatMessage {
        ChatMessage {
            id: id.into(),
            at_ms,
            from: Speaker::Athlete,
            text: text.into(),
        }
    }

    fn ids(n: &[Note]) -> Vec<(&str, bool)> {
        n.iter().map(|n| (n.id.as_str(), n.deleted)).collect()
    }

    #[test]
    fn workouts_from_both_devices_are_kept_in_order() {
        let a = AppData {
            logs: vec![workout(1, "A1"), workout(3, "A3")],
            ..AppData::default()
        };
        let b = AppData {
            logs: vec![workout(2, "B2"), workout(3, "B3")],
            updated_ms: 10,
            ..AppData::default()
        };
        let m = merge(&a, &b, 100);
        let names: Vec<_> = m.logs.iter().map(|w| w.session_name.as_str()).collect();
        // Same start time on both: the copy changed last (b) wins.
        assert_eq!(names, ["A1", "B2", "B3"]);
    }

    #[test]
    fn an_edited_workout_beats_the_old_copy_and_a_deleted_one_stays_gone() {
        let a = AppData {
            logs: vec![
                workout(1, "Upper A"),
                workout(2, "Lower A"),
                workout(3, "Upper B"),
            ],
            updated_ms: 50,
            ..AppData::default()
        };
        // The other phone renamed one workout and deleted another, but its
        // settings are older, so it isn't the base copy.
        let mut b = a.clone();
        b.updated_ms = 10;
        b.logs[0].session_name = "Upper A, edited".into();
        b.logs[0].edited_ms = 20;
        b.delete_log(2);
        for m in [merge(&a, &b, 100), merge(&b, &a, 100)] {
            let names: Vec<_> = m.logs.iter().map(|w| w.session_name.as_str()).collect();
            assert_eq!(names, ["Upper A, edited", "Upper B"]);
            assert_eq!(m.deleted_logs, [2]);
        }
    }

    #[test]
    fn body_entries_from_both_phones_are_kept_and_deletes_win() {
        use crate::body::{BodyEntry, Measure};
        let entry = |id: &str, at_ms: i64| BodyEntry {
            id: id.into(),
            at_ms,
            measure: Measure::Bodyweight,
            value: 80.0,
            deleted: false,
        };
        let mut a = AppData::default();
        a.add_body(entry("x", 2));
        a.add_body(entry("y", 3));
        let mut b = a.clone();
        b.add_body(entry("z", 1));
        a.delete_body("x");
        for m in [merge(&a, &b, 10), merge(&b, &a, 10)] {
            let ids: Vec<_> = m.body.iter().map(|e| (e.id.as_str(), e.deleted)).collect();
            assert_eq!(ids, [("z", false), ("x", true), ("y", false)]);
        }
    }

    #[test]
    fn settings_come_from_the_copy_changed_last() {
        let mut a = AppData::default();
        a.settings.goal = Goal::Strength;
        a.updated_ms = 50;
        let b = AppData {
            settings: Settings {
                days: 3,
                ..Settings::default()
            },
            updated_ms: 40,
            ..AppData::default()
        };
        let m = merge(&a, &b, 100);
        assert_eq!(m.settings.goal, Goal::Strength);
        assert_eq!(m.settings.days, Settings::default().days);
        assert_eq!(m.updated_ms, 50);
        assert_eq!(merge(&b, &a, 100).settings.goal, Goal::Strength);
    }

    #[test]
    fn a_new_phone_takes_everything_from_the_backup() {
        let cloud = AppData {
            logs: vec![workout(5, "Upper A")],
            coach: CoachMemory {
                notes: vec![note("n1", "Left knee sore on squats", 5)],
                chat: vec![msg("m1", 5, "hi")],
                applied: vec!["m1".into()],
            },
            next_session: 2,
            updated_ms: 5,
            ..AppData::default()
        };
        let m = merge(&AppData::default(), &cloud, 10);
        assert_eq!(m, cloud);
    }

    #[test]
    fn forgetting_a_note_survives_an_older_copy() {
        let mut a = AppData::default();
        a.coach.notes = vec![note("n1", "Knee sore", 1)];
        let mut b = a.clone();
        b.coach.forget_note("n1", 5);
        assert_eq!(ids(&merge(&a, &b, 10).coach.notes), [("n1", true)]);
        assert_eq!(ids(&merge(&b, &a, 10).coach.notes), [("n1", true)]);
    }

    #[test]
    fn chat_from_both_devices_is_kept_once_in_time_order() {
        let mut a = AppData::default();
        a.coach.chat = vec![msg("x", 1, "one"), msg("y", 3, "three")];
        let mut b = AppData::default();
        b.coach.chat = vec![msg("x", 1, "one"), msg("z", 2, "two")];
        let m = merge(&a, &b, 10);
        let texts: Vec<_> = m.coach.chat.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(texts, ["one", "two", "three"]);
    }

    #[test]
    fn a_change_applied_on_either_phone_stays_applied() {
        let mut a = AppData::default();
        a.coach.chat = vec![msg("x", 1, "Two days?"), msg("y", 2, "<change>{}</change>")];
        let mut b = a.clone();
        b.coach.mark_applied("y");
        assert!(merge(&a, &b, 10).coach.is_applied("y"));
        assert!(merge(&b, &a, 10).coach.is_applied("y"));
        // A mark for a message that is gone goes too.
        b.coach.mark_applied("gone");
        assert_eq!(merge(&a, &b, 10).coach.applied, ["y"]);
    }

    #[test]
    fn merging_a_copy_with_itself_changes_nothing() {
        let a = AppData {
            logs: vec![workout(1, "A")],
            coach: CoachMemory {
                notes: vec![note("n1", "x", 1)],
                chat: vec![msg("m", 1, "hi")],
                applied: Vec::new(),
            },
            updated_ms: 7,
            ..AppData::default()
        };
        assert_eq!(merge(&a, &a, 10), a);
    }

    #[test]
    fn apply_notes_keeps_ids_forgets_dropped_and_adds_new() {
        let mut m = CoachMemory {
            notes: vec![note("a", "Knee sore", 1), note("b", "Trains mornings", 1)],
            chat: Vec::new(),
            applied: Vec::new(),
        };
        let mut n = 0;
        let mut next = || {
            n += 1;
            format!("new{n}")
        };
        m.apply_notes(
            &[
                "Trains mornings".into(),
                " Prefers dumbbells ".into(),
                "".into(),
            ],
            9,
            &mut next,
        );
        let live: Vec<_> = m
            .live_notes()
            .map(|n| (n.id.as_str(), n.text.as_str()))
            .collect();
        assert_eq!(
            live,
            [("b", "Trains mornings"), ("new1", "Prefers dumbbells")]
        );
        assert_eq!(ids(&m.notes)[0], ("a", true));
    }

    #[test]
    fn apply_notes_caps_count_and_length() {
        let mut m = CoachMemory::default();
        let texts: Vec<String> = (0..60)
            .map(|i| format!("{i} {}", "x".repeat(300)))
            .collect();
        let mut n = 0;
        m.apply_notes(&texts, 1, &mut || {
            n += 1;
            n.to_string()
        });
        assert_eq!(m.live_notes().count(), MAX_NOTES);
        assert!(m.live_notes().all(|n| n.text.chars().count() <= NOTE_CHARS));
    }

    #[test]
    fn old_forgotten_notes_are_dropped() {
        let mut m = CoachMemory {
            notes: vec![note("a", "x", 0)],
            chat: Vec::new(),
            applied: Vec::new(),
        };
        m.forget_note("a", DAY);
        m.apply_notes(&[], 100 * DAY, &mut || "n".into());
        assert!(m.notes.is_empty());
    }

    #[test]
    fn chat_keeps_the_newest_messages() {
        let mut m = CoachMemory::default();
        for i in 0..(MAX_CHAT as i64 + 5) {
            m.add_message(msg(&i.to_string(), i, "x"));
        }
        assert_eq!(m.chat.len(), MAX_CHAT);
        assert_eq!(m.chat[0].id, "5");
    }
}
