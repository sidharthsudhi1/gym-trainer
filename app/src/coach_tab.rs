//! Coach screen: chat with the AI coach, plus one-tap workout review and
//! weekly check-in. Replies are shown as plain text, never as HTML.

use crate::coach::{Coach, Mode, configured};
use crate::icons::{Icon, Svg};
use crate::{Tab, local_week, now_ms, scroll_to_top, this_week};
use engine::catalog::{Muscle, exercise};
use engine::change::{Change, Preview, proposed, visible};
use engine::data::AppData;
use engine::memory::Speaker;
use engine::program::Session;
use engine::volume::{fmt_sets, plan_frequency};

/// Messages shown; older ones stay in the archive and the backup.
const SHOWN: usize = 60;
use leptos::{html::Textarea, prelude::*};
use std::collections::BTreeMap;

/// Coach text as paragraphs and bullet lists. Stray markdown bold is dropped.
fn formatted(text: &str) -> impl IntoView + use<> {
    let mut blocks: Vec<AnyView> = Vec::new();
    let mut bullets: Vec<String> = Vec::new();
    let flush = |bullets: &mut Vec<String>, blocks: &mut Vec<AnyView>| {
        if !bullets.is_empty() {
            let items = bullets
                .drain(..)
                .map(|b| view! { <li>{b}</li> })
                .collect_view();
            blocks.push(view! { <ul>{items}</ul> }.into_any());
        }
    };
    for line in text.replace("**", "").lines() {
        let line = line.trim();
        if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            bullets.push(item.to_string());
        } else {
            flush(&mut bullets, &mut blocks);
            if !line.is_empty() {
                blocks.push(view! { <p>{line.to_string()}</p> }.into_any());
            }
        }
    }
    flush(&mut bullets, &mut blocks);
    blocks
}

fn session_list(sessions: &[Session]) -> AnyView {
    if sessions.is_empty() {
        return view! { <p class="muted">"No sessions left this week."</p> }.into_any();
    }
    let items = sessions
        .iter()
        .map(|s| {
            let sets: u32 = s.exercises.iter().map(|pe| u32::from(pe.sets)).sum();
            let names: Vec<&str> = s
                .exercises
                .iter()
                .map(|pe| exercise(&pe.exercise_id).map_or("Unknown exercise", |e| e.name))
                .collect();
            view! {
                <li>
                    <span class="row-head">
                        <strong>{s.name.clone()}</strong>
                        <span class="muted">{format!("{} min · {sets} sets", s.minutes())}</span>
                    </span>
                    <span class="ex-list">{names.join(", ")}</span>
                </li>
            }
        })
        .collect_view();
    view! { <ul class="proposal-sessions">{items}</ul> }.into_any()
}

/// Before and After, the weekly sets that change, and Apply.
fn proposal_body(
    p: Preview,
    show_after: RwSignal<bool>,
    apply: impl Fn() + Copy + 'static,
) -> impl IntoView {
    // A warning only where a muscle drops below twice a week.
    let (freq_before, freq_after) = (plan_frequency(&p.before), plan_frequency(&p.after));
    let sets = (!p.sets.is_empty()).then(|| {
        let items = p
            .sets
            .iter()
            .map(|c| {
                let (before, after) = (fmt_sets(c.before), fmt_sets(c.after));
                let times = |f: &BTreeMap<Muscle, u8>| f.get(&c.muscle).copied().unwrap_or(0);
                let thin = times(&freq_after) < 2 && times(&freq_before) >= 2;
                view! {
                    <li class:down={c.after < c.before} class:thin=thin>
                        <span>
                            {c.muscle.name()}
                            {thin.then(|| view! { <small>" · once a week"</small> })}
                        </span>
                        <span class="nums" aria-hidden="true">{format!("{before} → {after}")}</span>
                        <span class="sr-only">{format!(": {after} sets a week, was {before}")}</span>
                    </li>
                }
            })
            .collect_view();
        view! {
            <p class="muted sets-head">"Weekly hard sets that change"</p>
            <ul class="sets-change">{items}</ul>
        }
    });
    let (before, after) = (p.before, p.after);
    view! {
        <div class="seg" role="group" aria-label="Sessions">
            <button aria-pressed=move || (!show_after.get()).to_string() on:click=move |_| show_after.set(false)>
                "Before"
            </button>
            <button aria-pressed=move || show_after.get().to_string() on:click=move |_| show_after.set(true)>
                "After"
            </button>
        </div>
        {move || if show_after.get() { session_list(&after) } else { session_list(&before) }}
        {sets}
        <button class="primary wide" on:click=move |_| apply()>
            "Apply"
        </button>
    }
}

