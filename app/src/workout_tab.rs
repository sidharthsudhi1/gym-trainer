//! Today: the next session, the readiness check, the workout in progress (full
//! screen, with the Tag showing the set to do or the rest left) and the
//! finish screen.

use crate::coach::{Coach, Mode, configured};
use crate::fx::{self, Confetti, fmt_int};
use crate::icons::{Icon, Svg};
use crate::sheet::Sheet;
use crate::{RestTimer, Tab, WorkoutOpen, fmt_clock, local_week, now_ms, scroll_to_top};
use engine::block::{DELOAD_ADVICE, deload_dose, deload_kg};
use engine::catalog::{Exercise, alternatives, exercise};
use engine::cues::cues;
use engine::data::AppData;
use engine::log::{
    Feel, Readiness, SetKind, SetLog, WorkoutLog, e1rm, fmt_kg, last_sets, personal_records,
    sets_done, volume_kg,
};
use engine::program::{PlannedExercise, Session, fmt_rest};
use engine::progression::{Step, next_target};
use leptos::{
    html::{Input, P},
    prelude::*,
};
use std::time::Duration;
use wasm_bindgen::JsCast;

/// What the last finished workout achieved, shown until dismissed.
#[derive(Clone)]
pub struct Summary {
    session_name: String,
    number: usize,
    minutes: i64,
    sets: usize,
    volume_kg: f32,
    records: Vec<(String, f32)>,
    /// The set behind the biggest new record: exercise, kg and reps.
    best: Option<(String, f32, u8)>,
}

