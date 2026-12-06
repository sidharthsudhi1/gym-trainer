//! Progress screen: headline stats, workouts per week, last 7 days of sets per
//! muscle, and history per exercise.

use crate::coach::{Mode, configured};
use crate::fx::Ticker;
use crate::icons::{Icon, Svg};
use crate::workout_tab::ask_coach;
use crate::{fmt_date, local_week, now_ms};
use engine::catalog::{Muscle, exercise};
use engine::data::AppData;
use engine::log::{
    HistoryEntry, exercise_history, fmt_kg, fmt_set, logged_exercise_ids, volume_kg, week_streak,
};
use engine::volume::{fmt_sets, logged_volume, sets};
use leptos::prelude::*;

const WEEK_MS: i64 = 7 * 24 * 60 * 60 * 1000;
const WEEKS_SHOWN: i64 = 12;

fn e1rm_text(h: &HistoryEntry) -> String {
    if h.e1rm > 0.0 {
        format!("est. max {} kg", fmt_kg(h.e1rm.round()))
    } else {
        String::new()
    }
}

/// Line chart of estimated max over time, or nothing for bodyweight lifts or
/// a single workout.
fn trend(entries: &[HistoryEntry]) -> Option<impl IntoView + use<>> {
    let values: Vec<f32> = entries
        .iter()
        .map(|h| h.e1rm)
        .filter(|v| *v > 0.0)
        .collect();
    if values.len() < 2 {
        return None;
    }
    let (lo, hi) = values
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    let (w, h, pad) = (300.0, 72.0, 8.0);
    let last = values.len() - 1;
    let xy: Vec<(f32, f32)> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = pad + i as f32 / last as f32 * (w - 2.0 * pad);
            let y = if hi > lo {
                h - pad - (v - lo) / (hi - lo) * (h - 2.0 * pad)
            } else {
                h / 2.0
            };
            (x, y)
        })
        .collect();
    let line = xy
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    let area = format!("{pad:.1},{h:.1} {line} {:.1},{h:.1}", w - pad);
    let (end_x, end_y) = xy[last];
    let summary = format!(
        "Estimated max went from {} to {} kg over {} workouts.",
        fmt_kg(values[0].round()),
        fmt_kg(values[last].round()),
        values.len()
    );
    Some(view! {
        <svg class="trend" viewBox="0 0 300 72" role="img" aria-label=summary.clone()>
            <polygon class="area" points=area />
            <polyline points=line />
            <circle cx=format!("{end_x:.1}") cy=format!("{end_y:.1}") r="4" />
        </svg>
        <p class="muted trend-caption">{summary}</p>
    })
}

