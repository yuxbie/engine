use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogKind {
    Print,
    Info,
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct LogLine {
    pub kind: LogKind,
    pub text: String,
    /// Seconds since the runtime started.
    pub time: f64,
}

/// Output window backing store; cheap to clone, shared with the editor.
#[derive(Clone, Default)]
pub struct OutputLog(Rc<RefCell<Vec<LogLine>>>);

impl OutputLog {
    pub fn push(&self, kind: LogKind, text: impl Into<String>, time: f64) {
        self.0.borrow_mut().push(LogLine {
            kind,
            text: text.into(),
            time,
        });
    }
    pub fn lines(&self) -> Vec<LogLine> {
        self.0.borrow().clone()
    }
    pub fn len(&self) -> usize {
        self.0.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.borrow().is_empty()
    }
    pub fn clear(&self) {
        self.0.borrow_mut().clear();
    }
    /// Lines from `from..`, for panels that render incrementally.
    pub fn since(&self, from: usize) -> Vec<LogLine> {
        self.0.borrow().iter().skip(from).cloned().collect()
    }
}
