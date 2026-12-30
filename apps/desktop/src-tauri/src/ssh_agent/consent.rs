//! The window that asks whether a key may be used (ADR 0109 § 5), and the messages of the agent.
//! The page shows texts and sends back a choice; it never sees a key, and closing it refuses.

use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, Runtime};
use zeroize::Zeroizing;

use crate::tray;

/// How long a question waits, its turn included. Then it is refused.
pub const ANSWER: Duration = Duration::from_secs(60);
/// How often a question checks that the vault is still open.
const TICK: Duration = Duration::from_millis(200);

/// What the user is asked.
#[derive(Clone, Serialize)]
pub struct Question {
    /// Title of the key.
    pub key: Zeroizing<String>,
    /// Title of the connection.
    pub connection: Zeroizing<String>,
    /// Fingerprint of the host the session is with.
    pub fingerprint: String,
    /// Whether the connection keeps this fingerprint already.
    pub known: bool,
    /// Name of the program that asks; empty when the system does not say.
    pub program: String,
    /// Its path.
    pub path: String,
}

/// What the user answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// No, or the window was closed, or the vault was locked.
    Refused,
    /// Nothing in time.
    Expired,
    /// Yes.
    Allowed {
        /// Do not ask again for this key and this machine until the vault is locked.
        remember: bool,
        /// Keep the fingerprint in the connection.
        save: bool,
    },
}

/// What the agent has to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Notice {
    /// The host key is not the one of the connection.
    HostChanged,
    /// The host did not prove that the session is its own.
    HostUnverified,
    /// The client does not say which session it is about: OpenSSH before 8.9, or another client.
    NotBound,
    /// The agent is forwarded to another machine.
    Forwarded,
    /// The core could not sign with this key.
    KeyUnusable,
    /// The fingerprint could not be kept in the connection.
    NotSaved,
}

/// Where the agent asks and speaks.
pub trait Desk: Send + Sync {
    /// Asks, and waits. `still` says whether the question still makes sense.
    fn ask(&self, question: &Question, still: &dyn Fn() -> bool) -> Answer;
    /// Says something about the connection called `title`.
    fn tell(&self, notice: Notice, title: &str);
}

/// What the page receives.
#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SshEvent {
    /// A question to show.
    Ask {
        /// Its number, for the answer.
        id: u32,
        /// The question.
        question: Question,
    },
    /// That question is over.
    Closed {
        /// Its number.
        id: u32,
        /// It had no answer in time.
        expired: bool,
    },
    /// A message to show.
    Notice {
        /// Which one.
        notice: Notice,
        /// Title of the connection.
        title: Zeroizing<String>,
    },
}

struct Current {
    id: u32,
    question: Question,
    answer: Option<Answer>,
}

#[derive(Default)]
struct Shown {
    page: Option<Channel<SshEvent>>,
    current: Option<Current>,
    last: u32,
}

/// One question on screen at a time.
#[derive(Default)]
pub struct Prompt {
    shown: Mutex<Shown>,
    changed: Condvar,
}

impl Prompt {
    fn lock(&self) -> std::sync::MutexGuard<'_, Shown> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The page listens. One that was read again is shown the question that waits.
    pub fn watch(&self, page: Channel<SshEvent>) {
        let mut shown = self.lock();
        if let Some(c) = shown.current.as_ref().filter(|c| c.answer.is_none()) {
            let _ = page.send(SshEvent::Ask {
                id: c.id,
                question: c.question.clone(),
            });
        }
        shown.page = Some(page);
    }

    /// The choice of the user. An answer to another question than the one shown is ignored.
    pub fn answer(&self, id: u32, answer: Answer) {
        if let Some(c) = self.lock().current.as_mut().filter(|c| c.id == id) {
            // The first answer counts: closing the window comes after the button.
            c.answer.get_or_insert(answer);
        }
        self.changed.notify_all();
    }

    fn send(&self, event: SshEvent) -> bool {
        let page = self.lock().page.clone();
        page.is_some_and(|p| p.send(event).is_ok())
    }

    /// Waits for its turn, then for the answer. `show` brings the window to the front.
    fn ask(
        &self,
        question: &Question,
        within: Duration,
        still: &dyn Fn() -> bool,
        show: &dyn Fn(),
    ) -> Answer {
        let deadline = Instant::now() + within;
        let mut shown = self.lock();
        while shown.current.is_some() {
            if !still() {
                return Answer::Refused;
            }
            if Instant::now() >= deadline {
                return Answer::Expired;
            }
            shown = self.wait(shown);
        }
        let Some(page) = shown.page.clone() else {
            return Answer::Refused;
        };
        shown.last = shown.last.wrapping_add(1);
        let id = shown.last;
        shown.current = Some(Current {
            id,
            question: question.clone(),
            answer: None,
        });
        drop(shown);
        let sent = page.send(SshEvent::Ask {
            id,
            question: question.clone(),
        });
        let answer = if sent.is_ok() {
            show();
            self.answered(deadline, still)
        } else {
            Answer::Refused
        };
        self.lock().current = None;
        self.changed.notify_all();
        self.send(SshEvent::Closed {
            id,
            expired: answer == Answer::Expired,
        });
        answer
    }

    fn answered(&self, deadline: Instant, still: &dyn Fn() -> bool) -> Answer {
        let mut shown = self.lock();
        loop {
            if !still() {
                return Answer::Refused;
            }
            if let Some(a) = shown.current.as_ref().and_then(|c| c.answer) {
                return a;
            }
            if Instant::now() >= deadline {
                return Answer::Expired;
            }
            shown = self.wait(shown);
        }
    }

