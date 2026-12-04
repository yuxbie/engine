//! Cooperative scheduler behind the `task` library.
//!
//! Scripts run as Lua coroutines. A coroutine that calls `task.wait(n)` yields
//! `("wait", n)` (see `luau/prelude.luau`); `resume` interprets that and parks the thread here.

use crate::log::LogKind;
use crate::shared::Shared;
use mlua::{IntoLuaMulti, Lua, MultiValue, Thread, ThreadStatus, Value};
use std::rc::Rc;

pub enum Wake {
    /// Resumed with the elapsed seconds (return value of `task.wait`).
    Wait { started: f64 },
    /// Resumed with fixed arguments (`task.delay`, `task.defer`).
    Call(MultiValue),
}

pub struct Scheduled {
    pub thread: Thread,
    pub at: f64,
    pub wake: Wake,
}

#[derive(Default)]
pub struct Scheduler {
    queue: Vec<Scheduled>,
}

impl Scheduler {
    pub fn push(&mut self, item: Scheduled) {
        self.queue.push(item);
    }
    pub fn cancel(&mut self, thread: &Thread) {
        self.queue.retain(|s| &s.thread != thread);
    }
    pub fn clear(&mut self) {
        self.queue.clear();
    }
    pub fn pending(&self) -> usize {
        self.queue.len()
    }
    fn take_due(&mut self, now: f64) -> Vec<Scheduled> {
        let (mut due, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.queue)
            .into_iter()
            .partition(|s| s.at <= now);
        self.queue = rest;
        due.sort_by(|a, b| a.at.total_cmp(&b.at));
        due
    }
}

/// Resumes `thread` and routes whatever it yielded. Errors go to the Output log.
pub fn resume(lua: &Lua, shared: &Rc<Shared>, thread: Thread, args: impl IntoLuaMulti) {
    match thread.resume::<MultiValue>(args) {
        Ok(yielded) => {
            if thread.status() != ThreadStatus::Resumable {
                return;
            }
            let mut it = yielded.into_iter();
            let now = shared.time.get();
            match it.next() {
                Some(Value::String(s)) if s.to_str().map(|s| &*s == "wait").unwrap_or(false) => {
                    let secs = match it.next() {
                        Some(Value::Number(n)) => n.max(0.0),
                        Some(Value::Integer(i)) => (i as f64).max(0.0),
                        _ => 0.0,
                    };
                    shared.scheduler.borrow_mut().push(Scheduled {
                        thread,
                        at: now + secs,
                        wake: Wake::Wait { started: now },
                    });
                }
                // Parked until a signal / external event resumes it.
                _ => {}
            }
        }
        Err(e) => shared.log(LogKind::Error, crate::error_text::roblox_message(&e)),
    }
    let _ = lua;
}

/// Advances time by `dt` and runs everything that became due.
pub fn step(lua: &Lua, shared: &Rc<Shared>, dt: f64) {
    let now = shared.time.get() + dt;
    shared.time.set(now);
    let due = shared.scheduler.borrow_mut().take_due(now);
    for item in due {
        match item.wake {
            Wake::Wait { started } => resume(lua, shared, item.thread, now - started),
            Wake::Call(args) => resume(lua, shared, item.thread, args),
        }
    }
}