/// A change the coach proposed, worked out against the data as it is now.
/// Nothing changes until Apply.
#[component]
fn ProposalCard(id: String, at_ms: i64, change: Result<Change, String>) -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let tab = expect_context::<RwSignal<Tab>>();
    let change = match change {
        Ok(c) => c,
        Err(reason) => {
            return view! {
                <section class="card proposal">
                    <p class="muted">{format!("The coach suggested a change the app can't make: {reason}.")}</p>
                </section>
            }
            .into_any();
        }
    };
    let show_after = RwSignal::new(true);
    // Where the change shows once it is made.
    let (place, target) = match change {
        Change::Plan(_) | Change::Swap { .. } => ("Program", Tab::Program),
        _ => ("Today", Tab::Today),
    };
    let stale = change.this_week_only() && local_week(at_ms) != local_week(now_ms());
    let applied = {
        let id = id.clone();
        Memo::new(move |_| state.with(|d| d.coach.is_applied(&id)))
    };
    let preview = {
        let change = change.clone();
        Memo::new(move |_| state.with(|d| d.preview(&change, this_week())))
    };
    let apply = {
        let (id, change) = (id.clone(), change.clone());
        move || {
            state.update(|d| {
                if d.apply_change(&change, this_week()).is_ok() {
                    d.coach.mark_applied(&id);
                }
            })
        }
    };
    let apply = StoredValue::new(apply);
    let title = change.title();
    view! {
        <section class="card proposal">
            {move || {
                // Once applied, the change may no longer preview (a swapped-out
                // exercise has left the plan), so say so first.
                if applied.get() {
                    return view! {
                        <h3>{title}</h3>
                        {preview.get().ok().map(|p| view! { <p>{p.summary}</p> })}
                        <p class="applied" role="status">
                            {format!("Applied. See {place}.")}
                        </p>
                        <button class="wide" on:click=move |_| {
                            tab.set(target);
                            scroll_to_top();
                        }>{format!("Open {place}")}</button>
                    }
                        .into_any();
                }
                match preview.get() {
                    Err(reason) => {
                        view! {
                            <p class="muted">
                                {format!("The coach suggested a change that can't be made now: {reason}.")}
                            </p>
                        }
                            .into_any()
                    }
                    Ok(p) => {
                        let status = if stale {
                            Some("This was for an earlier week.")
                        } else if !p.changes {
                            Some("Your plan already matches this.")
                        } else {
                            None
                        };
                        let summary = p.summary.clone();
                        let body = match status {
                            Some(text) => view! { <p class="muted">{text}</p> }.into_any(),
                            None => {
                                proposal_body(p, show_after, move || apply.with_value(|f| f()))
                                    .into_any()
                            }
                        };
                        view! {
                            <h3>{title}</h3>
                            <p>{summary}</p>
                            {body}
                        }
                            .into_any()
                    }
                }
            }}
        </section>
    }
    .into_any()
}

/// Asks for the access code. Shared by the Coach tab and Settings.
#[component]
pub fn CodeForm() -> impl IntoView {
    let coach = expect_context::<Coach>();
    let input = NodeRef::<leptos::html::Input>::new();
    view! {
        <section class="card">
            <h2 class="card-title">
                <Svg icon=Icon::Shield />
                "Coach access"
            </h2>
            <p>
                "Enter the access code you set on your coach server. It unlocks the coach and your encrypted cloud backup. It stays on this phone and is never part of a backup."
            </p>
            <form
                class="code-form"
                on:submit=move |ev| {
                    ev.prevent_default();
                    if let Some(el) = input.get() {
                        coach.save_code(&el.value());
                    }
                }
            >
                <label>
                    "Access code"
                    <input type="password" autocomplete="off" node_ref=input />
                </label>
                <button class="primary" type="submit">
                    "Save code"
                </button>
            </form>
        </section>
    }
}