/// "1st", "2nd", "3rd", "11th", "22nd".
fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// "Barbell, Bench", or "Bodyweight".
pub fn gear(ex: &Exercise) -> String {
    if ex.equipment.is_empty() {
        "Bodyweight".to_string()
    } else {
        ex.equipment
            .iter()
            .map(|q| q.name())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// "Week 3 of 6", "Deload week", or nothing for a plan without a block.
pub fn block_label(d: &AppData) -> Option<String> {
    d.block(local_week(now_ms())).map(|b| {
        if b.deload() {
            "Deload week".to_string()
        } else {
            format!("Week {} of {}", b.week, b.weeks)
        }
    })
}

/// The next target, lightened in a deload week as the workout will be.
fn target(pe: &PlannedExercise, logs: &[WorkoutLog], deload: bool) -> engine::progression::Target {
    let mut t = next_target(pe, logs);
    if deload {
        t.weight_kg = deload_kg(t.weight_kg, &pe.exercise_id);
    }
    t
}

/// "3 × 9 · 60 kg" from the progression target, or "3 × 6–10" before any history.
fn preview_dose(pe: &PlannedExercise, logs: &[WorkoutLog], deload: bool) -> String {
    let t = target(pe, logs, deload);
    match t.step {
        Step::Start => format!("{} × {}–{}", pe.sets, pe.rep_min, pe.rep_max),
        _ if t.weight_kg > 0.0 => format!("{} × {} · {} kg", pe.sets, t.reps, fmt_kg(t.weight_kg)),
        _ => format!("{} × {}", pe.sets, t.reps),
    }
}

/// The Tag's number for an exercise: "62.5 kg × 8", "12 reps", or "6–10 reps"
/// before any history. Returns the number, its unit, and the reps for loaded lifts.
fn headline(
    pe: &PlannedExercise,
    logs: &[WorkoutLog],
    deload: bool,
) -> (String, &'static str, Option<u8>) {
    let t = target(pe, logs, deload);
    match t.step {
        Step::Start => (format!("{}–{}", pe.rep_min, pe.rep_max), "reps", None),
        _ if t.weight_kg > 0.0 => (fmt_kg(t.weight_kg), "kg", Some(t.reps)),
        _ => (t.reps.to_string(), "reps", None),
    }
}

/// "62.5 kg × 8", or "8 reps" without a weight.
fn dose(kg: f32, reps: u8) -> String {
    if kg > 0.0 {
        format!("{} kg × {reps}", fmt_kg(kg))
    } else {
        format!("{reps} reps")
    }
}

fn total_sets(w: &WorkoutLog) -> usize {
    w.exercises.iter().map(|e| e.sets.len()).sum()
}

fn exercise_name(id: &str) -> &'static str {
    exercise(id).map_or("Unknown exercise", |e| e.name)
}

#[component]
pub fn WorkoutTab() -> impl IntoView {
    view! { <SessionPicker /> }
}

/// Sends a request to the coach and opens the Coach tab to show the answer.
/// Without an access code yet, the Coach tab asks for one first.
pub fn ask_coach(mode: Mode, text: &str) {
    let state = expect_context::<RwSignal<AppData>>();
    expect_context::<Coach>().ask(mode, text, state);
    expect_context::<RwSignal<Tab>>().set(Tab::Coach);
    scroll_to_top();
}

#[component]
fn SummaryCard(summary: Summary) -> impl IntoView {
    let slot = expect_context::<RwSignal<Option<Summary>>>();
    let records = (!summary.records.is_empty()).then(|| {
        let items = summary
            .records
            .iter()
            .map(|(id, best)| {
                view! {
                    <li>
                        <Svg icon=Icon::Trophy />
                        <span>{exercise_name(id)}</span>
                        <span class="muted">{format!("est. max {} kg", fmt_kg(best.round()))}</span>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="prs">{items}</ul> }
    });
    // The Tag prints the headline: the biggest new record, or what was lifted.
    let nth = format!(
        "{} · your {} workout",
        summary.session_name,
        ordinal(summary.number)
    );
    let kg = summary.volume_kg.round() as i64;
    let (big, sub) = match &summary.best {
        Some((id, w, reps)) => (
            view! {
                {fmt_kg(*w)}
                " "
                <small>"kg"</small>
                <span class="tag-x">{format!(" × {reps}")}</span>
            }
            .into_any(),
            format!("{} · new record", exercise_name(id)),
        ),
        None if kg > 0 => (
            view! {
                {fmt_int(kg)}
                " "
                <small>"kg"</small>
            }
            .into_any(),
            nth.clone(),
        ),
        None => (
            view! {
                {summary.sets}
                " "
                <small>"sets"</small>
            }
            .into_any(),
            nth.clone(),
        ),
    };
    // The rest on one line, leaving out what the Tag says and what is zero.
    let mut facts: Vec<String> = Vec::new();
    if summary.best.is_some() {
        facts.push(nth);
    }
    if summary.minutes > 0 {
        facts.push(format!("{} min", summary.minutes));
    }
    if !(summary.best.is_none() && kg == 0) {
        facts.push(match summary.sets {
            1 => "1 set".to_string(),
            n => format!("{n} sets"),
        });
    }
    if summary.best.is_some() && kg > 0 {
        facts.push(format!("{} kg", fmt_int(kg)));
    }

    view! {
        <section class="summary fade-in" aria-live="polite">
            <div class="tag">
                <h2>"Workout complete"</h2>
                <p class="tag-num">{big}</p>
                <p class="tag-sub">{sub}</p>
            </div>
            {(!facts.is_empty()).then(|| view! { <p class="summary-line">{facts.join(" · ")}</p> })}
            {records}
            {configured()
                .then(|| {
                    view! {
                        <button class="wide" on:click=move |_| ask_coach(Mode::Review, "Review my last workout.")>
                            <Svg icon=Icon::Message />
                            "Ask the coach for a review"
                        </button>
                    }
                })}
            <button class="wide" on:click=move |_| slot.set(None)>
                "Done"
            </button>
        </section>
    }
}

#[component]
fn SessionPicker() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let tab = expect_context::<RwSignal<Tab>>();
    let open = expect_context::<WorkoutOpen>();
    let summary = expect_context::<RwSignal<Option<Summary>>>();
    // The session waiting on the readiness check.
    let chosen = RwSignal::new(None::<usize>);
    let check = RwSignal::new(false);
    let sessions = move || {
        state.with(|d| {
            if let Some(w) = &d.active {
                return view! {
                    <section class="next">
                        <div class="tag">
                            <h2>{w.session_name.clone()}</h2>
                            <p class="tag-num">
                                {sets_done(w)}
                                " "
                                <small>{format!("of {} sets", total_sets(w))}</small>
                            </p>
                            <p class="tag-sub">"Workout in progress"</p>
                        </div>
                        <button
                            class="primary wide"
                            on:click=move |_| {
                                open.0.set(true);
                                scroll_to_top();
                            }
                        >
                            "Resume workout"
                        </button>
                    </section>
                }
                .into_any();
            }

            let Some(plan) = &d.plan else {
                return view! {
                    <section class="card empty">
                        <span class="empty-ico">
                            <Svg icon=Icon::Calendar />
                        </span>
                        <p>"No plan yet. Make one in the Program tab."</p>
                        <button class="primary" on:click=move |_| tab.set(Tab::Program)>
                            "Make a plan"
                        </button>
                    </section>
                }
                .into_any();
            };
            let this_week = local_week(now_ms());
            // In a deload week the cards show the lighter session that will start.
            let deload = d.block(this_week).is_some_and(|b| b.deload());
            // The coach may have changed the rest of this week.
            let changed = d.week_plan_now(this_week).map(|w| w.sessions.len());
            let shown: Vec<Session> = d
                .sessions_now(this_week)
                .iter()
                .map(|s| Session {
                    name: s.name.clone(),
                    exercises: if deload {
                        s.exercises.iter().map(deload_dose).collect()
                    } else {
                        s.exercises.clone()
                    },
                })
                .collect();
            let done = d
                .logs
                .iter()
                .filter(|w| local_week(w.started_ms) == this_week)
                .count();
            let planned = changed.map_or(plan.sessions.len(), |left| done + left);
            let progress = match block_label(d) {
                Some(block) => format!("{done} of {planned} sessions done · {block}"),
                None => format!("{done} of {planned} sessions done"),
            };
            // Monday to Sunday: days trained filled, today outlined. The
            // line under it says the same in words for screen readers.
            let weekday = |ms: i64| {
                (js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64)).get_day() + 6) % 7
            };
            let trained: Vec<u32> = d
                .logs
                .iter()
                .filter(|w| local_week(w.started_ms) == this_week)
                .map(|w| weekday(w.started_ms))
                .collect();
            let today = weekday(now_ms());
            let days = ["M", "T", "W", "T", "F", "S", "S"]
                .into_iter()
                .enumerate()
                .map(|(i, letter)| {
                    let i = i as u32;
                    view! {
                        <li class:done=trained.contains(&i) class:today=i == today>
                            {letter}
                        </li>
                    }
                })
                .collect_view();
            let week = view! {
                <section class="week">
                    <ol class="days" aria-hidden="true">{days}</ol>
                    <p class="week-meta">{progress}</p>
                </section>
            };

            let note = changed.map(|left| {
                if left == 0 {
                    view! {
                        <section class="card week-changed">
                            <p>"That's this week's sessions done. Your usual plan comes back on Monday."</p>
                        </section>
                    }
                    .into_any()
                } else {
                    view! {
                        <section class="card week-changed">
                            <p>"The coach changed the rest of this week. Your usual plan comes back on Monday."</p>
                            <button class="small" on:click=move |_| state.update(|d| d.week_plan = None)>
                                "Use my usual plan"
                            </button>
                        </section>
                    }
                    .into_any()
                }
            });
            let next_index = if changed.is_some_and(|left| left > 0) {
                0
            } else {
                d.next_session.min(shown.len().saturating_sub(1))
            };
            let cards = shown
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    // Starting goes through the readiness check first.
                    let start = move |_| {
                        fx::unlock_sound();
                        chosen.set(Some(i));
                        check.set(true);
                    };
                    let sets: u32 = s.exercises.iter().map(|pe| u32::from(pe.sets)).sum();
                    let count = s.exercises.len();
                    if i != next_index {
                        return view! {
                            <section class="card session-row">
                                <div class="session-info">
                                    <h2>{s.name.clone()}</h2>
                                    <p class="muted">
                                        {format!("{} min · {count} exercises · {sets} sets", s.minutes())}
                                    </p>
                                </div>
                                <button on:click=start>"Start"</button>
                            </section>
                        }
                        .into_any();
                    }
                    let preview = s
                        .exercises
                        .iter()
                        .map(|pe| {
                            let ex = exercise(&pe.exercise_id);
                            view! {
                                <li>
                                    <span class="ex-name">
                                        {ex.map_or("Unknown exercise", |e| e.name)}
                                        <small>{ex.map(|e| e.primary.name())}</small>
                                    </span>
                                    <span class="muted">{preview_dose(pe, &d.logs, deload)}</span>
                                </li>
                            }
                        })
                        .collect_view();
                    // The Tag leads with the session's first lift: the one to warm up for.
                    let tag = s.exercises.first().map(|pe| {
                        let (big, unit, reps) = headline(pe, &d.logs, deload);
                        view! {
                            <p class="tag-num">
                                {big}
                                " "
                                <small>{unit}</small>
                                {reps.map(|r| view! { <span class="tag-x">{format!(" × {r}")}</span> })}
                            </p>
                            <p class="tag-sub">{format!("{} · first lift", exercise_name(&pe.exercise_id))}</p>
                        }
                    });
                    view! {
                        <section class="next">
                            <div class="tag">
                                <h2>{s.name.clone()}</h2>
                                {tag}
                            </div>
                            <button class="primary wide" on:click=start>
                                "Start workout"
                            </button>
                            <div class="chips">
                                <span class="chip">
                                    <Svg icon=Icon::Clock />
                                    {format!("{} min", s.minutes())}
                                </span>
                                <span class="chip">
                                    <Svg icon=Icon::Layers />
                                    {format!("{count} exercises")}
                                </span>
                                <span class="chip">
                                    <Svg icon=Icon::Dumbbell />
                                    {format!("{sets} sets")}
                                </span>
                            </div>
                            <ul class="preview">{preview}</ul>
                        </section>
                    }
                    .into_any()
                })
                .collect::<Vec<_>>();
            // The next session first, then the rest of the week in order.
            let mut cards = cards;
            let next = cards.remove(next_index);
            let others = (!cards.is_empty()).then(|| view! { <h2 class="list-head">"Other sessions"</h2> });
            view! {
                {week}
                {note}
                {next}
                {others}
                {cards}
            }
            .into_any()
        })
    };
    // Confetti sits outside the card: the card's fade-in transform would
    // otherwise pin the fixed-position confetti layer to the card.
    view! {
        {move || {
            summary
                .get()
                .map(|s| {
                    view! {
                        <Confetti />
                        <SummaryCard summary=s />
                    }
                })
        }}
        // One Tag per screen: the week and the next session wait until Done.
        <Show when=move || summary.with(Option::is_none)>{sessions}</Show>
        <Sheet open=check title="How do you feel?">
            <ReadinessCheck chosen check />
        </Sheet>
    }
}

