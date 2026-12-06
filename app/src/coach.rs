//! Talking to the coach proxy (`worker/`): the access code kept on this
//! phone, the conversation, and replies streamed in as they arrive.

use crate::{fmt_date, now_ms};
use engine::data::AppData;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Headers, ReadableStreamDefaultReader, Request, RequestInit, Response, TextDecodeOptions,
    TextDecoder,
};

/// The proxy's address, fixed when the app is built (`COACH_URL`).
const URL: Option<&str> = option_env!("COACH_URL");
/// Kept apart from the app data, so backups never contain it.
const CODE_KEY: &str = "gym-trainer-coach-code";
/// The proxy accepts at most 12 messages of 2,000 characters.
const HISTORY: usize = 11;
const MESSAGE_CHARS: usize = 2_000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Chat,
    Review,
    Checkin,
}

impl Mode {
    fn as_str(self) -> &'static str {
        match self {
            Mode::Chat => "chat",
            Mode::Review => "review",
            Mode::Checkin => "checkin",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    Coach,
    Error,
}

#[derive(Clone)]
pub struct Message {
    pub role: Role,
    pub text: String,
}

/// Shared coach state, so the conversation survives switching tabs.
#[derive(Clone, Copy)]
pub struct Coach {
    pub messages: RwSignal<Vec<Message>>,
    pub busy: RwSignal<bool>,
    pub code: RwSignal<Option<String>>,
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

pub fn configured() -> bool {
    URL.is_some_and(|u| !u.is_empty())
}

impl Coach {
    pub fn new() -> Self {
        let code = storage()
            .and_then(|s| s.get_item(CODE_KEY).ok().flatten())
            .filter(|c| !c.is_empty());
        Self {
            messages: RwSignal::new(Vec::new()),
            busy: RwSignal::new(false),
            code: RwSignal::new(code),
        }
    }

    pub fn save_code(&self, code: &str) {
        let code = code.trim();
        if code.is_empty() {
            return;
        }
        if let Some(s) = storage() {
            let _ = s.set_item(CODE_KEY, code);
        }
        self.code.set(Some(code.to_string()));
    }

    pub fn forget_code(&self) {
        if let Some(s) = storage() {
            let _ = s.remove_item(CODE_KEY);
        }
        self.code.set(None);
    }

