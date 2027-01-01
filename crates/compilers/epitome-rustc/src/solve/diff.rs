//! Differential mode: the new solver is asked what the old one is, and a
//! line is logged where they disagree. Switched on by the environment
//! variable `EPITOME_SOLVER_DIFF=<file>` (read once; `--solver-diff FILE` of
//! the batch CLI sets it). It never changes a result of the checker.
//!
//! A line is `file:line: goal: old=.. new=..`, appended to the file (one
//! `write` each, so that the batch's child processes may share it); a line
//! already written by this process is not written again but counted. At the
//! A line `# test <crate> <path>` comes before the first line of each crate
//! (in one `write` with it). At the end (`finish`) a line `# summary ...` with the counters is appended.

use std::collections::HashSet;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// What either solver answered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Yes,
    No,
    /// Not known (`Select::Ambiguous`, `Maybe(_)`); the text says which.
    Maybe(&'static str),
    Panic,
}

impl Answer {
    /// Whether two answers are the same as far as the checker could tell.
    pub fn agrees(self, other: Answer) -> bool {
        matches!((self, other), (Answer::Yes, Answer::Yes) | (Answer::No, Answer::No) | (Answer::Maybe(_), Answer::Maybe(_)))
    }
}

impl std::fmt::Display for Answer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Answer::Yes => write!(f, "Yes"),
            Answer::No => write!(f, "No"),
            Answer::Maybe(c) => write!(f, "Maybe({c})"),
            Answer::Panic => write!(f, "panic"),
        }
    }
}

pub struct Sink {
    file: Mutex<std::fs::File>,
    seen: Mutex<HashSet<String>>,
    /// The test (crate and file) of the last line written: a `# test ..` line is written when it changes.
    last_test: Mutex<String>,
    /// Every `select` the checker made, and those asked of the new solver (the outermost).
    pub selects: AtomicU64,
    pub compared: AtomicU64,
    pub disagree: AtomicU64,
    pub unique: AtomicU64,
    pub panics: AtomicU64,
    /// Compared as agreeing: the old `Yes` (an impl selected) and the new `Maybe` with that impl picked and only its nested goals in doubt.
    pub selected: AtomicU64,
    /// Disagreements where the old solver could not tell (`Maybe`), the self type is a variable and the new one says `Yes`
    /// (a bound on the variable through its supertraits; counted in `disagree` too).
    pub improved: AtomicU64,
}

static SINK: OnceLock<Option<Sink>> = OnceLock::new();

/// The sink, if the mode is on (the variable is read once).
pub fn sink() -> Option<&'static Sink> {
    SINK.get_or_init(|| {
        let path = std::env::var_os("EPITOME_SOLVER_DIFF").filter(|p| !p.is_empty())?;
        let file = std::fs::OpenOptions::new().create(true).append(true).open(path).ok()?;
        install_panic_filter();
        Some(Sink { file: Mutex::new(file), seen: Mutex::new(HashSet::new()), last_test: Mutex::new(String::new()), selects: 0.into(), compared: 0.into(), disagree: 0.into(), unique: 0.into(), panics: 0.into(), selected: 0.into(), improved: 0.into() })
    })
    .as_ref()
}

thread_local! {
    /// Set while the new solver runs: a panic in it is caught, and not printed.
    pub static IN_SOLVER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn install_panic_filter() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !IN_SOLVER.with(|f| f.get()) {
            prev(info);
        }
    }));
}

impl Sink {
    /// Records one comparison.
    pub fn record(&self, test: &str, at: &str, goal: &str, old: Answer, new: Answer) {
        self.compared.fetch_add(1, Ordering::Relaxed);
        if new == Answer::Panic {
            self.panics.fetch_add(1, Ordering::Relaxed);
        }
        if old.agrees(new) {
            return;
        }
        self.disagree.fetch_add(1, Ordering::Relaxed);
        let line = format!("{at}: {goal}: old={old} new={new}\n");
        // (Where it was is no part of what makes a line the same.)
        let key = format!("{goal}: old={old} new={new}");
        if !self.seen.lock().unwrap().insert(key) {
            return;
        }
        self.unique.fetch_add(1, Ordering::Relaxed);
        // (A `# test` line and its first line go in one `write`, so that they stay together.)
        let mut last = self.last_test.lock().unwrap();
        let text = if *last != test {
            *last = test.to_string();
            format!("# test {test}\n{line}")
        } else {
            line
        };
        let _ = self.file.lock().unwrap().write_all(text.as_bytes());
    }

    fn summary(&self) -> String {
        let g = |a: &AtomicU64| a.load(Ordering::Relaxed);
        format!("# summary pid={} select_calls={} compared={} disagree={} unique={} panics={} selected={} improved={}\n", std::process::id(), g(&self.selects), g(&self.compared), g(&self.disagree), g(&self.unique), g(&self.panics), g(&self.selected), g(&self.improved))
    }
}

/// Appends the counters (call once, at the end of the process).
pub fn finish() {
    if let Some(s) = sink() {
        let _ = s.file.lock().unwrap().write_all(s.summary().as_bytes());
    }
}