/// Three taps before a session. Optional: starting without answers keeps the plan.
#[component]
fn ReadinessCheck(chosen: RwSignal<Option<usize>>, check: RwSignal<bool>) -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let open = expect_context::<WorkoutOpen>();
    let timer = expect_context::<RestTimer>();
    let sleep = RwSignal::new(None::<Feel>);
    let energy = RwSignal::new(None::<Feel>);
    let soreness = RwSignal::new(None::<Feel>);
    // A deload week is already easy, so the answers change nothing then.
    let deload =
        state.with_untracked(|d| d.block(local_week(now_ms())).is_some_and(|b| b.deload()));
    let readiness = move || {
        Some(Readiness {
            sleep: sleep.get()?,
            energy: energy.get()?,
            soreness: soreness.get()?,
        })
    };
    let question =
        move |label: &'static str, answer: RwSignal<Option<Feel>>, words: [&'static str; 3]| {
            let choices = [Feel::Poor, Feel::Okay, Feel::Good]
                .into_iter()
                .zip(words)
                .map(|(feel, word)| {
                    view! {
                        <button
                            type="button"
                            aria-pressed=move || (answer.get() == Some(feel)).to_string()
                            on:click=move |_| answer.set(Some(feel))
                        >
                            {word}
                        </button>
                    }
                })
                .collect_view();
            view! {
                <fieldset class="feel">
                    <legend>{label}</legend>
                    <div class="seg">{choices}</div>
                </fieldset>
            }
        };
    let go = move |_| {
        let Some(i) = chosen.get_untracked() else {
            return;
        };
        let r = readiness();
        state.update(|d| d.start_workout(i, now_ms(), local_week(now_ms()), r));
        timer.stop();
        check.set(false);
        open.0.set(true);
        scroll_to_top();
    };
    view! {
        <p class="muted">
            {if deload {
                DELOAD_ADVICE
            } else {
                "Optional. If two answers are poor, today takes one set off each exercise and keeps the weights."
            }}
        </p>
        {question("Sleep", sleep, ["Poor", "Okay", "Good"])}
        {question("Energy", energy, ["Low", "Okay", "High"])}
        {question("Soreness", soreness, ["Very sore", "A bit", "Fresh"])}
        <p class="advice" aria-live="polite">
            {move || readiness().filter(|_| !deload).and_then(|r| r.advice())}
        </p>
        <button class="primary wide" on:click=go>
            "Start workout"
        </button>
    }
}

