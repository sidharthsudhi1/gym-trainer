//! Workout screen: pick a session, log sets, start the rest timer, and see a
//! summary when the workout is done.

use crate::coach::{Coach, Mode, configured};
use crate::fx::{Confetti, Ticker, fmt_int};
use crate::icons::{Icon, Svg};
use crate::{RestTimer, Tab, local_week, now_ms, scroll_to_top};
use engine::catalog::exercise;
use engine::data::AppData;
use engine::log::{
    SetLog, WorkoutLog, fmt_kg, fmt_set, last_sets, personal_records, sets_done, volume_kg,
};
use engine::program::{PlannedExercise, fmt_rest};
use engine::progression::{Step, next_target};
use leptos::{html::Input, prelude::*};
use std::time::Duration;

/// What the last finished workout achieved, shown until dismissed.
#[derive(Clone)]
struct Summary {
    session_name: String,
    number: usize,
    minutes: i64,
    sets: usize,
    volume_kg: f32,
    records: Vec<(String, f32)>,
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

/// "3 × 9 · 60 kg" from the progression target, or "3 × 6–10" before any history.
fn preview_dose(pe: &PlannedExercise, logs: &[WorkoutLog]) -> String {
    let t = next_target(pe, logs);
    match t.step {
        Step::Start => format!("{} × {}–{}", pe.sets, pe.rep_min, pe.rep_max),
        _ if t.weight_kg > 0.0 => format!("{} × {} · {} kg", pe.sets, t.reps, fmt_kg(t.weight_kg)),
        _ => format!("{} × {}", pe.sets, t.reps),
    }
}

/// The Tag's number for an exercise: "62.5 kg × 8", "12 reps", or "6–10 reps"
/// before any history. Returns the number, its unit, and the reps for loaded lifts.
fn headline(pe: &PlannedExercise, logs: &[WorkoutLog]) -> (String, &'static str, Option<u8>) {
    let t = next_target(pe, logs);
    match t.step {
        Step::Start => (format!("{}–{}", pe.rep_min, pe.rep_max), "reps", None),
        _ if t.weight_kg > 0.0 => (fmt_kg(t.weight_kg), "kg", Some(t.reps)),
        _ => (t.reps.to_string(), "reps", None),
    }
}

fn total_sets(w: &WorkoutLog) -> usize {
    w.exercises.iter().map(|e| e.sets.len()).sum()
}

#[component]
pub fn WorkoutTab() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    provide_context(RwSignal::new(None::<Summary>));
    let active = Memo::new(move |_| state.with(|d| d.active.is_some()));
    move || {
        if active.get() {
            view! { <ActiveWorkout /> }.into_any()
        } else {
            view! { <SessionPicker /> }.into_any()
        }
    }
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
                let name = exercise(id).map_or("Unknown exercise", |e| e.name);
                view! {
                    <li>
                        <Svg icon=Icon::Trophy />
                        <span>{name}</span>
                        <span class="muted">{format!("est. max {} kg", fmt_kg(best.round()))}</span>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="prs">{items}</ul> }
    });
    let tiles = [
        (summary.minutes, "Minutes"),
        (summary.sets as i64, "Sets"),
        (summary.volume_kg.round() as i64, "Kg lifted"),
        (summary.records.len() as i64, "Records"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (value, label))| {
        view! {
            <div class="tile fade-in" style=format!("--i:{}", i + 1)>
                <span class="v">
                    <Ticker value />
                </span>
                <span class="k">{label}</span>
            </div>
        }
    })
    .collect_view();

    view! {
        <section class="card summary fade-in" aria-live="polite">
            <div class="summary-head">
                <span class="badge-ico">
                    <Svg icon=Icon::Trophy />
                </span>
                <div>
                    <h2>"Workout complete"</h2>
                    <p class="muted">
                        {format!("{} · your {} workout", summary.session_name, ordinal(summary.number))}
                    </p>
                </div>
            </div>
            <div class="tiles">{tiles}</div>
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
    let summary = expect_context::<RwSignal<Option<Summary>>>();
    let sessions = move || {
        state.with(|d| {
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
            let done = d
                .logs
                .iter()
                .filter(|w| local_week(w.started_ms) == this_week)
                .count();
            let planned = plan.sessions.len();
            let dots = (0..planned.max(done))
                .map(|i| view! { <span class="dot" class:on={i < done}></span> })
                .collect_view();
            let week = view! {
                <section class="card week">
                    <span class="badge-ico small">
                        <Svg icon=Icon::Flame />
                    </span>
                    <div class="week-text">
                        <strong>"This week"</strong>
                        <span class="muted">{format!("{done} of {planned} sessions done")}</span>
                    </div>
                    <div class="dots" aria-hidden="true">{dots}</div>
                </section>
            };

            let next_index = d.next_session.min(planned.saturating_sub(1));
            let cards = plan
                .sessions
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let start = move |_| {
                        state.update(|d| d.start_workout(i, now_ms()));
                        scroll_to_top();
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
                                    <span class="muted">{preview_dose(pe, &d.logs)}</span>
                                </li>
                            }
                        })
                        .collect_view();
                    // The Tag leads with the session's first lift: the one to warm up for.
                    let tag = s.exercises.first().map(|pe| {
                        let (big, unit, reps) = headline(pe, &d.logs);
                        let lift = exercise(&pe.exercise_id).map_or("Unknown exercise", |e| e.name);
                        view! {
                            <p class="tag-num">
                                {big}
                                " "
                                <small>{unit}</small>
                                {reps.map(|r| view! { <span class="tag-x">{format!(" × {r}")}</span> })}
                            </p>
                            <p class="tag-sub">{format!("{lift} · first lift")}</p>
                        }
                    });
                    view! {
                        <section class="card next">
                            <div class="tag">
                                <h2>{s.name.clone()}</h2>
                                {tag}
                            </div>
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
                            <button class="primary wide" on:click=start>
                                "Start workout"
                            </button>
                        </section>
                    }
                    .into_any()
                })
                .collect::<Vec<_>>();
            // The next session first, then the rest of the week in order.
            let mut cards = cards;
            let next = cards.remove(next_index);
            let others = (!cards.is_empty()).then(|| view! { <p class="section-label">"Other sessions"</p> });
            view! {
                {week}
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
        {sessions}
    }
}

