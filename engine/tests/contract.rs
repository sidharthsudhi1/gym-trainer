//! The contract between the engine and the Worker's `/agent` route, in
//! `contract/agent/`. The Worker's tests read the same files.

use engine::catalog::{Equipment, Joint, Muscle};
use engine::change::parse;
use serde_json::{Value, json};

const NAMES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../contract/agent/names.json");

/// The kinds of change and the goals `parse` reads, as the coach writes them.
const KINDS: [&str; 5] = ["week", "plan", "swap", "deload", "new block"];
const GOALS: [&str; 2] = ["muscle", "strength"];

/// The names the Worker's `propose_change` schema may offer.
fn names() -> Value {
    json!({
        "kinds": KINDS,
        "goals": GOALS,
        "equipment": Equipment::ALL.map(Equipment::name),
        "muscles": Muscle::ALL.map(Muscle::name),
        "joints": Joint::ALL.map(Joint::name),
    })
}

#[test]
fn names_json_is_up_to_date() {
    let want = names();
    if std::env::var_os("UPDATE_CONTRACT").is_some() {
        std::fs::write(NAMES, serde_json::to_string_pretty(&want).unwrap() + "\n").unwrap();
    }
    let have: Value = std::fs::read_to_string(NAMES)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    assert_eq!(
        have, want,
        "contract/agent/names.json is out of date: rerun with UPDATE_CONTRACT=1"
    );
}

#[test]
fn every_name_in_the_contract_is_one_the_engine_reads() {
    for kind in KINDS {
        let read = parse(&json!({ "change": kind }).to_string());
        assert!(
            !read.as_ref().is_err_and(|e| e.contains("unknown kind")),
            "{kind}: {read:?}"
        );
    }
    for goal in GOALS {
        let read = parse(&json!({ "change": "plan", "goal": goal }).to_string());
        assert!(read.is_ok(), "{goal}: {read:?}");
    }
    let all = json!({
        "change": "plan",
        "equipment": Equipment::ALL.map(Equipment::name),
        "focus": Muscle::ALL.map(Muscle::name),
        "spare": Joint::ALL.map(Joint::name),
    });
    let read = parse(&all.to_string());
    assert!(read.is_ok(), "{read:?}");
}
