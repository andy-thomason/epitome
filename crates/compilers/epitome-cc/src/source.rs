//! Source locations and diagnostics.

use std::fmt;

pub type FileId = u32;

/// A place in the source: a file and a 1-based physical line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loc {
    pub file: FileId,
    pub line: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Clone, Debug)]
pub struct Diag {
    pub sev: Severity,
    pub loc: Loc,
    pub msg: String,
}

/// The names of the files seen so far, by `FileId`.
#[derive(Default, Debug)]
pub struct Files {
    names: Vec<String>,
}

/// How many files can have tokens at once: a token holds its file in 16 bits.
pub const MAX_FILES: usize = u16::MAX as usize + 1;

impl Files {
    /// The number of files named so far.
    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Can another file have tokens?
    pub fn has_room(&self) -> bool {
        self.names.len() < MAX_FILES
    }

    pub fn add(&mut self, name: &str) -> FileId {
        self.names.push(name.to_string());
        (self.names.len() - 1) as FileId
    }

    pub fn name(&self, id: FileId) -> &str {
        self.names.get(id as usize).map(|s| s.as_str()).unwrap_or("<unknown>")
    }

    pub fn render(&self, d: &Diag) -> String {
        let kind = match d.sev {
            Severity::Warning => "warning",
            Severity::Error => "error",
        };
        format!("{}:{}: {}: {}", self.name(d.loc.file), d.loc.line, kind, d.msg)
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Severity::Warning => "warning",
            Severity::Error => "error",
        })
    }
}
