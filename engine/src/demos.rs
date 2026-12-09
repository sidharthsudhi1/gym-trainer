//! One demo video per exercise and warm-up move, as a YouTube video id.
//! Each was chosen by hand and checked to exist and to allow embedding: for
//! exercises, a short clip from Renaissance Periodization's exercise library
//! where one shows the same movement, otherwise a short form tutorial from
//! another coach.

pub fn demo(id: &str) -> Option<&'static str> {
    Some(match id {
        "back-squat" => "i7J5h7BJ07g",
        "leg-press" => "yZmx_Ac3880",
        "hack-squat" => "rYgNArpwE7E",
        "bulgarian-split-squat" => "Fmjj7wFJWRE",
        "goblet-squat" => "gCESNsDsbqk",
        "split-squat" => "jNihW0WDIL4",
        "romanian-deadlift" => "_oyxCn2iSjU",
        "db-romanian-deadlift" => "cYKYGwcg0U8",
        "deadlift" => "AweC3UaM14o",
        "single-leg-rdl" => "GoKjrvJi-Iw",
        "hip-thrust" | "db-hip-thrust" => "EF7jXP17DPE",
        "cable-pull-through" => "pv8e6OSyETE",
        "glute-bridge" => "PhTDzR0TpZs",
        "seated-leg-curl" => "Orxowest56U",
        "lying-leg-curl" => "n5WDXD_mpVY",
        "slider-leg-curl" => "e17hjjvQLQQ",
        "leg-extension" => "m0FOpMEgero",
        "bench-press" => "gMgvBspQ9lk",
        "incline-db-press" => "5CECBjd7HLQ",
        "machine-chest-press" => "NwzUje3z0qY",
        "db-bench-press" => "YQ2s_Y7g5Qk",
        "push-up" => "mm6_WcoCVTA",
        "cable-fly" => "4mfLHnFL0Uw",
        "pec-deck" => "O-OBCfyh9Fw",
        "db-fly" => "JFm8KbhjibM",
        "overhead-press" => "G2qpTG1Eh40",
        "db-shoulder-press" => "HzIiNhHhhtA",
        "machine-shoulder-press" => "WvLMauqrnK8",
        "pike-push-up" => "XckEEwa1BPI",
        "lat-pulldown" => "EUIri47Epcg",
        "pull-up" => "iWpoegdfgtc",
        "seated-cable-row" => "UCXxvVItLoM",
        "chest-supported-row" => "tZUYS7X50so",
        "barbell-row" => "6FZHJGzMFEc",
        "one-arm-db-row" => "DMo3HJoawrU",
        "doorway-row" => "r8NzhNe9Res",
        "db-lateral-raise" => "OuG1smZTsQQ",
        "cable-lateral-raise" => "lq7eLC30b9w",
        "machine-lateral-raise" => "0o07iGKUarI",
        "reverse-pec-deck" => "5YK4bgzXDp0",
        "face-pull" => "-MODnZdnmAQ",
        "db-rear-delt-fly" => "34gVHrkaiz0",
        "db-curl" => "iixND1P2lik",
        "cable-curl" => "opFVuRi_3b8",
        "incline-db-curl" => "aTYlqC_JacQ",
        "barbell-curl" => "JnLFSFurrqQ",
        "overhead-cable-extension" => "kqidUIf1eJE",
        "cable-pushdown" => "6Fzep104f0s",
        "db-overhead-extension" => "-Vyt2QdsR7E",
        "bench-dip" => "c3ZGl4pAwZ4",
        "diamond-push-up" => "J0DnG1_S92I",
        "standing-calf-raise" => "N3awlEyTY98",
        "leg-press-calf-raise" => "KxEYX_cuesM",
        "db-calf-raise" => "wxwY7GXxL4k",
        "single-leg-calf-raise" => "_gEx2ijsmNM",
        "cable-crunch" => "6GMKPQVERzw",
        "hanging-knee-raise" => "RD_A-Z15ER4",
        "crunch" => "NGRKFMKhF8s",
        // Warm-up moves. Easy cardio needs no demo.
        "leg-swings" => "difYoBtZi2s",
        "arm-circles" => "ndmSvkEdNQQ",
        "bodyweight-squat" => "l83R5PblSMA",
        "hip-hinge" => "2W_gXhut5S8",
        "incline-push-up" => "yAbg3_pJKvw",
        "arm-swings" => "Y06u2ntGxwc",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::demo;
    use crate::catalog::CATALOG;
    use crate::warmup;

    #[test]
    fn every_exercise_and_warm_up_move_has_a_well_formed_video_id() {
        let moves = warmup::ALL
            .iter()
            .map(|m| m.id)
            .filter(|&id| id != "easy-cardio");
        for name in CATALOG.iter().map(|e| e.id).chain(moves) {
            let id = demo(name).unwrap_or_else(|| panic!("no demo for {name}"));
            assert_eq!(id.len(), 11, "{name}");
            assert!(
                id.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
                "{name}"
            );
        }
        assert_eq!(demo("not-an-exercise"), None);
    }
}
