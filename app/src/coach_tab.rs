//! Coach screen: chat with the AI coach, plus one-tap workout review and
//! weekly check-in. Replies are shown as plain text, never as HTML.

use crate::coach::{Coach, Mode, configured};
use crate::icons::{Icon, Svg};
use engine::data::AppData;
use engine::memory::Speaker;

/// Messages shown; older ones stay in the archive and the backup.
const SHOWN: usize = 60;
use leptos::{html::Textarea, prelude::*};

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
    let chat = move || {
        let errors = coach.errors.get();
        let mut out: Vec<AnyView> = Vec::new();
        for m in saved.get() {
            out.push(match m.from {
                Speaker::Athlete => view! { <div class="bubble user">{m.text}</div> }.into_any(),
                Speaker::Coach => {
                    view! { <div class="bubble coach">{formatted(&m.text)}</div> }.into_any()
                }
            });
            for (_, text) in errors.iter().filter(|(id, _)| *id == m.id) {
                out.push(
                    view! { <div class="bubble error" role="alert">{text.clone()}</div> }
                        .into_any(),
                );
            }
        }
        out.push(match coach.pending.get() {
            Some(t) if t.is_empty() => {
                view! { <div class="bubble coach thinking">"Thinking…"</div> }.into_any()
            }
            Some(t) => view! { <div class="bubble coach">{formatted(&t)}</div> }.into_any(),
            None => ().into_any(),
        });
        out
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
                            "Sees your plan, targets and recent workouts, remembers your notes and past chats, and sticks to the app's rules."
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
                </div>
            </section>
            <div class="chat" role="log" aria-live="polite" aria-busy=move || coach.busy.get().to_string()>
                {chat}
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
                    placeholder="Ask about your training…"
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