#[component]
pub fn ProgressTab() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    move || {
        state.with(|d| {
            let now = now_ms();
            let target = f32::from(d.settings.weekly_sets);
            let week = logged_volume(&d.logs, now - WEEK_MS);
            let bars = Muscle::ALL
                .iter()
                .map(|&m| {
                    let done = sets(&week, m);
                    let met = done >= target;
                    let width = format!("{:.0}%", (done / target * 100.0).min(100.0));
                    view! {
                        <li>
                            <span>{m.name()}</span>
                            <span class="bar">
                                <span class="fill" class:met=met style:width=width></span>
                            </span>
                            <span class="num">{format!("{} / {}", fmt_sets(done), fmt_sets(target))}</span>
                        </li>
                    }
                })
                .collect_view();
            let history = logged_exercise_ids(&d.logs)
                .into_iter()
                .map(|id| {
                    let entries = exercise_history(&d.logs, &id);
                    let name = exercise(&id).map_or("Unknown exercise", |e| e.name);
                    let latest = entries.last().map(e1rm_text).unwrap_or_default();
                    let chart = trend(&entries);
                    let rows = entries
                        .iter()
                        .rev()
                        .map(|h| {
                            let best = match h.best.rir {
                                Some(r) => format!("{} @ RIR {r}", fmt_set(&h.best)),
                                None => fmt_set(&h.best),
                            };
                            view! {
                                <li>
                                    <span>{fmt_date(h.started_ms)}</span>
                                    <span>{best}</span>
                                    <span class="muted">{e1rm_text(h)}</span>
                                </li>
                            }
                        })
                        .collect_view();
                    view! {
                        <details>
                            <summary>
                                <span>{name}</span>
                                <span class="muted">{latest}</span>
                            </summary>
                            {chart}
                            <ul class="hist">{rows}</ul>
                        </details>
                    }
                })
                .collect_view();
            let empty = d.logs.is_empty().then(|| view! { <p class="muted">"Finish a workout to see history here."</p> });
            let logged = match d.logs.len() {
                1 => "1 workout logged.".to_string(),
                n => format!("{n} workouts logged."),
            };

            // Headline numbers and the weekly chart, once there is something to show.
            let overview = (!d.logs.is_empty()).then(|| {
                let this_week = local_week(now);
                let weeks: Vec<i64> = d.logs.iter().map(|w| local_week(w.started_ms)).collect();
                let planned = d.plan.as_ref().map_or(0, |p| p.sessions.len());
                let this_count = weeks.iter().filter(|w| **w == this_week).count();
                let streak = week_streak(&weeks, this_week);
                let kg_week: f32 = d
                    .logs
                    .iter()
                    .filter(|w| w.started_ms >= now - WEEK_MS)
                    .map(volume_kg)
                    .sum();
                let counts: Vec<usize> = (0..WEEKS_SHOWN)
                    .map(|i| {
                        let wk = this_week - (WEEKS_SHOWN - 1) + i;
                        weeks.iter().filter(|w| **w == wk).count()
                    })
                    .collect();
                let top = counts.iter().copied().max().unwrap_or(0).max(planned).max(1) as f32;
                let label = format!(
                    "Workouts per week over the last 12 weeks, oldest first: {}.",
                    counts.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")
                );
                let columns = counts
                    .iter()
                    .map(|&c| {
                        view! {
                            <span class="wk">
                                <i
                                    class:some={c > 0}
                                    class:hit={planned > 0 && c >= planned}
                                    style:height=format!("{:.0}%", c as f32 / top * 100.0)
                                ></i>
                            </span>
                        }
                    })
                    .collect_view();
                let goal = (planned > 0).then(|| {
                    view! { <span class="goal" style:bottom=format!("{:.0}%", planned as f32 / top * 100.0)></span> }
                });
                let stat = |icon: Icon, label: &'static str, value: i64, unit: Option<String>| {
                    view! {
                        <div class="stat">
                            <span class="k">
                                <Svg icon />
                                {label}
                            </span>
                            <span class="v">
                                <Ticker value />
                                {unit.map(|u| view! { <small>{u}</small> })}
                            </span>
                        </div>
                    }
                };
                view! {
                    <section class="stats" aria-label="Summary">
                        {stat(
                            Icon::Calendar,
                            "This week",
                            this_count as i64,
                            (planned > 0).then(|| format!(" / {planned}")),
                        )}
                        {stat(Icon::Flame, "Week streak", i64::from(streak), None)}
                        {stat(Icon::Dumbbell, "Workouts", d.logs.len() as i64, None)}
                        {stat(Icon::Layers, "Kg, last 7 days", kg_week.round() as i64, None)}
                    </section>
                    {configured()
                        .then(|| {
                            view! {
                                <button
                                    class="wide checkin"
                                    on:click=move |_| ask_coach(Mode::Checkin, "Give me my weekly check-in.")
                                >
                                    <Svg icon=Icon::Message />
                                    "Weekly check-in with the coach"
                                </button>
                            }
                        })}
                    <section class="card">
                        <h2>"Workouts per week"</h2>
                        <div class="weeks" role="img" aria-label=label>
                            {goal}
                            {columns}
                        </div>
                        <div class="axis" aria-hidden="true">
                            <span>"12 weeks ago"</span>
                            <span>"This week"</span>
                        </div>
                        {(planned > 0)
                            .then(|| {
                                view! {
                                    <p class="muted legend">
                                        {format!("Dashed line: your plan, {planned} a week.")}
                                    </p>
                                }
                            })}
                    </section>
                }
            });

            view! {
                {overview}
                <section class="card">
                    <h2>"Last 7 days"</h2>
                    <p class="muted">{format!("Hard sets per muscle against your target. {logged}")}</p>
                    <ul class="bars">{bars}</ul>
                </section>
                <section class="card">
                    <h2>"Lift history"</h2>
                    <p class="muted">"Best set per workout. Estimated max uses your reps plus reps in reserve."</p>
                    {empty}
                    {history}
                </section>
            }
        })
    }
}
