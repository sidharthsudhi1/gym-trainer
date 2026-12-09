//! The general warm-up before every workout: easy cardio, then up to three
//! moves through a full range for the day's lifts. It follows the order
//! the research recommends (light aerobic work, then dynamic moves, then
//! the lift itself) and avoids long held stretches.

use crate::catalog::{Pattern, exercise};

#[derive(Debug, PartialEq)]
pub struct Move {
    pub id: &'static str,
    pub name: &'static str,
    /// How much, e.g. "5 min" or "10 each way, each leg".
    pub dose: &'static str,
    /// Roughly how long it takes.
    pub minutes: u32,
    pub cues: &'static [&'static str],
}

const CARDIO: Move = Move {
    id: "easy-cardio",
    name: "Easy cardio",
    dose: "5 min",
    minutes: 5,
    cues: &[
        "Bike, rower, cross-trainer or a brisk walk; at home, march on the spot.",
        "Keep it easy: you can still talk in full sentences.",
        "Stop when you feel warm and breathe a little faster, not tired.",
    ],
};

const LEG_SWINGS: Move = Move {
    id: "leg-swings",
    name: "Leg swings",
    dose: "10 each way, each leg",
    minutes: 1,
    cues: &[
        "Hold something for balance and stand tall.",
        "Swing one leg forward and back, then side to side, a little higher each time.",
        "Keep it smooth and controlled; don't kick.",
    ],
};

const ARM_CIRCLES: Move = Move {
    id: "arm-circles",
    name: "Arm circles",
    dose: "10 forwards, 10 back",
    minutes: 1,
    cues: &[
        "Arms straight out to the sides, shoulders down.",
        "Start with small circles and let them grow into big ones.",
        "Go forwards, then backwards.",
    ],
};

const SQUAT: Move = Move {
    id: "bodyweight-squat",
    name: "Bodyweight squat",
    dose: "10 reps",
    minutes: 1,
    cues: &[
        "Feet about shoulder width, arms out in front.",
        "Sit down between your heels as deep as is comfortable, chest up.",
        "Stand up at an easy pace and repeat.",
    ],
};

const HINGE: Move = Move {
    id: "hip-hinge",
    name: "Hip hinge",
    dose: "10 reps",
    minutes: 1,
    cues: &[
        "Hands on your hips, knees soft.",
        "Push your hips back until you feel your hamstrings stretch, back flat.",
        "Squeeze your glutes to stand tall.",
    ],
};

const INCLINE_PUSH_UP: Move = Move {
    id: "incline-push-up",
    name: "Incline push-up",
    dose: "8 reps",
    minutes: 1,
    cues: &[
        "Hands on a bench or wall, a little wider than your shoulders.",
        "Body in a straight line; lower your chest towards your hands.",
        "Push back up at an easy pace.",
    ],
};

const ARM_SWINGS: Move = Move {
    id: "arm-swings",
    name: "Arm swings",
    dose: "10 reps",
    minutes: 1,
    cues: &[
        "Stand tall with your arms out in front.",
        "Swing them wide open, then cross them in front of your chest.",
        "Let the range grow with each swing; shoulders stay down.",
    ],
};

/// Every move, for lookups by id.
pub const ALL: [&Move; 7] = [
    &CARDIO,
    &LEG_SWINGS,
    &ARM_CIRCLES,
    &SQUAT,
    &HINGE,
    &INCLINE_PUSH_UP,
    &ARM_SWINGS,
];

/// No more than this many moves after the cardio.
const MOVES: usize = 3;

pub fn find(id: &str) -> Option<&'static Move> {
    ALL.into_iter().find(|m| m.id == id)
}

fn lower(p: Pattern) -> bool {
    use Pattern::*;
    matches!(
        p,
        Squat | Hinge | HipThrust | LegCurl | LegExtension | CalfRaise
    )
}

