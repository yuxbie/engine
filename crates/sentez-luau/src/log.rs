use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogKind {
    Print,
    Info,
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogContext {
    Server,
    Client,
    Studio,
}

#[derive(Clone, Debug)]
pub struct LogLine {
    pub kind: LogKind,
    pub text: String,
    /// Seconds since the runtime started.
    pub time: f64,
    pub context: LogContext,
}

/// Oldest lines are dropped beyond this many, so a chatty script cannot grow memory without bound.
pub const MAX_LINES: usize = 10_000;

#[derive(Default)]
struct Inner {
    lines: VecDeque<LogLine>,
    /// Lines dropped from the front so far; keeps `since` indices absolute.
    dropped: usize,
    /// Moves on every push and clear, so views can tell when to rebuild.
    generation: u64,
}

/// Output window backing store; cheap to clone, shared with the editor.
#[derive(Clone, Default)]
pub struct OutputLog(Rc<RefCell<Inner>>);

impl OutputLog {
    pub fn push(&self, kind: LogKind, text: impl Into<String>, time: f64) {
        self.push_with_context(kind, text, time, LogContext::Studio);
    }

    pub fn push_with_context(
        &self,
        kind: LogKind,
        text: impl Into<String>,
        time: f64,
        context: LogContext,
    ) {
        let mut inner = self.0.borrow_mut();
        if inner.lines.len() >= MAX_LINES {
            inner.lines.pop_front();
            inner.dropped += 1;
        }
        inner.lines.push_back(LogLine {
            kind,
            text: text.into(),
            time,
            context,
        });
        inner.generation += 1;
    }
    pub fn lines(&self) -> Vec<LogLine> {
        self.0.borrow().lines.iter().cloned().collect()
    }
    /// Reads the lines in place, without cloning them.
    pub fn with_lines<R>(&self, f: impl FnOnce(&VecDeque<LogLine>) -> R) -> R {
        f(&self.0.borrow().lines)
    }
    pub fn generation(&self) -> u64 {
        self.0.borrow().generation
    }
    pub fn len(&self) -> usize {
        self.0.borrow().lines.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.borrow().lines.is_empty()
    }
    pub fn clear(&self) {
        let mut inner = self.0.borrow_mut();
        inner.dropped += inner.lines.len();
        inner.lines.clear();
        inner.generation += 1;
    }
    /// Lines from absolute index `from` on (counting every line ever pushed), for incremental readers.
    pub fn since(&self, from: usize) -> Vec<LogLine> {
        let inner = self.0.borrow();
        inner
            .lines
            .iter()
            .skip(from.saturating_sub(inner.dropped))
            .cloned()
            .collect()
    }
    /// Total lines ever pushed; the `from` to pass to `since` after reading everything.
    pub fn total(&self) -> usize {
        let inner = self.0.borrow();
        inner.dropped + inner.lines.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_is_capped_and_since_stays_absolute() {
        let log = OutputLog::default();
        for i in 0..MAX_LINES + 5 {
            log.push(LogKind::Print, i.to_string(), 0.0);
        }
        assert_eq!(log.len(), MAX_LINES);
        assert_eq!(log.total(), MAX_LINES + 5);
        assert_eq!(log.lines()[0].text, "5");
        let tail = log.since(MAX_LINES + 3);
        assert_eq!(tail.len(), 2);
        assert_eq!(tail[0].text, (MAX_LINES + 3).to_string());
    }

    #[test]
    fn contexts_are_recorded_per_line() {
        let log = OutputLog::default();
        log.push_with_context(LogKind::Print, "server", 0.0, LogContext::Server);
        log.push_with_context(LogKind::Print, "client", 0.0, LogContext::Client);
        log.push(LogKind::Info, "studio", 0.0);
        let contexts: Vec<LogContext> = log.lines().into_iter().map(|line| line.context).collect();
        assert_eq!(
            contexts,
            [LogContext::Server, LogContext::Client, LogContext::Studio]
        );
    }

    #[test]
    fn generation_moves_on_push_and_clear() {
        let log = OutputLog::default();
        let g = log.generation();
        log.push(LogKind::Info, "a", 0.0);
        assert_ne!(log.generation(), g);
        let g = log.generation();
        log.clear();
        assert_ne!(log.generation(), g);
        assert!(log.is_empty());
    }
}
