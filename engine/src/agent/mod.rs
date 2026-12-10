//! The agentic coach, run on the phone: a router picks the intent, a
//! specialist answers using tools the engine runs, and checks review the
//! draft. The Worker's `/agent` route holds the prompts and tool schemas and
//! makes one model call per step (worker/src/agent.js).

pub mod card;
pub mod lint;
pub mod tools;

/// What the athlete's message is about. Each has its own prompt and tools on
/// the Worker, and review and check-in add to the athlete card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