/// Which set or exercise the option sheets are open for.
#[derive(Clone, Copy)]
struct Menus {
    set: RwSignal<Option<(usize, usize)>>,
    set_open: RwSignal<bool>,
    exercise: RwSignal<Option<usize>>,
    exercise_open: RwSignal<bool>,
}

#[component]
pub fn ActiveWorkout() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let timer = expect_context::<RestTimer>();
    let summary = expect_context::<RwSignal<Option<Summary>>>();
    let open = expect_context::<WorkoutOpen>();
    let tab = expect_context::<RwSignal<Tab>>();
    let menus = Menus {
        set: RwSignal::new(None),
        set_open: RwSignal::new(false),
        exercise: RwSignal::new(None),
        exercise_open: RwSignal::new(false),
    };
    provide_context(menus);
    // Rebuild the cards only when exercises or set counts change, never while
    // typing: rebuilding an input would close the phone keyboard.
    let shape = Memo::new(move |_| {
        state.with(|d| {
            d.active
                .as_ref()
                .map(|w| {
                    w.exercises
                        .iter()
                        .map(|e| (e.planned.exercise_id.clone(), e.sets.len()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
    });
    // Completed sets, all sets, and kg moved so far.
    let progress = Memo::new(move |_| {
        state.with(|d| {
            d.active
                .as_ref()
                .map_or((0, 0, 0.0), |w| (sets_done(w), total_sets(w), volume_kg(w)))
        })
    });
    // The set to do next: the first one not ticked.
    let next_set = Memo::new(move |_| {
        state.with(|d| {
            d.active.as_ref().and_then(|w| {
                w.exercises
                    .iter()
                    .enumerate()
                    .find_map(|(ei, e)| e.sets.iter().position(|s| !s.done).map(|si| (ei, si)))
            })
        })
    });
    let current = Memo::new(move |_| next_set.get().map(|(ei, _)| ei));
    let title = move || {
        state.with(|d| {
            d.active
                .as_ref()
                .map(|w| w.session_name.clone())
                .unwrap_or_default()
        })
    };
    let advice = state.with_untracked(|d| {
        let w = d.active.as_ref()?;
        if w.deload {
            Some(DELOAD_ADVICE)
        } else {
            w.readiness.and_then(|r| r.advice())
        }
    });
    let started = state.with_untracked(|d| d.active.as_ref().map_or(now_ms(), |w| w.started_ms));
    let clock = RwSignal::new(now_ms());
    let ticking =
        set_interval_with_handle(move || clock.set(now_ms()), Duration::from_secs(1)).ok();
    on_cleanup(move || {
        if let Some(handle) = ticking {
            handle.clear();
        }
    });
    let elapsed = move || {
        let s = ((clock.get() - started) / 1000).max(0);
        if s >= 3600 {
            format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
        } else {
            fmt_clock(s)
        }
    };
    let all_done = move || {
        let (done, total, _) = progress.get();
        total > 0 && done == total
    };

    let confirm_discard = RwSignal::new(false);
    let finish = move |_| {
        let ended = now_ms();
        let before = state.with_untracked(|d| d.logs.len());
        state.update(AppData::finish_workout);
        timer.stop();
        let result = state.with_untracked(|d| {
            let (saved, history) = d.logs.split_last()?;
            (d.logs.len() > before).then(|| Summary {
                session_name: saved.session_name.clone(),
                number: d.logs.len(),
                minutes: ((ended - saved.started_ms) / 60_000).max(0),
                sets: sets_done(saved),
                volume_kg: volume_kg(saved),
                best: personal_records(history, saved)
                    .iter()
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .and_then(|(id, _)| {
                        let e = saved
                            .exercises
                            .iter()
                            .find(|e| &e.planned.exercise_id == id)?;
                        let set = e
                            .sets
                            .iter()
                            .filter(|s| s.done && s.counts())
                            .max_by(|a, b| e1rm(a).total_cmp(&e1rm(b)))?;
                        Some((id.clone(), set.weight_kg, set.reps))
                    }),
                records: personal_records(history, saved),
            })
        });
        summary.set(result);
        tab.set(Tab::Today);
        scroll_to_top();
    };
    let discard = move |_| {
        state.update(|d| d.active = None);
        timer.stop();
    };
    let minimise = move |_| {
        open.0.set(false);
        scroll_to_top();
    };

    view! {
        <main class="workout">
            <div class="wk-sticky">
                <header class="wk-top">
                    <button class="icon-btn" aria-label="Minimise workout" on:click=minimise>
                        <Svg icon=Icon::ChevronDown />
                    </button>
                    <h2 class="page">{title}</h2>
                </header>
                <WorkoutTag next_set />
                <div class="wk-bar" aria-hidden="true">
                    <span style:transform=move || {
                        let (done, total, _) = progress.get();
                        format!("scaleX({:.3})", if total == 0 { 0.0 } else { done as f64 / total as f64 })
                    }></span>
                </div>
            </div>
            <div class="wk-stats">
                <div>
                    <span class="k">"Time"</span>
                    <span class="v">{elapsed}</span>
                </div>
                <div>
                    <span class="k">"Sets"</span>
                    <span class="v">
                        {move || {
                            let (done, total, _) = progress.get();
                            format!("{done}/{total}")
                        }}
                    </span>
                </div>
                <div>
                    <span class="k">"Volume"</span>
                    <span class="v">{move || format!("{} kg", fmt_int(progress.get().2.round() as i64))}</span>
                </div>
            </div>
            {advice.map(|a| view! { <p class="advice">{a}</p> })}
            {move || {
                shape
                    .get()
                    .into_iter()
                    .enumerate()
                    .map(|(ei, (_, n))| view! { <ExerciseCard ei n current /> })
                    .collect_view()
            }}
            <div class="actions">
                <button class="primary" class:shimmer=all_done on:click=finish>
                    "Finish workout"
                </button>
                <Show
                    when=move || confirm_discard.get()
                    fallback=move || view! { <button on:click=move |_| confirm_discard.set(true)>"Discard"</button> }
                >
                    <button class="danger" on:click=discard>
                        "Tap again to discard"
                    </button>
                </Show>
            </div>
            <Sheet open=menus.set_open title="Set type">
                <SetMenu />
            </Sheet>
            <Sheet open=menus.exercise_open title="Exercise options">
                <ExerciseMenu />
            </Sheet>
        </main>
    }
}

/// What the Tag shows during a workout.
#[derive(Clone, Copy, PartialEq)]
enum Shows {
    /// The next set's target.
    Set,
    /// Seconds of rest left.
    Rest(i64),
    /// The rest just ended.
    Go,
    /// Every set is ticked.
    Done,
}

/// The workout's Tag: the set to do, the rest countdown, then GO. Its number
/// rolls into place each time it changes to something new.
#[component]
fn WorkoutTag(next_set: Memo<Option<(usize, usize)>>) -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let timer = expect_context::<RestTimer>();
    // Exercise, "Set 2 of 3" (with its type), weight and reps of the next set.
    let target = Memo::new(move |_| {
        let (ei, si) = next_set.get()?;
        state.with(|d| {
            let e = d.active.as_ref()?.exercises.get(ei)?;
            let s = e.sets.get(si)?;
            let mut label = format!("Set {} of {}", si + 1, e.sets.len());
            if !s.kind.is_normal() {
                label = format!("{label} · {}", s.kind.name());
            }
            Some((
                exercise_name(&e.planned.exercise_id),
                label,
                s.weight_kg,
                s.reps,
            ))
        })
    });
    let shows = Memo::new(move |_| match timer.left_ms() {
        Some(ms) if ms > 0.0 => Shows::Rest((ms / 1000.0).ceil() as i64),
        Some(_) => Shows::Go,
        None if target.with(Option::is_some) => Shows::Set,
        None => Shows::Done,
    });
    let heading = move || match shows.get() {
        Shows::Set => target.get().map_or("", |t| t.0).to_string(),
        Shows::Rest(_) => "Rest".to_string(),
        Shows::Go => "Rest over".to_string(),
        Shows::Done => "All sets logged".to_string(),
    };
    let next_line = move || {
        target.get().map(|(name, label, kg, reps)| {
            format!("{name}, {} · {}", label.to_lowercase(), dose(kg, reps))
        })
    };
    let big = move || match shows.get() {
        Shows::Rest(s) => view! { {fmt_clock(s)} }.into_any(),
        Shows::Go => view! { "GO" }.into_any(),
        Shows::Done => {
            let done = state.with(|d| d.active.as_ref().map_or(0, sets_done));
            view! {
                {done}
                " "
                <small>"sets"</small>
            }
            .into_any()
        }
        Shows::Set => match target.get() {
            Some((_, _, kg, reps)) if kg > 0.0 => view! {
                {fmt_kg(kg)}
                " "
                <small>"kg"</small>
                <span class="tag-x">{format!(" × {reps}")}</span>
            }
            .into_any(),
            Some((_, _, _, reps)) => view! {
                {reps}
                " "
                <small>"reps"</small>
            }
            .into_any(),
            None => ().into_any(),
        },
    };
    let sub = move || match shows.get() {
        Shows::Set => target.get().map(|t| t.1).unwrap_or_default(),
        Shows::Rest(_) => {
            next_line().map_or_else(|| "Last set done".to_string(), |n| format!("Next: {n}"))
        }
        Shows::Go => next_line().unwrap_or_else(|| "Finish when you're ready.".to_string()),
        Shows::Done => "Finish when you're ready.".to_string(),
    };
    // Said once per change, not every second of the countdown.
    let announce = move || match shows.get() {
        Shows::Set | Shows::Rest(_) => String::new(),
        Shows::Go => format!("Rest over. {}", next_line().unwrap_or_default()),
        Shows::Done => "All sets logged.".to_string(),
    };

    let num = NodeRef::<P>::new();
    let roll_key = Memo::new(move |_| {
        let mode = match shows.get() {
            Shows::Set => 0,
            Shows::Rest(_) => 1,
            Shows::Go => 2,
            Shows::Done => 3,
        };
        (mode, next_set.get())
    });
    Effect::new(move |prev: Option<(u8, Option<(usize, usize)>)>| {
        let key = roll_key.get();
        if prev.is_some_and(|p| p != key)
            && let Some(el) = num.get_untracked()
        {
            fx::roll(&el);
        }
        key
    });

    let resting = move || matches!(shows.get(), Shows::Rest(_));
    view! {
        <section class="tag wk-tag" class:go=move || shows.get() == Shows::Go aria-label="Now">
            <h2>{heading}</h2>
            <p class="tag-num" node_ref=num>
                {big}
            </p>
            <p class="tag-sub">{sub}</p>
            <Show when=resting>
                <div class="tag-actions">
                    <button on:click=move |_| timer.adjust(-15)>
                        "−15 s"
                    </button>
                    <button on:click=move |_| timer.adjust(15)>
                        "+15 s"
                    </button>
                    <button on:click=move |_| timer.stop()>"Skip rest"</button>
                </div>
            </Show>
            <p class="sr-only" aria-live="polite">
                {announce}
            </p>
        </section>
    }
}

/// A demo search for the exercise. Opens outside the app.
fn demo_url(name: &str) -> String {
    let query: String = js_sys::encode_uri_component(&format!("{name} exercise form")).into();
    format!("https://www.youtube.com/results?search_query={query}")
}

#[component]
fn ExerciseCard(ei: usize, n: usize, current: Memo<Option<usize>>) -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let menus = expect_context::<Menus>();
    let (planned, previous, aim) = state.with_untracked(|d| {
        let planned = d
            .active
            .as_ref()
            .and_then(|w| w.exercises.get(ei))
            .map(|e| e.planned.clone());
        let previous = planned
            .as_ref()
            .and_then(|p| last_sets(&d.logs, &p.exercise_id))
            .map(|sets| {
                sets.iter()
                    .map(|s| {
                        if s.weight_kg > 0.0 {
                            format!("{} × {}", fmt_kg(s.weight_kg), s.reps)
                        } else {
                            format!("{} reps", s.reps)
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let aim = planned
            .as_ref()
            .map(|p| next_target(p, &d.logs).describe(p));
        (planned, previous, aim)
    });
    let Some(planned) = planned else {
        return ().into_any();
    };

    let ex = exercise(&planned.exercise_id);
    let name = ex.map_or("Unknown exercise", |e| e.name);
    let muscle = ex.map(|e| view! { <span class="chip muscle">{e.primary.name()}</span> });
    let target = format!(
        "{} × {}–{} reps · RIR {}–{} · rest {}",
        planned.sets,
        planned.rep_min,
        planned.rep_max,
        planned.rir_min,
        planned.rir_max,
        fmt_rest(planned.rest_s)
    );
    let how = cues(&planned.exercise_id);
    let how = (!how.is_empty()).then(|| {
        let items = how.iter().map(|c| view! { <li>{*c}</li> }).collect_view();
        view! {
            <details class="cues">
                <summary>"How to do it"</summary>
                <ul>{items}</ul>
                <a href=demo_url(name) target="_blank" rel="noopener noreferrer">
                    "Watch a demo"
                </a>
            </details>
        }
    });
    let rep_hint = format!("{}–{}", planned.rep_min, planned.rep_max);
    let rir_hint = format!("{}–{}", planned.rir_min, planned.rir_max);
    let rest_s = planned.rest_s;
    let count = Memo::new(move |_| {
        state.with(|d| {
            d.active
                .as_ref()
                .and_then(|w| w.exercises.get(ei))
                .map_or((0, 0), |e| {
                    (e.sets.iter().filter(|s| s.done).count(), e.sets.len())
                })
        })
    });
    let note = move || {
        state.with(|d| {
            d.active
                .as_ref()
                .and_then(|w| w.exercises.get(ei))
                .map(|e| e.note.clone())
                .filter(|n| !n.is_empty())
        })
    };
    let complete = move || {
        let (done, total) = count.get();
        total > 0 && done == total
    };
    let add_set = move |_| {
        state.update(|d| {
            if let Some(w) = d.active.as_mut() {
                w.add_set(ei);
            }
        })
    };

    view! {
        <section class="card ex-card" class:current=move || current.get() == Some(ei) class:complete=complete>
            <div class="ex-head">
                <div class="ex-title">
                    <h3>{name}</h3>
                    {muscle}
                </div>
                <span class="count">
                    {move || {
                        let (done, total) = count.get();
                        format!("{done}/{total}")
                    }}
                </span>
                <button
                    class="icon-btn"
                    aria-label=format!("Options for {name}")
                    aria-haspopup="dialog"
                    on:click=move |_| {
                        menus.exercise.set(Some(ei));
                        menus.exercise_open.set(true);
                    }
                >
                    <Svg icon=Icon::More />
                </button>
            </div>
            <p class="muted">{target}</p>
            {move || note().map(|n| view! { <p class="ex-note">{n}</p> })}
            {aim.map(|t| view! { <p class="target">{t}</p> })}
            {how}
            <div class="set head">
                <span>"Set"</span>
                <span>"Previous"</span>
                <span>"kg"</span>
                <span>"Reps"</span>
                <span>"RIR"</span>
                <span></span>
            </div>
            {(0..n)
                .map(|si| {
                    let prev = previous.get(si).cloned();
                    view! { <SetRow ei si rest_s prev rep_hint=rep_hint.clone() rir_hint=rir_hint.clone() /> }
                })
                .collect_view()}
            <button class="small" on:click=add_set>
                "+ Add set"
            </button>
        </section>
    }
    .into_any()
}

fn get_set(d: &AppData, ei: usize, si: usize) -> Option<&SetLog> {
    d.active.as_ref()?.exercises.get(ei)?.sets.get(si)
}

fn edit_set(state: RwSignal<AppData>, ei: usize, si: usize, f: impl FnOnce(&mut SetLog)) {
    state.update(|d| {
        if let Some(set) = d
            .active
            .as_mut()
            .and_then(|w| w.exercises.get_mut(ei))
            .and_then(|e| e.sets.get_mut(si))
        {
            f(set);
        }
    });
}

/// "1", "2" for working sets (warm-ups don't take a number), or the type's letter.
fn set_label(d: &AppData, ei: usize, si: usize) -> String {
    let Some(e) = d.active.as_ref().and_then(|w| w.exercises.get(ei)) else {
        return String::new();
    };
    let Some(set) = e.sets.get(si) else {
        return String::new();
    };
    match set.kind.letter() {
        Some(l) => l.to_string(),
        None => {
            let n = e.sets[..=si]
                .iter()
                .filter(|s| s.kind != SetKind::Warmup)
                .count();
            n.to_string()
        }
    }
}

/// Reads "62.5" or "62,5". Anything else, including negatives, is None.
fn parse_num(text: &str) -> Option<f32> {
    text.trim()
        .replace(',', ".")
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

/// How far a row slides to show its Delete button.
const SWIPE_OPEN: f64 = -88.0;

#[component]
fn SetRow(
    ei: usize,
    si: usize,
    rest_s: u16,
    prev: Option<String>,
    rep_hint: String,
    rir_hint: String,
) -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let timer = expect_context::<RestTimer>();
    let menus = expect_context::<Menus>();
    let reps_input = NodeRef::<Input>::new();
    let initial = state
        .with_untracked(|d| get_set(d, ei, si).cloned())
        .unwrap_or_default();
    let weight_text = if initial.weight_kg > 0.0 {
        fmt_kg(initial.weight_kg)
    } else {
        String::new()
    };
    let reps_text = if initial.reps > 0 {
        initial.reps.to_string()
    } else {
        String::new()
    };
    let rir_text = initial.rir.map(|r| r.to_string()).unwrap_or_default();
    let done = move || state.with(|d| get_set(d, ei, si).is_some_and(|s| s.done));
    let label = move || state.with(|d| set_label(d, ei, si));
    let kind = move || state.with(|d| get_set(d, ei, si).map(|s| s.kind).unwrap_or_default());

    // Tick a set: it needs reps first. Completing a set starts the rest timer.
    let tick = move |_| {
        fx::unlock_sound();
        let mut rest = false;
        let mut needs_reps = false;
        edit_set(state, ei, si, |s| {
            if s.done {
                s.done = false;
            } else if s.reps == 0 {
                needs_reps = true;
            } else {
                s.done = true;
                rest = true;
            }
        });
        if rest {
            timer.start(rest_s);
        }
        if needs_reps && let Some(input) = reps_input.get() {
            let _ = input.focus();
        }
    };

    // Swipe left to reveal Delete. A drag that starts mostly vertical is a scroll.
    let offset = RwSignal::new(0.0_f64);
    let drag = StoredValue::new(None::<(f64, f64, f64, bool)>);
    let on_down = move |ev: web_sys::PointerEvent| {
        drag.set_value(Some((
            f64::from(ev.client_x()),
            f64::from(ev.client_y()),
            offset.get_untracked(),
            false,
        )));
    };
    let on_move = move |ev: web_sys::PointerEvent| {
        let Some((x0, y0, base, sliding)) = drag.get_value() else {
            return;
        };
        let dx = f64::from(ev.client_x()) - x0;
        let dy = f64::from(ev.client_y()) - y0;
        if !sliding {
            if dy.abs() > 10.0 && dy.abs() > dx.abs() {
                drag.set_value(None);
                return;
            }
            if dx.abs() < 10.0 {
                return;
            }
            drag.set_value(Some((x0, y0, base, true)));
            // Keep getting moves once the finger or mouse leaves the row. Only
            // now, so a plain tap still reaches the field or button under it.
            if let Some(row) = ev
                .current_target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            {
                let _ = row.set_pointer_capture(ev.pointer_id());
            }
        }
        offset.set((base + dx).clamp(SWIPE_OPEN - 24.0, 0.0));
    };
    let on_up = move |_: web_sys::PointerEvent| {
        if let Some((_, _, _, true)) = drag.get_value() {
            offset.update(|o| {
                *o = if *o < SWIPE_OPEN / 2.0 {
                    SWIPE_OPEN
                } else {
                    0.0
                }
            });
        }
        drag.set_value(None);
    };
    let delete = move |_| {
        state.update(|d| {
            if let Some(w) = d.active.as_mut() {
                w.delete_set(ei, si);
            }
        })
    };
    let revealed = move || offset.get() < 0.0;
    let no_prev = prev.is_none();

    view! {
        <div class="set-wrap">
            <button
                class="set-del"
                tabindex="-1"
                aria-hidden=move || (!revealed()).to_string()
                on:click=delete
            >
                "Delete"
            </button>
            <div
                class="set"
                class:done=done
                class:sliding=move || drag.with_value(|d| d.is_some_and(|d| d.3))
                style:transform=move || format!("translateX({}px)", offset.get())
                on:pointerdown=on_down
                on:pointermove=on_move
                on:pointerup=on_up
                on:pointercancel=on_up
            >
                <button
                    class="n"
                    class:typed=move || !kind().is_normal()
                    aria-label=move || format!("Set {}, {}. Change type", label(), kind().name().to_lowercase())
                    aria-haspopup="dialog"
                    on:click=move |_| {
                        menus.set.set(Some((ei, si)));
                        menus.set_open.set(true);
                    }
                >
                    {label}
                </button>
                <span class="prev" class:none=no_prev>
                    {prev.unwrap_or_else(|| "–".to_string())}
                </span>
                <input
                    type="text"
                    inputmode="decimal"
                    placeholder="kg"
                    aria-label="Weight in kg"
                    value=weight_text
                    on:input:target=move |ev| {
                        let kg = parse_num(&ev.target().value()).unwrap_or(0.0);
                        edit_set(state, ei, si, |s| s.weight_kg = kg);
                    }
                />
                <input
                    type="text"
                    inputmode="numeric"
                    placeholder=rep_hint
                    aria-label="Reps"
                    node_ref=reps_input
                    value=reps_text
                    on:input:target=move |ev| {
                        let reps = parse_num(&ev.target().value()).map_or(0, |v| v.min(99.0) as u8);
                        edit_set(state, ei, si, |s| s.reps = reps);
                    }
                />
                <input
                    type="text"
                    inputmode="numeric"
                    placeholder=rir_hint
                    aria-label="Reps in reserve"
                    value=rir_text
                    on:input:target=move |ev| {
                        let rir = parse_num(&ev.target().value()).map(|v| v.min(10.0) as u8);
                        edit_set(state, ei, si, |s| s.rir = rir);
                    }
                />
                <button class="tick" aria-label="Mark set done" aria-pressed=move || done().to_string() on:click=tick>
                    <Svg icon=Icon::Check />
                </button>
            </div>
        </div>
    }
}

/// Set type, and deleting the set (the same as swiping it away).
#[component]
fn SetMenu() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let menus = expect_context::<Menus>();
    let Some((ei, si)) = menus.set.get_untracked() else {
        return ().into_any();
    };
    let kind = move || state.with(|d| get_set(d, ei, si).map(|s| s.kind));
    let options = SetKind::ALL
        .into_iter()
        .map(|k| {
            let hint = match k {
                SetKind::Normal => "Counts toward progress and volume.",
                SetKind::Warmup => "Lighter, before the working sets. Doesn't count.",
                SetKind::Drop => "Lighter, straight after a working set. Counts toward volume.",
                SetKind::Failure => "Taken to failure on purpose. Use sparingly.",
            };
            view! {
                <button
                    class="option"
                    aria-pressed=move || (kind() == Some(k)).to_string()
                    on:click=move |_| {
                        edit_set(state, ei, si, |s| s.kind = k);
                        menus.set_open.set(false);
                    }
                >
                    <strong>{k.name()}</strong>
                    <span class="muted">{hint}</span>
                </button>
            }
        })
        .collect_view();
    let delete = move |_| {
        state.update(|d| {
            if let Some(w) = d.active.as_mut() {
                w.delete_set(ei, si);
            }
        });
        menus.set_open.set(false);
    };
    view! {
        <div class="options">{options}</div>
        <button class="danger wide" on:click=delete>
            "Delete set"
        </button>
    }
    .into_any()
}

/// Swap, note, reorder or remove one exercise of the workout in progress.
#[component]
fn ExerciseMenu() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let menus = expect_context::<Menus>();
    let Some(ei) = menus.exercise.get_untracked() else {
        return ().into_any();
    };
    let Some((id, note, count)) = state.with_untracked(|d| {
        let w = d.active.as_ref()?;
        let e = w.exercises.get(ei)?;
        Some((
            e.planned.exercise_id.clone(),
            e.note.clone(),
            w.exercises.len(),
        ))
    }) else {
        return ().into_any();
    };
    let close = move || menus.exercise_open.set(false);
    let for_good = RwSignal::new(false);
    let swaps = state.with_untracked(|d| {
        alternatives(&id, &d.settings.equipment)
            .into_iter()
            .filter(|e| d.settings.allows(e))
            .collect::<Vec<_>>()
    });
    let no_swaps = swaps.is_empty().then(|| {
        view! { <p class="muted">"No other exercise for this movement suits your equipment and joints."</p> }
    });
    let swaps = swaps
        .into_iter()
        .map(|alt| {
            let alt_id = alt.id;
            let gear = gear(alt);
            view! {
                <button
                    class="option"
                    on:click=move |_| {
                        state.update(|d| d.swap_exercise(ei, alt_id, for_good.get_untracked()));
                        close();
                    }
                >
                    <strong>{alt.name}</strong>
                    <span class="muted">{gear}</span>
                </button>
            }
        })
        .collect_view();
    let draft = RwSignal::new(note);
    let save_note = move |_| {
        let text = draft.get_untracked().trim().to_string();
        state.update(|d| {
            if let Some(e) = d.active.as_mut().and_then(|w| w.exercises.get_mut(ei)) {
                e.note = text;
            }
        });
        close();
    };
    let shift = move |to: usize| {
        state.update(|d| {
            if let Some(w) = d.active.as_mut() {
                w.move_exercise(ei, to);
            }
        });
        close();
    };
    let confirm_remove = RwSignal::new(false);
    let remove = move |_| {
        if !confirm_remove.get_untracked() {
            confirm_remove.set(true);
            return;
        }
        state.update(|d| {
            if let Some(w) = d.active.as_mut() {
                w.remove_exercise(ei);
            }
        });
        close();
    };

    view! {
        <h3 class="menu-title">{exercise_name(&id)}</h3>
        <section class="menu-part">
            <h4>"Swap exercise"</h4>
            <div class="seg" role="group" aria-label="Swap for">
                <button type="button" aria-pressed=move || (!for_good.get()).to_string() on:click=move |_| for_good.set(false)>
                    "Just today"
                </button>
                <button type="button" aria-pressed=move || for_good.get().to_string() on:click=move |_| for_good.set(true)>
                    "Every time"
                </button>
            </div>
            {no_swaps}
            <div class="options">{swaps}</div>
        </section>
        <section class="menu-part">
            <h4>
                <label for="exercise-note">"Note"</label>
            </h4>
            <textarea
                id="exercise-note"
                rows="2"
                maxlength="300"
                placeholder="Seat height, grip, how it felt"
                prop:value=move || draft.get()
                on:input:target=move |ev| draft.set(ev.target().value())
            ></textarea>
            <button class="wide" on:click=save_note>
                "Save note"
            </button>
        </section>
        <section class="menu-part">
            <h4>"Order"</h4>
            <div class="row">
                <button disabled={ei == 0} on:click=move |_| shift(ei.saturating_sub(1))>
                    "Move up"
                </button>
                <button disabled={ei + 1 >= count} on:click=move |_| shift(ei + 1)>
                    "Move down"
                </button>
            </div>
        </section>
        <button class="danger wide" on:click=remove>
            {move || if confirm_remove.get() { "Tap again to remove" } else { "Remove from this workout" }}
        </button>
    }
    .into_any()
}