#[component]
fn ActiveWorkout() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let timer = expect_context::<RestTimer>();
    let summary = expect_context::<RwSignal<Option<Summary>>>();
    // Rebuild the cards only when exercises or set counts change, never while
    // typing: rebuilding an input would close the phone keyboard.
    let shape = Memo::new(move |_| {
        state.with(|d| {
            d.active
                .as_ref()
                .map(|w| w.exercises.iter().map(|e| e.sets.len()).collect::<Vec<_>>())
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
    // The first exercise with a set still to do gets the highlight.
    let current = Memo::new(move |_| {
        state.with(|d| {
            d.active.as_ref().and_then(|w| {
                w.exercises
                    .iter()
                    .position(|e| e.sets.iter().any(|s| !s.done))
            })
        })
    });
    let title = move || {
        state.with(|d| {
            d.active
                .as_ref()
                .map(|w| w.session_name.clone())
                .unwrap_or_default()
        })
    };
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
            format!("{}:{:02}", s / 60, s % 60)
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
                records: personal_records(history, saved),
            })
        });
        summary.set(result);
        scroll_to_top();
    };
    let discard = move |_| {
        state.update(|d| d.active = None);
        timer.stop();
    };

    view! {
        <div class="wk-head">
            <h2 class="page">{title}</h2>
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
            <div class="wk-bar" aria-hidden="true">
                <span style:transform=move || {
                    let (done, total, _) = progress.get();
                    format!("scaleX({:.3})", if total == 0 { 0.0 } else { done as f64 / total as f64 })
                }></span>
            </div>
        </div>
        {move || {
            shape.get().into_iter().enumerate().map(|(ei, n)| view! { <ExerciseCard ei n current /> }).collect_view()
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
    }
}

#[component]
fn ExerciseCard(ei: usize, n: usize, current: Memo<Option<usize>>) -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let (planned, last, aim) = state.with_untracked(|d| {
        let planned = d
            .active
            .as_ref()
            .and_then(|w| w.exercises.get(ei))
            .map(|e| e.planned.clone());
        let last = planned
            .as_ref()
            .and_then(|p| last_sets(&d.logs, &p.exercise_id))
            .map(|sets| sets.iter().map(fmt_set).collect::<Vec<_>>().join(", "));
        let aim = planned
            .as_ref()
            .map(|p| next_target(p, &d.logs).describe(p));
        (planned, last, aim)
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
    let complete = move || {
        let (done, total) = count.get();
        total > 0 && done == total
    };
    let add_set = move |_| {
        state.update(|d| {
            if let Some(e) = d.active.as_mut().and_then(|w| w.exercises.get_mut(ei)) {
                let weight_kg = e.sets.last().map_or(0.0, |s| s.weight_kg);
                e.sets.push(SetLog {
                    weight_kg,
                    ..SetLog::default()
                });
            }
        })
    };

    view! {
        <section class="card ex-card" class:current=move || current.get() == Some(ei) class:complete=complete>
            <div class="ex-head">
                <h3>{name}</h3>
                {muscle}
                <span class="count">
                    {move || {
                        let (done, total) = count.get();
                        format!("{done}/{total}")
                    }}
                </span>
            </div>
            <p class="muted">{target}</p>
            {last.map(|l| view! { <p class="last">"Last time: " {l}</p> })}
            {aim.map(|t| view! { <p class="target">{t}</p> })}
            <div class="set head">
                <span>"Set"</span>
                <span>"kg"</span>
                <span>"Reps"</span>
                <span>"RIR"</span>
                <span></span>
            </div>
            {(0..n)
                .map(|si| view! { <SetRow ei si rest_s rep_hint=rep_hint.clone() rir_hint=rir_hint.clone() /> })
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

/// Reads "62.5" or "62,5". Anything else, including negatives, is None.
fn parse_num(text: &str) -> Option<f32> {
    text.trim()
        .replace(',', ".")
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

#[component]
fn SetRow(ei: usize, si: usize, rest_s: u16, rep_hint: String, rir_hint: String) -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let timer = expect_context::<RestTimer>();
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

    // Tick a set: it needs reps first. Completing a set starts the rest timer.
    let tick = move |_| {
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

    view! {
        <div class="set" class:done=done>
            <span class="n">{si + 1}</span>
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
    }
}