fn upper(p: Pattern) -> bool {
    !lower(p) && p != Pattern::Core
}

/// A bodyweight rehearsal of the pattern, where one fits.
fn rehearsal(p: Pattern) -> Option<&'static Move> {
    use Pattern::*;
    match p {
        Squat | LegExtension => Some(&SQUAT),
        Hinge | HipThrust | LegCurl => Some(&HINGE),
        HorizontalPush | ChestFly | TricepsExtension => Some(&INCLINE_PUSH_UP),
        VerticalPull | HorizontalPull | RearDelt | Curl => Some(&ARM_SWINGS),
        VerticalPush | LateralRaise | CalfRaise | Core => None,
    }
}

/// The warm-up for a session, given its exercise ids in order: easy cardio,
/// leg swings if it trains the legs, arm circles if it trains the upper
/// body, then rehearsals of its first patterns, up to three moves.
pub fn warm_up<'a>(exercise_ids: impl IntoIterator<Item = &'a str>) -> Vec<&'static Move> {
    let patterns: Vec<Pattern> = exercise_ids
        .into_iter()
        .filter_map(|id| exercise(id).map(|e| e.pattern))
        .collect();
    let mut moves: Vec<&'static Move> = Vec::new();
    if patterns.iter().any(|&p| lower(p)) {
        moves.push(&LEG_SWINGS);
    }
    if patterns.iter().any(|&p| upper(p)) {
        moves.push(&ARM_CIRCLES);
    }
    for m in patterns.into_iter().filter_map(rehearsal) {
        if moves.len() == MOVES {
            break;
        }
        if !moves.contains(&m) {
            moves.push(m);
        }
    }
    std::iter::once(&CARDIO).chain(moves).collect()
}

/// About how long the warm-up takes.
pub fn minutes(moves: &[&Move]) -> u32 {
    moves.iter().map(|m| m.minutes).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(session: &[&str]) -> Vec<&'static str> {
        warm_up(session.iter().copied())
            .into_iter()
            .map(|m| m.id)
            .collect()
    }

    #[test]
    fn an_upper_day_rehearses_its_first_push_and_pull() {
        let upper = [
            "bench-press",
            "lat-pulldown",
            "seated-cable-row",
            "overhead-press",
        ];
        assert_eq!(
            ids(&upper),
            [
                "easy-cardio",
                "arm-circles",
                "incline-push-up",
                "arm-swings"
            ]
        );
    }

    #[test]
    fn a_lower_day_warms_the_legs_and_both_patterns() {
        let lower = [
            "back-squat",
            "romanian-deadlift",
            "leg-extension",
            "standing-calf-raise",
        ];
        assert_eq!(
            ids(&lower),
            ["easy-cardio", "leg-swings", "bodyweight-squat", "hip-hinge"]
        );
    }

    #[test]
    fn a_full_body_day_covers_legs_and_arms_in_three_moves() {
        let full = [
            "back-squat",
            "bench-press",
            "barbell-row",
            "romanian-deadlift",
        ];
        assert_eq!(
            ids(&full),
            [
                "easy-cardio",
                "leg-swings",
                "arm-circles",
                "bodyweight-squat"
            ]
        );
    }

    #[test]
    fn cardio_always_comes_first_and_takes_most_of_the_time() {
        assert_eq!(ids(&["crunch"]), ["easy-cardio"]);
        assert_eq!(ids(&[]), ["easy-cardio"]);
        let moves = warm_up(["bench-press", "lat-pulldown"]);
        assert_eq!(minutes(&moves), 8);
    }

    #[test]
    fn every_move_can_be_found_and_has_cues() {
        for m in ALL {
            assert_eq!(find(m.id), Some(m));
            assert!(m.cues.len() >= 2, "{}", m.id);
            assert!(
                exercise(m.id).is_none(),
                "{} clashes with an exercise",
                m.id
            );
        }
        assert_eq!(find("bench-press"), None);
    }
}
