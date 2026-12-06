//! Form cues: two or three short reminders per exercise, shown on the
//! workout screen. They cover setup and the points most often got wrong.

/// The cues for an exercise, or none for an unknown id.
pub fn cues(id: &str) -> &'static [&'static str] {
    match id {
        "back-squat" => &[
            "Bar on your upper back, feet about shoulder width, toes slightly out.",
            "Brace your trunk, then sit down between your hips with knees tracking over your toes.",
            "Go as deep as you can keep a neutral back, then drive up through the whole foot.",
        ],
        "leg-press" => &[
            "Feet mid-platform, shoulder width; lower back stays on the pad.",
            "Lower until your knees are near your chest, without your hips rolling up.",
            "Press through the whole foot and stop just short of locking your knees.",
        ],
        "hack-squat" => &[
            "Back and shoulders flat on the pad, feet shoulder width.",
            "Lower under control until your thighs pass parallel, knees over toes.",
            "Drive up through mid-foot without locking out hard.",
        ],
        "bulgarian-split-squat" => &[
            "Rear foot laces-down on the bench, front foot far enough forward to drop straight down.",
            "Lower until the back knee nearly touches the floor, torso slightly forward.",
            "Push through the front foot; do every rep on one side, then switch.",
        ],
        "goblet-squat" => &[
            "Hold the dumbbell against your chest, elbows pointing down.",
            "Sit down between your heels with your chest up and knees out.",
            "Stand by pushing the floor away, keeping the weight close.",
        ],
        "split-squat" => &[
            "Long stance, both feet pointing forward, torso upright.",
            "Drop the back knee straight down toward the floor.",
            "Push through the front heel to stand; do every rep on one side, then switch.",
        ],
        "romanian-deadlift" => &[
            "Start standing with the bar, soft knees, shoulders back.",
            "Push your hips back and slide the bar down your thighs, back flat.",
            "Stop when your hamstrings are fully stretched, then squeeze your glutes to stand.",
        ],
        "db-romanian-deadlift" => &[
            "Dumbbells in front of your thighs, soft knees.",
            "Hinge at the hips, keeping the weights close to your legs and your back flat.",
            "Lower until you feel a strong hamstring stretch, then drive your hips forward.",
        ],
        "deadlift" => &[
            "Bar over mid-foot, shins close, grip just outside your legs.",
            "Pull the slack out of the bar and brace before it leaves the floor.",
            "Push the floor away, keep the bar against your legs, and finish tall without leaning back.",
        ],
        "single-leg-rdl" => &[
            "Stand on one leg with a soft knee; reach the other leg back.",
            "Hinge until your torso is near level, hips square to the floor.",
            "Use a wall or rail for balance if you need it; the stretch matters more than balance.",
        ],
        "hip-thrust" => &[
            "Upper back on the bench edge, bar padded over your hips, feet flat.",
            "Tuck your chin and ribs, then drive your hips up until your body is level.",
            "Pause and squeeze your glutes at the top; don't arch your lower back.",
        ],
        "db-hip-thrust" => &[
            "Upper back on the bench, dumbbell held on your hips.",
            "Drive through your heels until your hips are level with your shoulders.",
            "Pause at the top and keep your ribs down.",
        ],
        "cable-pull-through" => &[
            "Face away from a low cable, rope between your legs.",
            "Hinge back with a flat back and soft knees until your hamstrings stretch.",
            "Snap your hips forward and squeeze your glutes; arms just hold on.",
        ],
        "glute-bridge" => &[
            "Lie on your back, knees bent, heels close to your hips.",
            "Drive through your heels and lift your hips until your body is straight.",
            "Hold a second at the top; slow the way down.",
        ],
        "seated-leg-curl" => &[
            "Knees lined up with the machine's pivot, thigh pad snug.",
            "Lean your torso slightly forward for a bigger hamstring stretch.",
            "Curl all the way, then control the pad back up.",
        ],
        "lying-leg-curl" => &[
            "Knees just off the bench edge, hips pressed into the pad.",
            "Curl the pad toward your glutes without lifting your hips.",
            "Lower slowly to a full stretch.",
        ],
        "slider-leg-curl" => &[
            "Lie on your back, heels on sliders or a towel, hips lifted.",
            "Pull your heels toward you while keeping your hips up.",
            "Slide back out slowly; drop your hips only between sets.",
        ],
        "leg-extension" => &[
            "Knees lined up with the pivot, pad on the front of your ankles.",
            "Straighten your legs fully and squeeze your quads at the top.",
            "Lower under control to a full bend.",
        ],
        "bench-press" => &[
            "Eyes under the bar, shoulder blades pulled back and down, feet planted.",
            "Lower the bar to your lower chest with your forearms vertical.",
            "Press up and slightly back over your shoulders; keep your glutes on the bench.",
        ],
        "incline-db-press" => &[
            "Bench at 30 to 45 degrees, shoulder blades back.",
            "Lower the dumbbells to the sides of your upper chest, elbows about 45 degrees out.",
            "Press up and slightly in without clanging them together.",
        ],
        "machine-chest-press" => &[
            "Seat height so the handles line up with mid-chest.",
            "Shoulder blades back against the pad as you press.",
            "Let the handles come back to a full stretch each rep.",
        ],
        "db-bench-press" => &[
            "Kick the dumbbells up from your knees as you lie back.",
            "Lower them to chest level, elbows about 45 degrees from your body.",
            "Press up over your shoulders, keeping your shoulder blades back.",
        ],
        "push-up" => &[
            "Hands a little wider than your shoulders, body in one straight line.",
            "Lower until your chest nearly touches the floor, elbows about 45 degrees out.",
            "Push back up without letting your hips sag; raise your hands on a bench to make it easier.",
        ],
        "cable-fly" => &[
            "Stand in a split stance, slight bend in the elbows that doesn't change.",
            "Open your arms to a deep chest stretch.",
            "Bring your hands together in a hugging arc and squeeze.",
        ],
        "pec-deck" => &[
            "Seat height so the handles are at chest level.",
            "Keep your chest up and elbows slightly bent.",
            "Let the arms open to a full stretch, then squeeze them together.",
        ],
        "db-fly" => &[
            "Lie flat, dumbbells over your chest, elbows slightly bent.",
            "Lower in a wide arc until you feel a chest stretch, no deeper than shoulder level.",
            "Bring them back up along the same arc.",
        ],
        "overhead-press" => &[
            "Bar on your front shoulders, grip just outside them, glutes and abs tight.",
            "Press straight up, moving your head back out of the way.",
            "Finish with the bar over your mid-foot and your head through; don't lean back.",
        ],
        "db-shoulder-press" => &[
            "Seated or standing, dumbbells at shoulder height, palms forward.",
            "Press up and slightly in until your arms are straight.",
            "Lower to ear level or below with control.",
        ],
        "machine-shoulder-press" => &[
            "Seat height so the handles start at shoulder level.",
            "Back flat against the pad; press without shrugging.",
            "Lower until the handles are back at shoulder level.",
        ],
        "pike-push-up" => &[
            "Hips high, hands shoulder width, body in an upside-down V.",
            "Lower the top of your head toward the floor between your hands.",
            "Push back up; raise your feet on a bench to make it harder.",
        ],
        "lat-pulldown" => &[
            "Thighs under the pads, grip a little wider than your shoulders.",
            "Pull your elbows down toward your sides, chest up.",
            "Let your arms straighten fully at the top for the stretch.",
        ],
        "pull-up" => &[
            "Hang with straight arms, hands just wider than your shoulders.",
            "Pull your elbows down until your chin clears the bar.",
            "Lower all the way; use a band or a slow lowering if you can't do the reps yet.",
        ],
        "seated-cable-row" => &[
            "Sit tall, slight knee bend, chest up.",
            "Pull the handle to your stomach, driving your elbows back.",
            "Let your shoulders reach forward on the way back without rounding your lower back.",
        ],
        "chest-supported-row" => &[
            "Chest on an incline bench, dumbbells hanging straight down.",
            "Row your elbows back toward your hips.",
            "Lower to a full stretch; keep your chest on the pad.",
        ],
        "barbell-row" => &[
            "Hinge to about 45 degrees with a flat back, bar hanging at your knees.",
            "Pull the bar to your lower ribs, elbows back.",
            "Lower under control and keep your torso angle; no jerking.",
        ],
        "one-arm-db-row" => &[
            "One hand and knee on the bench, back flat.",
            "Pull the dumbbell toward your hip, elbow close to your side.",
            "Lower until your arm is straight and your shoulder stretches.",
        ],
        "doorway-row" => &[
            "Hold both sides of a sturdy door frame, feet close to the threshold.",
            "Lean back with straight arms, body in a line.",
            "Pull your chest to the frame by driving your elbows back; walk your feet in to make it harder.",
        ],
        "db-lateral-raise" => &[
            "Slight lean forward, soft elbows, dumbbells at your sides.",
            "Raise your arms out to the side until they're level with your shoulders.",
            "Lead with your elbows and lower slowly; no swinging.",
        ],
        "cable-lateral-raise" => &[
            "Stand side-on to a low cable, handle in the far hand.",
            "Raise your arm out to shoulder height, elbow soft.",
            "Lower slowly; the cable keeps tension at the bottom.",
        ],
        "machine-lateral-raise" => &[
            "Seat height so your shoulders line up with the pivot.",
            "Push out through your elbows to shoulder height.",
            "Lower with control; don't shrug.",
        ],
        "reverse-pec-deck" => &[
            "Face the pad, handles at shoulder height.",
            "Sweep your arms back in a wide arc, elbows soft.",
            "Stop when your arms line up with your body; no shrugging.",
        ],
        "face-pull" => &[
            "Rope at upper-chest height or higher, thumbs toward you.",
            "Pull toward your face, splitting the rope and driving your elbows out and back.",
            "Finish with your hands beside your ears; lower slowly.",
        ],
        "db-rear-delt-fly" => &[
            "Hinge forward with a flat back, dumbbells hanging below your chest.",
            "Raise your arms out to the side, elbows soft, pinkies slightly up.",
            "Keep it light and slow; the rear delts are small.",
        ],
        "db-curl" => &[
            "Elbows pinned at your sides, palms forward.",
            "Curl up without swinging your shoulders forward.",
            "Lower all the way until your arms are straight.",
        ],
        "cable-curl" => &[
            "Stand close to a low cable, elbows at your sides.",
            "Curl up and squeeze, keeping your elbows still.",
            "Lower slowly to straight arms.",
        ],
        "incline-db-curl" => &[
            "Bench at 45 to 60 degrees, arms hanging straight down behind your body.",
            "Curl without letting your elbows drift forward.",
            "Lower all the way for the stretch.",
        ],
        "barbell-curl" => &[
            "Shoulder-width grip, elbows at your sides.",
            "Curl the bar up without leaning back.",
            "Lower under control to straight arms.",
        ],
        "overhead-cable-extension" => &[
            "Face away from the cable, rope behind your head, elbows pointing forward.",
            "Straighten your arms fully overhead.",
            "Let the rope come back for a deep stretch; elbows stay put.",
        ],
        "cable-pushdown" => &[
            "Elbows pinned at your sides, slight forward lean.",
            "Push down until your arms are straight and squeeze.",
            "Let your forearms come up past level; upper arms don't move.",
        ],
        "db-overhead-extension" => &[
            "Hold one dumbbell overhead with both hands, elbows pointing forward.",
            "Lower it behind your head until your triceps stretch.",
            "Straighten your arms without flaring your elbows.",
        ],
        "bench-dip" => &[
            "Hands on the bench edge behind you, legs out in front.",
            "Lower until your upper arms are about level, shoulders down and back.",
            "Push back up; stop short if your shoulders complain.",
        ],
        "diamond-push-up" => &[
            "Hands close together under your chest, body straight.",
            "Lower with your elbows tucked along your sides.",
            "Push back up; drop to your knees to make it easier.",
        ],
        "standing-calf-raise" => &[
            "Balls of your feet on the edge, knees straight but not locked.",
            "Lower your heels all the way and pause in the stretch.",
            "Rise as high as you can and hold for a second.",
        ],
        "leg-press-calf-raise" => &[
            "Balls of your feet on the bottom edge of the platform, knees straight.",
            "Let the platform push your toes up for a full stretch.",
            "Press through your big toes as far as you can; keep the safeties on.",
        ],
        "db-calf-raise" => &[
            "Dumbbell in one hand, ball of the same foot on a step.",
            "Lower your heel into a deep stretch and pause.",
            "Rise as high as you can; hold something for balance.",
        ],
        "single-leg-calf-raise" => &[
            "Ball of one foot on a step, hand on a wall.",
            "Lower your heel slowly and pause at the bottom.",
            "Rise all the way up; add a dumbbell once it gets easy.",
        ],
        "cable-crunch" => &[
            "Kneel facing a high cable, rope beside your head.",
            "Curl your ribs toward your hips, rounding your spine.",
            "Your hips stay still; return slowly.",
        ],
        "hanging-knee-raise" => &[
            "Hang with straight arms and still legs.",
            "Curl your knees toward your chest, tilting your pelvis up.",
            "Lower slowly without swinging.",
        ],
        "crunch" => &[
            "Lie with knees bent, hands lightly beside your head.",
            "Curl your shoulders off the floor, ribs toward hips.",
            "Don't pull on your neck; lower slowly.",
        ],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::CATALOG;

    #[test]
    fn every_exercise_has_short_cues() {
        for e in CATALOG {
            let c = cues(e.id);
            assert!((2..=3).contains(&c.len()), "{} has {} cues", e.id, c.len());
            for line in c {
                assert!(line.len() <= 110, "{}: cue too long: {line}", e.id);
                assert!(line.ends_with('.'), "{}: {line}", e.id);
            }
        }
        assert!(cues("nope").is_empty());
    }
}