    /// Sends `text` and streams the answer into the conversation. Does nothing
    /// while an answer is still coming, or before an access code is saved.
    pub fn ask(&self, mode: Mode, text: &str, state: RwSignal<AppData>) {
        let text = text.trim();
        let (Some(url), Some(code)) = (URL.filter(|u| !u.is_empty()), self.code.get_untracked())
        else {
            return;
        };
        if text.is_empty() || self.busy.get_untracked() {
            return;
        }
        let mut history: Vec<(String, String)> = self.messages.with_untracked(|m| {
            m.iter()
                .filter_map(|msg| match msg.role {
                    Role::User => Some(("user".to_string(), msg.text.clone())),
                    Role::Coach if !msg.text.is_empty() => {
                        Some(("assistant".to_string(), msg.text.clone()))
                    }
                    _ => None,
                })
                .collect()
        });
        history.push(("user".to_string(), text.to_string()));
        // The proxy wants the conversation to start with the athlete.
        let mut start = history.len().saturating_sub(HISTORY + 1);
        while history[start].0 != "user" {
            start += 1;
        }
        let messages: Vec<serde_json::Value> = history[start..]
            .iter()
            .map(|(role, content)| {
                serde_json::json!({ "role": role, "content": content.chars().take(MESSAGE_CHARS).collect::<String>() })
            })
            .collect();
        let context = state.with_untracked(|d| engine::coach::context(d, now_ms(), &fmt_date));
        let body =
            serde_json::json!({ "mode": mode.as_str(), "context": context, "messages": messages })
                .to_string();

        self.messages.update(|m| {
            m.push(Message {
                role: Role::User,
                text: text.to_string(),
            });
            m.push(Message {
                role: Role::Coach,
                text: String::new(),
            });
        });
        self.busy.set(true);
        let coach = *self;
        leptos::task::spawn_local(async move {
            let streamed = stream(url, &code, &body, |delta| {
                coach.messages.update(|m| {
                    if let Some(last) = m.last_mut() {
                        last.text.push_str(delta);
                    }
                });
            })
            .await;
            let failure = match streamed {
                Err(e) => Some(e),
                Ok(())
                    if coach
                        .messages
                        .with_untracked(|m| m.last().is_some_and(|l| l.text.trim().is_empty())) =>
                {
                    Some("The coach sent an empty reply. Try again.".to_string())
                }
                Ok(()) => None,
            };
            if let Some(text) = failure {
                coach.messages.update(|m| {
                    if m.last()
                        .is_some_and(|l| l.role == Role::Coach && l.text.trim().is_empty())
                    {
                        m.pop();
                    }
                    m.push(Message {
                        role: Role::Error,
                        text,
                    });
                });
            }
            coach.busy.set(false);
        });
    }
}

fn status_message(status: u16) -> String {
    match status {
        401 => {
            "The access code was not accepted. Tap Forget access code and enter it again.".into()
        }
        403 => "This copy of the app is not allowed to use the coach.".into(),
        429 => "That's a lot of questions in a minute. Try again shortly.".into(),
        _ => format!("The coach couldn't answer just now (error {status}). Try again."),
    }
}

const OFFLINE: &str = "The coach needs an internet connection. Try again when you're online.";

/// POSTs to the proxy and hands each piece of the streamed answer to `on_delta`.
async fn stream(url: &str, code: &str, body: &str, on_delta: impl Fn(&str)) -> Result<(), String> {
    let fail = |_: JsValue| OFFLINE.to_string();
    let headers = Headers::new().map_err(fail)?;
    headers
        .set("Content-Type", "application/json")
        .map_err(fail)?;
    headers.set("X-Coach-Code", code).map_err(fail)?;
    let init = RequestInit::new();
    init.set_method("POST");
    init.set_headers(&headers);
    init.set_body(&JsValue::from_str(body));
    let request = Request::new_with_str_and_init(url, &init).map_err(fail)?;
    let response: Response = JsFuture::from(window().fetch_with_request(&request))
        .await
        .map_err(fail)?
        .unchecked_into();
    if !response.ok() {
        return Err(status_message(response.status()));
    }
    let reader: ReadableStreamDefaultReader = response
        .body()
        .ok_or_else(|| OFFLINE.to_string())?
        .get_reader()
        .unchecked_into();
    let decoder = TextDecoder::new().map_err(fail)?;
    let options = TextDecodeOptions::new();
    options.set_stream(true);
    let mut buffer = String::new();
    loop {
        let chunk = JsFuture::from(reader.read()).await.map_err(fail)?;
        let done = js_sys::Reflect::get(&chunk, &JsValue::from_str("done"))
            .ok()
            .and_then(|d| d.as_bool())
            .unwrap_or(true);
        if done {
            return Ok(());
        }
        let value = js_sys::Reflect::get(&chunk, &JsValue::from_str("value")).map_err(fail)?;
        let text = decoder
            .decode_with_buffer_source_and_options(&value.unchecked_into(), &options)
            .map_err(fail)?;
        buffer.push_str(&text.replace('\r', ""));
        // Server-sent events end with a blank line; each "data:" line holds one piece.
        while let Some(end) = buffer.find("\n\n") {
            let event: String = buffer.drain(..end + 2).collect();
            for data in event.lines().filter_map(|l| l.strip_prefix("data:")) {
                let data = data.trim();
                if data == "[DONE]" {
                    return Ok(());
                }
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(data)
                    && let Some(piece) = json["choices"][0]["delta"]["content"].as_str()
                {
                    on_delta(piece);
                }
            }
        }
    }
}
