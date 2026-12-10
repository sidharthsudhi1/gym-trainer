//! The agentic coach, run on the phone: a router picks the intent, a
//! specialist answers using tools the engine runs, and checks review the
//! draft. The Worker's `/agent` route holds the prompts and tool schemas and
//! makes one model call per step (worker/src/agent.js).

pub mod card;
pub mod lint;
pub mod tools;
pub mod turn;

use serde::{Deserialize, Serialize};

/// What the athlete's message is about. Each has its own prompt and tools on
/// the Worker, and review and check-in add to the athlete card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Intent {
    /// Questions about training, the rules or their data.
    Ask,
    /// Days or time, equipment, pain, swaps, deloads, blocks, plan settings.
    Change,
    /// The "Review my last workout" button.
    Review,
    /// The weekly check-in button.
    Checkin,
    /// Thanks, greetings, off-topic.
    Chat,
}

impl Intent {
    pub const ALL: [Intent; 5] = [
        Intent::Ask,
        Intent::Change,
        Intent::Review,
        Intent::Checkin,
        Intent::Chat,
    ];
}

/// How the athlete asked: by typing, or with the review or check-in button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Chat,
    Review,
    Checkin,
}

impl Mode {
    /// The name the Worker's `/coach` route takes.
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Chat => "chat",
            Mode::Review => "review",
            Mode::Checkin => "checkin",
        }
    }
}
