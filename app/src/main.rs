//! Gym Trainer: an offline-first PWA. The UI lives here; every training
//! rule lives in the `engine` crate.

mod coach;
mod coach_tab;
mod data_tab;
mod fx;
mod icons;
mod plan_tab;
mod progress_tab;
mod sheet;
mod storage;
mod sync;
mod workout_tab;

use icons::{Icon, Svg};
use leptos::prelude::*;
use std::time::Duration;
use wasm_bindgen::JsValue;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// New screens start at the top, not wherever the last one was scrolled to.
pub fn scroll_to_top() {
    window().scroll_to_with_x_and_y(0.0, 0.0);
}

pub fn now_ms() -> i64 {
    js_sys::Date::now() as i64
}

/// "2 Dec 2026" in the phone's local time.
pub fn fmt_date(ms: i64) -> String {
    let d = js_sys::Date::new(&JsValue::from_f64(ms as f64));
    format!(
        "{} {} {}",
        d.get_date(),
        MONTHS[d.get_month() as usize],
        d.get_full_year()
    )
}

/// "today at 14:05", or the date for an earlier day.
pub fn fmt_when(ms: i64) -> String {
    let d = js_sys::Date::new(&JsValue::from_f64(ms as f64));
    let now = js_sys::Date::new_0();
    if d.to_date_string() == now.to_date_string() {
        format!("today at {:02}:{:02}", d.get_hours(), d.get_minutes())
    } else {
        fmt_date(ms)
    }
}

/// Monday-to-Sunday week number in the phone's local time. Only differences
/// between two of these mean anything.
pub fn local_week(ms: i64) -> i64 {
    let offset_min = js_sys::Date::new(&JsValue::from_f64(ms as f64)).get_timezone_offset();
    let local_day = (ms - (offset_min * 60_000.0) as i64).div_euclid(DAY_MS);
    // 1 Jan 1970 was a Thursday, so shift by 3 days to start weeks on Monday.
    (local_day + 3).div_euclid(7)
}

/// Countdown between sets, shared by the workout screen and the bar above the tabs.
#[derive(Clone, Copy)]
pub struct RestTimer {
    end_ms: RwSignal<Option<f64>>,
    /// Length of the current rest, for the ring.
    total_ms: RwSignal<f64>,
    now_ms: RwSignal<f64>,
    buzzed: RwSignal<bool>,
}

impl RestTimer {
    pub fn start(&self, seconds: u16) {
        let now = js_sys::Date::now();
        self.now_ms.set(now);
        self.buzzed.set(false);
        self.total_ms.set(f64::from(seconds) * 1000.0);
        self.end_ms.set(Some(now + f64::from(seconds) * 1000.0));
    }

    pub fn stop(&self) {
        self.end_ms.set(None);
    }
}

