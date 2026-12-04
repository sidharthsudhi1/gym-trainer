//! Data screen: export and import JSON backups.

use crate::icons::{Icon, Svg};
use crate::{Persisted, fmt_date, now_ms, storage};
use engine::data::AppData;
use leptos::prelude::*;

/// Backups older than this get an amber reminder.
const STALE_MS: i64 = 14 * 24 * 60 * 60 * 1000;

#[component]
pub fn DataTab() -> impl IntoView {
    let state = expect_context::<RwSignal<AppData>>();
    let Persisted(persisted) = expect_context::<Persisted>();
    let pending = RwSignal::new(None::<AppData>);
    let message = RwSignal::new(String::new());

    let export = move |_| match state.with_untracked(storage::download_backup) {
        Ok(()) => {
            state.update(|d| d.last_backup_ms = Some(now_ms()));
            message.set("Backup saved.".into());
        }
        Err(_) => message.set("Export failed.".into()),
    };
    let replace = move |_| {
        if let Some(data) = pending.get_untracked() {
            state.set(data);
            message.set("Backup restored.".into());
        }
        pending.set(None);
    };

    view! {
        <section class="card">
            <h2 class="card-title">
                <Svg icon=Icon::Download />
                "Backup"
            </h2>
            <p>
                "Your data lives only on this phone. Phones can clear website data, so export a backup every week or two."
            </p>
            <p
                class="backup-status"
                class:stale=move || state.with(|d| d.last_backup_ms.is_none_or(|ms| now_ms() - ms > STALE_MS))
            >
                {move || {
                    state.with(|d| {
                        d.last_backup_ms
                            .map_or("No backup yet.".to_string(), |ms| format!("Last backup: {}", fmt_date(ms)))
                    })
                }}
            </p>
            <div class="row">
                <button class="primary" on:click=export>
                    <Svg icon=Icon::Download />
                    "Export backup"
                </button>
                <label class="button">
                    <Svg icon=Icon::Upload />
                    "Import backup"
                    <input
                        type="file"
                        accept="application/json,.json"
                        class="hidden-file"
                        on:change:target=move |ev| {
                            let input = ev.target();
                            let Some(file) = input.files().and_then(|files| files.get(0)) else { return };
                            input.set_value("");
                            leptos::task::spawn_local(async move {
                                match storage::read_backup(file).await {
                                    Ok(data) => pending.set(Some(data)),
                                    Err(err) => message.set(err),
                                }
                            });
                        }
                    />
                </label>
            </div>
            {move || {
                pending
                    .with(|p| p.as_ref().map(|data| data.logs.len()))
                    .map(|workouts| {
                        view! {
                            <div class="warn">
                                <p>
                                    {format!("Replace everything on this phone with this backup ({workouts} workouts)?")}
                                </p>
                                <div class="row">
                                    <button class="danger" on:click=replace>
                                        "Replace"
                                    </button>
                                    <button on:click=move |_| pending.set(None)>"Cancel"</button>
                                </div>
                            </div>
                        }
                    })
            }}
            <p class="msg">{move || message.get()}</p>
        </section>
        <section class="card">
            <h2 class="card-title">
                <Svg icon=Icon::Shield />
                "Storage"
            </h2>
            <p class="muted">
                {move || match persisted.get() {
                    Some(true) => "This browser marked your data as persistent.",
                    Some(false) => "This browser has not marked your data as persistent. Keep exporting backups.",
                    None => "Checking storage…",
                }}
            </p>
        </section>
    }
}
