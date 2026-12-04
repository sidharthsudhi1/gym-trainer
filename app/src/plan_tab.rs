//! Plan screen: settings form, the generated week, and the rules behind it.

use crate::icons::{Icon, Svg};
use engine::catalog::{Equipment, Muscle, exercise};
use engine::data::AppData;
use engine::program::{Goal, Plan, Settings, fmt_rest, generate};
use engine::volume::{fmt_sets, plan_frequency, plan_volume, sets};
use leptos::prelude::*;

/// "Build muscle · 4 days · 60 min · 10 sets per muscle".
fn describe(s: &Settings) -> String {
    let goal = match s.goal {
        Goal::Hypertrophy => "Build muscle",
        Goal::Strength => "Get stronger",
    };
    format!(
        "{goal} · {} days · {} min · {} sets per muscle",
        s.days, s.session_minutes, s.weekly_sets
    )
}

#[component]
pub fn PlanTab() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let form = RwSignal::new(state.with_untracked(|d| d.settings.clone()));
    let has_plan = Memo::new(move |_| state.with(|d| d.plan.is_some()));
    // Once there is a plan, the form folds away so the plan comes first.
    let open = RwSignal::new(!has_plan.get_untracked());
    let make_plan = move |_| {
        let settings = form.get_untracked();
        let plan = generate(&settings);
        state.update(|d| {
            d.settings = settings;
            d.plan = Some(plan);
            d.next_session = 0;
        });
        open.set(false);
    };
    let initial = form.get_untracked();

    view! {
        <section class="card setup">
            <div class="setup-head">
                <h2>"Your setup"</h2>
                <Show when=move || has_plan.get()>
                    <button
                        class="small"
                        aria-expanded=move || open.get().to_string()
                        aria-controls="setup-form"
                        on:click=move |_| open.update(|o| *o = !*o)
                    >
                        {move || if open.get() { "Hide" } else { "Edit" }}
                    </button>
                </Show>
            </div>
            <Show when=move || !open.get()>
                <p class="muted setup-meta">{move || state.with(|d| describe(&d.settings))}</p>
            </Show>
            <div id="setup-form" hidden=move || !open.get()>
            <label>
                "Goal"
                <select on:change:target=move |ev| {
                    let goal = if ev.target().value() == "strength" { Goal::Strength } else { Goal::Hypertrophy };
                    form.update(|f| f.goal = goal);
                }>
                    <option value="hypertrophy" selected=initial.goal == Goal::Hypertrophy>
                        "Build muscle"
                    </option>
                    <option value="strength" selected=initial.goal == Goal::Strength>
                        "Get stronger"
                    </option>
                </select>
            </label>
            <label>
                "Days per week"
                <select on:change:target=move |ev| {
                    if let Ok(days) = ev.target().value().parse() {
                        form.update(|f| f.days = days);
                    }
                }>
                    {(2..=6u8)
                        .map(|n| view! { <option value=n.to_string() selected=initial.days == n>{n}</option> })
                        .collect_view()}
                </select>
            </label>
            <label>
                "Session length"
                <select on:change:target=move |ev| {
                    if let Ok(minutes) = ev.target().value().parse() {
                        form.update(|f| f.session_minutes = minutes);
                    }
                }>
                    {[45u16, 60, 75, 90]
                        .into_iter()
                        .map(|m| {
                            view! {
                                <option value=m.to_string() selected=initial.session_minutes == m>
                                    {format!("{m} min")}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            </label>
            <label>
                {move || format!("Weekly hard sets per muscle: {}", form.with(|f| f.weekly_sets))}
                <input
                    type="range"
                    min="10"
                    max="20"
                    step="1"
                    value=initial.weekly_sets.to_string()
                    on:input:target=move |ev| {
                        if let Ok(n) = ev.target().value().parse() {
                            form.update(|f| f.weekly_sets = n);
                        }
                    }
                />
            </label>
            <fieldset class="checks">
                <legend>"Equipment you have"</legend>
                {Equipment::ALL
                    .into_iter()
                    .map(|eq| {
                        view! {
                            <label>
                                <input
                                    type="checkbox"
                                    checked=initial.equipment.contains(&eq)
                                    on:change:target=move |ev| {
                                        let on = ev.target().checked();
                                        form.update(|f| {
                                            f.equipment.retain(|e| *e != eq);
                                            if on {
                                                f.equipment.push(eq);
                                            }
                                        });
                                    }
                                />
                                {eq.name()}
                            </label>
                        }
                    })
                    .collect_view()}
            </fieldset>
            <button class="primary wide" on:click=make_plan>
                "Make my plan"
            </button>
            </div>
        </section>
        {move || {
            state.with(|d| {
                d.plan.clone().map(|plan| view! { <PlanView plan target=f32::from(d.settings.weekly_sets) /> })
            })
        }}
        <Rules />
    }
}

#[component]
fn PlanView(plan: Plan, target: f32) -> impl IntoView {
    let volume = plan_volume(&plan.sessions);
    let frequency = plan_frequency(&plan.sessions);
    let warnings = if plan.warnings.is_empty() {
        view! {
            <div class="good">
                <Svg icon=Icon::Check />
                {format!("Every muscle gets {} or more hard sets, at least twice a week.", fmt_sets(target))}
            </div>
        }
        .into_any()
    } else {
        view! {
            <div class="warn">
                <strong>
                    <Svg icon=Icon::Alert />
                    "This plan falls short on:"
                </strong>
                <ul>{plan.warnings.iter().map(|w| view! { <li>{w.clone()}</li> }).collect_view()}</ul>
            </div>
        }
        .into_any()
    };
    let sessions = plan
        .sessions
        .iter()
        .map(|s| {
            let rows = s
                .exercises
                .iter()
                .map(|pe| {
                    let ex = exercise(&pe.exercise_id);
                    let name = ex.map_or("Unknown exercise", |e| e.name);
                    let muscle = ex.map(|e| view! { <span class="chip muscle">{e.primary.name()}</span> });
                    let dose = format!(
                        "{} × {}–{} · RIR {}–{} · rest {}",
                        pe.sets,
                        pe.rep_min,
                        pe.rep_max,
                        pe.rir_min,
                        pe.rir_max,
                        fmt_rest(pe.rest_s)
                    );
                    view! {
                        <li>
                            <span class="ex-line">
                                <span>{name}</span>
                                {muscle}
                            </span>
                            <span class="muted">{dose}</span>
                        </li>
                    }
                })
                .collect_view();
            let sets: u32 = s.exercises.iter().map(|pe| u32::from(pe.sets)).sum();
            view! {
                <section class="card">
                    <div class="sess-head">
                        <h3>{s.name.clone()}</h3>
                        <span class="chip">
                            <Svg icon=Icon::Clock />
                            {format!("about {} min", s.minutes())}
                        </span>
                    </div>
                    <p class="muted sess-meta">{format!("{} exercises · {sets} sets", s.exercises.len())}</p>
                    <ul class="ex">{rows}</ul>
                </section>
            }
        })
        .collect_view();
    // Bars run from 0 to 20 sets (or the target, if higher), with a tick at the target.
    let scale = target.max(20.0);
    let rows = Muscle::ALL
        .iter()
        .map(|&m| {
            let v = sets(&volume, m);
            let f = frequency.get(&m).copied().unwrap_or(0);
            let ok = v >= target && f >= 2;
            view! {
                <tr>
                    <td>{m.name()}</td>
                    <td>
                        <span class="vcell">
                            <span class="v">{fmt_sets(v)}</span>
                            <span class="mini" aria-hidden="true">
                                <i class:met={v >= target} style:width=format!("{:.0}%", (v / scale * 100.0).min(100.0))></i>
                                <b style:left=format!("{:.0}%", target / scale * 100.0)></b>
                            </span>
                        </span>
                    </td>
                    <td>{format!("{f}x")}</td>
                    <td class:bad=!ok>
                        <span class="status">{if ok { "✓" } else { "!" }}</span>
                    </td>
                </tr>
            }
        })
        .collect_view();

    view! {
        {warnings}
        {sessions}
        <section class="card">
            <h3>"Weekly volume"</h3>
            <p class="muted">{format!("Hard sets per muscle. The tick marks your target of {}.", fmt_sets(target))}</p>
            <table class="vol">
                <thead>
                    <tr>
                        <th>"Muscle"</th>
                        <th>"Sets"</th>
                        <th>"Sessions"</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
            <p class="muted">"A set counts fully for its main muscle and half for helper muscles."</p>
        </section>
    }
}

#[component]
fn Rules() -> impl IntoView {
    view! {
        <section class="card rules">
            <h3>"The rules behind your plan"</h3>
            <ul>
                <li>
                    "Every muscle at least twice a week. "
                    <a href="https://acsm.org/resistance-training-guidelines-update-2026/" target="_blank" rel="noopener">
                        "ACSM 2026"
                    </a>
                </li>
                <li>
                    "10–20 hard sets per muscle per week. More volume helps, but gains flatten past roughly 12–20 sets. "
                    <a href="https://sportrxiv.org/index.php/server/preprint/download/460/967/908" target="_blank" rel="noopener">
                        "Pelland et al."
                    </a>
                </li>
                <li>
                    "End sets 0–3 reps short of failure (RIR = reps in reserve). Failure isn't required. "
                    <a href="https://pmc.ncbi.nlm.nih.gov/articles/PMC9935748/" target="_blank" rel="noopener">
                        "Refalo 2023"
                    </a>
                </li>
                <li>
                    "Strength: heavy main lifts (3–6 reps, about 80%+ of your max) for 3 sets. "
                    <a href="https://acsm.org/resistance-training-guidelines-update-2026/" target="_blank" rel="noopener">
                        "ACSM 2026"
                    </a>
                </li>
                <li>
                    "Rest at least 90 s; longer showed no clear extra growth. Heavy strength sets get 3 min. "
                    <a href="https://www.frontiersin.org/articles/10.3389/fspor.2024.1429789/full" target="_blank" rel="noopener">
                        "Singer 2024"
                    </a>
                </li>
            </ul>
        </section>
    }
}