    fn wait<'a>(
        &self,
        shown: std::sync::MutexGuard<'a, Shown>,
    ) -> std::sync::MutexGuard<'a, Shown> {
        self.changed
            .wait_timeout(shown, TICK)
            .unwrap_or_else(PoisonError::into_inner)
            .0
    }
}

/// The window of the application.
pub struct Window<R: Runtime>(pub AppHandle<R>);

impl<R: Runtime> Window<R> {
    fn front(&self) {
        let app = self.0.clone();
        let _ = self.0.run_on_main_thread(move || tray::show_window(&app));
    }
}

impl<R: Runtime> Desk for Window<R> {
    fn ask(&self, question: &Question, still: &dyn Fn() -> bool) -> Answer {
        self.0
            .state::<Prompt>()
            .ask(question, ANSWER, still, &|| self.front())
    }

    fn tell(&self, notice: Notice, title: &str) {
        let event = SshEvent::Notice {
            notice,
            title: Zeroizing::new(title.to_owned()),
        };
        if self.0.state::<Prompt>().send(event) {
            self.front();
        }
    }
}

/// The page listens to the questions and the messages of the agent.
#[tauri::command(async, rename_all = "snake_case")]
pub fn ssh_watch(prompt: tauri::State<'_, Prompt>, page: Channel<SshEvent>) {
    prompt.watch(page);
}

/// The choice of the user for question `id`.
#[tauri::command(async, rename_all = "snake_case")]
pub fn ssh_answer(
    prompt: tauri::State<'_, Prompt>,
    id: u32,
    allow: bool,
    remember: bool,
    save: bool,
) {
    let answer = if allow {
        Answer::Allowed { remember, save }
    } else {
        Answer::Refused
    };
    prompt.answer(id, answer);
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc};

    use super::*;

    fn question() -> Question {
        Question {
            key: Zeroizing::new("Clé".to_owned()),
            connection: Zeroizing::new("Serveur".to_owned()),
            fingerprint: "SHA256:x".to_owned(),
            known: true,
            program: "ssh".to_owned(),
            path: "/usr/bin/ssh".to_owned(),
        }
    }

    /// A page that hands over what it receives.
    fn page() -> (Channel<SshEvent>, mpsc::Receiver<serde_json::Value>) {
        let (tx, rx) = mpsc::channel();
        let page = Channel::new(move |body| {
            let tauri::ipc::InvokeResponseBody::Json(text) = body else {
                return Ok(());
            };
            let _ = tx.send(serde_json::from_str(&text).unwrap());
            Ok(())
        });
        (page, rx)
    }

    fn ask(prompt: &Arc<Prompt>, within: Duration) -> std::thread::JoinHandle<Answer> {
        let prompt = Arc::clone(prompt);
        std::thread::spawn(move || prompt.ask(&question(), within, &|| true, &|| {}))
    }

    fn id(event: &serde_json::Value) -> u32 {
        u32::try_from(event["id"].as_u64().unwrap()).unwrap()
    }

    #[test]
    fn one_question_at_a_time_and_the_first_answer_counts() {
        let prompt = Arc::new(Prompt::default());
        let (channel, events) = page();
        prompt.watch(channel);
        let minute = Duration::from_secs(60);
        let first = ask(&prompt, minute);
        let shown = events.recv().unwrap();
        assert_eq!(shown["kind"], "ask");
        assert_eq!(shown["question"]["program"], "ssh");
        let second = ask(&prompt, minute);
        assert!(events.recv_timeout(TICK * 2).is_err());
        let yes = Answer::Allowed {
            remember: true,
            save: false,
        };
        // An answer to a question not shown yet does nothing.
        prompt.answer(id(&shown) + 1, yes);
        prompt.answer(id(&shown), yes);
        prompt.answer(id(&shown), Answer::Refused);
        assert_eq!(first.join().unwrap(), yes);
        let next = std::iter::from_fn(|| events.recv().ok())
            .find(|e| e["kind"] == "ask")
            .unwrap();
        assert_ne!(id(&next), id(&shown));
        prompt.answer(id(&next), Answer::Refused);
        assert_eq!(second.join().unwrap(), Answer::Refused);
    }

    #[test]
    fn no_answer_no_page_or_a_locked_vault_is_a_refusal() {
        let prompt = Arc::new(Prompt::default());
        let refused = prompt.ask(&question(), ANSWER, &|| true, &|| {});
        assert_eq!(refused, Answer::Refused);
        let (channel, events) = page();
        prompt.watch(channel);
        assert_eq!(
            ask(&prompt, Duration::from_millis(300)).join().unwrap(),
            Answer::Expired
        );
        let closed = events.iter().find(|e| e["kind"] == "closed").unwrap();
        assert_eq!(closed["expired"], true);
        let open = AtomicBool::new(true);
        let lock = || open.store(false, Ordering::SeqCst);
        let answer = prompt.ask(&question(), ANSWER, &|| open.load(Ordering::SeqCst), &lock);
        assert_eq!(answer, Answer::Refused);
    }

    #[test]
    fn a_page_read_again_is_shown_the_question() {
        let prompt = Arc::new(Prompt::default());
        let (channel, events) = page();
        prompt.watch(channel);
        let waiting = ask(&prompt, ANSWER);
        let first = events.recv().unwrap();
        let (channel, events) = page();
        prompt.watch(channel);
        assert_eq!(id(&events.recv().unwrap()), id(&first));
        prompt.answer(id(&first), Answer::Refused);
        assert_eq!(waiting.join().unwrap(), Answer::Refused);
    }
}