#[component]
pub fn CoachTab() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let coach = expect_context::<Coach>();
    if !configured() {
        return view! {
            <section class="card empty">
                <span class="empty-ico">
                    <Svg icon=Icon::Message />
                </span>
                <p>"The coach isn't set up in this build of the app."</p>
            </section>
        }
        .into_any();
    }

    let question = RwSignal::new(String::new());
    let field = NodeRef::<Textarea>::new();
    let has_logs = Memo::new(move |_| state.with(|d| !d.logs.is_empty()));
    let send = move |mode: Mode, text: String| {
        coach.ask(mode, &text, state);
        if mode == Mode::Chat {
            question.set(String::new());
            if let Some(el) = field.get() {
                el.set_value("");
            }
        }
    };
    // The saved chat, re-read only when it changes (not on every logged set).
    let saved = Memo::new(move |_| {
        state.with(|d| {
            let chat = &d.coach.chat;
            chat[chat.len().saturating_sub(SHOWN)..].to_vec()
        })
    });
    let has_plan = Memo::new(move |_| state.with(|d| d.plan.is_some()));
    // Saved messages re-render when the chat changes, not on every streamed word.
    let chat = move || {
        let errors = coach.errors.get();
        let mut out: Vec<AnyView> = Vec::new();
        for m in saved.get() {
            match m.from {
                Speaker::Athlete => {
                    out.push(view! { <div class="bubble user">{m.text.clone()}</div> }.into_any())
                }
                Speaker::Coach => {
                    let shown = visible(&m.text);
                    if !shown.is_empty() {
                        out.push(
                            view! { <div class="bubble coach">{formatted(&shown)}</div> }
                                .into_any(),
                        );
                    }
                    if let Some(change) = proposed(&m.text) {
                        out.push(
                            view! { <ProposalCard id=m.id.clone() at_ms=m.at_ms change /> }
                                .into_any(),
                        );
                    }
                }
            }
            for (_, text) in errors.iter().filter(|(id, _)| *id == m.id) {
                out.push(
                    view! { <div class="bubble error" role="alert">{text.clone()}</div> }
                        .into_any(),
                );
            }
        }
        out
    };
    let streaming = move || {
        if let Some(label) = coach.progress.get() {
            return Some(view! { <div class="bubble coach thinking">{label}</div> }.into_any());
        }
        coach.pending.get().map(|t| {
            let shown = visible(&t);
            if shown.is_empty() {
                view! { <div class="bubble coach thinking">"Thinking…"</div> }.into_any()
            } else {
                view! { <div class="bubble coach">{formatted(&shown)}</div> }.into_any()
            }
        })
    };

    view! {
        <Show when=move || coach.code.get().is_some() fallback=|| view! { <CodeForm /> }>
            <section class="card coach-head">
                <div class="coach-title">
                    <span class="badge-ico small coach-ico">
                        <Svg icon=Icon::Message />
                    </span>
                    <div>
                        <h2>"Coach"</h2>
                        <p class="muted">
                            "Sees your plan, workouts and past chats. Tell it when your week changes, and it suggests new sessions for you to apply."
                        </p>
                    </div>
                </div>
                <div class="row">
                    <button
                        class="small"
                        disabled=move || coach.busy.get()
                        on:click=move |_| send(Mode::Checkin, "Give me my weekly check-in.".into())
                    >
                        "Weekly check-in"
                    </button>
                    <button
                        class="small"
                        disabled=move || coach.busy.get() || !has_logs.get()
                        on:click=move |_| send(Mode::Review, "Review my last workout.".into())
                    >
                        "Review my last workout"
                    </button>
                    <button
                        class="small"
                        disabled=move || coach.busy.get() || !has_plan.get()
                        on:click=move |_| send(Mode::Chat, "Why these weights for my next session?".into())
                    >
                        "Why these weights?"
                    </button>
                </div>
            </section>
            <div class="chat" role="log" aria-live="polite" aria-busy=move || coach.busy.get().to_string()>
                {chat}
                {streaming}
            </div>
            <form
                class="ask"
                on:submit=move |ev| {
                    ev.prevent_default();
                    send(Mode::Chat, question.get_untracked());
                }
            >
                <label class="sr-only" for="coach-question">
                    "Your question"
                </label>
                <textarea
                    id="coach-question"
                    rows="2"
                    maxlength="2000"
                    placeholder="Ask, or tell the coach how your week looks…"
                    node_ref=field
                    on:input:target=move |ev| question.set(ev.target().value())
                ></textarea>
                <button
                    class="primary"
                    type="submit"
                    disabled=move || coach.busy.get() || question.with(|q| q.trim().is_empty())
                >
                    "Send"
                </button>
            </form>
            <p class="muted fine">
                "Your question, plan and recent workouts go to the coach service (DeepInfra) to answer. Not medical advice."
            </p>
            <div class="coach-foot">
                <button class="small" on:click=move |_| coach.forget_code()>
                    "Forget access code"
                </button>
            </div>
        </Show>
    }
    .into_any()
}