/// Whether the browser agreed to keep this site's data (None until it answers).
#[derive(Clone, Copy)]
pub struct Persisted(pub RwSignal<Option<bool>>);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Today,
    Program,
    Progress,
    Coach,
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let state = RwSignal::new(storage::load());
    provide_context(state);
    // Save after every change, including each logged set.
    let sync = sync::Sync::new(state.with_untracked(|d| d.changed_last_key()));
    provide_context(sync);
    // Save after every change, including each logged set. A change to settings,
    // plan, rotation or the workout in progress is stamped with the time, so
    // merging with the cloud copy knows which side changed last.
    Effect::new(move |_| {
        let key = state.with(|d| d.changed_last_key());
        if sync.known_key.with_value(|k| *k != key) {
            sync.known_key.set_value(key);
            state.update_untracked(|d| d.updated_ms = now_ms());
        }
        state.with(storage::save);
    });
    // Another open copy of the app (say a browser tab next to the installed app)
    // saved newer data. Take it, so this copy can't overwrite it with stale state.
    window_event_listener(leptos::ev::storage, move |ev| {
        if ev.key().as_deref() == Some(storage::KEY) {
            let fresh = storage::load();
            sync.known_key.set_value(fresh.changed_last_key());
            state.set(fresh);
        }
    });

    let persisted = Persisted(RwSignal::new(None));
    provide_context(persisted);
    storage::request_persistence(persisted.0);

    let timer = RestTimer {
        end_ms: RwSignal::new(None),
        total_ms: RwSignal::new(1.0),
        now_ms: RwSignal::new(js_sys::Date::now()),
        buzzed: RwSignal::new(false),
    };
    provide_context(timer);
    // Tick four times a second, only while a rest is running.
    Effect::new(move |prev: Option<Option<IntervalHandle>>| {
        if let Some(Some(handle)) = prev {
            handle.clear();
        }
        timer.end_ms.get().and_then(|_| {
            set_interval_with_handle(
                move || timer.now_ms.set(js_sys::Date::now()),
                Duration::from_millis(250),
            )
            .ok()
        })
    });
    // Buzz once when the rest is over. iPhones have no vibration API, and calling
    // a missing JS function would throw straight through the app, so check first.
    Effect::new(move |_| {
        if let Some(end) = timer.end_ms.get()
            && timer.now_ms.get() >= end
            && !timer.buzzed.get_untracked()
        {
            timer.buzzed.set(true);
            let navigator = window().navigator();
            if js_sys::Reflect::has(&navigator, &JsValue::from_str("vibrate")).unwrap_or(false) {
                let _ = navigator.vibrate_with_duration(400);
            }
        }
    });

    let first_tab = state.with_untracked(|d| {
        if d.plan.is_none() {
            Tab::Program
        } else {
            Tab::Today
        }
    });
    let tab = RwSignal::new(first_tab);
    provide_context(tab);
    let coach = coach::Coach::new();
    provide_context(coach);
    // Cloud backup: pull and merge at start and whenever a code is saved, back
    // up shortly after changes, and right away when the app goes to the background.
    Effect::new(move |_| {
        if coach.code.get().is_some() {
            sync.run(state, coach);
        }
    });
    Effect::new(move |prev: Option<()>| {
        state.track();
        if prev.is_some() {
            sync.schedule(state, coach);
        }
    });
    window_event_listener(leptos::ev::visibilitychange, move |_| {
        if document().hidden() {
            sync.flush(state, coach);
        }
    });
    let tabs = [
        (Tab::Today, "Today", Icon::Dumbbell),
        (Tab::Program, "Program", Icon::Calendar),
        (Tab::Progress, "Progress", Icon::Chart),
        (Tab::Coach, "Coach", Icon::Message),
    ];
    let settings = RwSignal::new(false);

    view! {
        <header class="top">
            <h1 class="wordmark">"Gym Trainer"</h1>
            <button
                class="icon-btn"
                aria-label="Settings"
                aria-haspopup="dialog"
                on:click=move |_| settings.set(true)
            >
                <Svg icon=Icon::Settings />
            </button>
        </header>
        <main>
            {move || match tab.get() {
                Tab::Today => view! { <workout_tab::WorkoutTab /> }.into_any(),
                Tab::Program => view! { <plan_tab::PlanTab /> }.into_any(),
                Tab::Progress => view! { <progress_tab::ProgressTab /> }.into_any(),
                Tab::Coach => view! { <coach_tab::CoachTab /> }.into_any(),
            }}
        </main>
        <sheet::Sheet open=settings title="Settings">
            <data_tab::DataTab />
        </sheet::Sheet>
        <RestBar />
        <nav class="tabs" aria-label="Sections">
            {tabs
                .into_iter()
                .map(|(t, label, icon)| {
                    view! {
                        <button
                            class:active=move || tab.get() == t
                            aria-current=move || (tab.get() == t).then_some("page")
                            on:click=move |_| {
                                if tab.get_untracked() != t {
                                    tab.set(t);
                                    scroll_to_top();
                                }
                            }
                        >
                            <span class="tab-ico">
                                <Svg icon />
                            </span>
                            <span class="tab-label">{label}</span>
                        </button>
                    }
                })
                .collect_view()}
        </nav>
    }
}

#[component]
fn RestBar() -> impl IntoView {
    let timer = expect_context::<RestTimer>();
    let left_ms = move || timer.end_ms.get().map(|end| end - timer.now_ms.get());
    let left = move || left_ms().map(|ms| (ms / 1000.0).ceil() as i64);
    let fraction =
        Signal::derive(move || left_ms().map_or(0.0, |ms| ms / timer.total_ms.get().max(1.0)));
    let add_30 = move |_| {
        let now = js_sys::Date::now();
        let Some(end) = timer.end_ms.get_untracked() else {
            return;
        };
        if end > now {
            timer.total_ms.update(|t| *t += 30_000.0);
        } else {
            timer.total_ms.set(30_000.0);
        }
        timer.now_ms.set(now);
        timer.end_ms.set(Some(end.max(now) + 30_000.0));
    };
    view! {
        <Show when=move || timer.end_ms.get().is_some()>
            <div class="rest" class:over=move || left().is_some_and(|s| s <= 0)>
                <fx::Ring fraction />
                <span class="rest-time">
                    {move || match left() {
                        Some(s) if s > 0 => format!("Rest {}:{:02}", s / 60, s % 60),
                        _ => "Rest over. Next set!".to_string(),
                    }}
                </span>
                <button on:click=add_30>"+30 s"</button>
                <button on:click=move |_| timer.stop()>"End rest"</button>
            </div>
        </Show>
    }
}
