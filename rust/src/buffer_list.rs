use crate::pattern::Target;

use glocal_states::{Buffer, Buffers, Tabpage, Tabs};
use my_ui::UnicodeWidthStr;

use std::path::Path;

pub(super) struct Candidate {
    pub(super) id: Buffer,
    pub(super) file: Target,
    pub(super) width: usize,
}

#[derive(Default)]
pub(super) struct Candidates {
    pub(super) current: Vec<Candidate>,
    pub(super) other: Vec<Candidate>,
}

fn display_path(path: &str, cwd: &str, home: &str) -> Target {
    for (prefix, symbol) in [(cwd, "./"), (home, "~/")] {
        if !prefix.is_empty()
            && let Ok(rest) = Path::new(path).strip_prefix(prefix)
            && let Some(rest) = rest.to_str()
        {
            return Target::with_prefix(symbol, rest);
        }
    }

    Target::from_str(path)
}

impl Candidates {
    pub(super) fn new(
        visited: &Tabs<Buffers<String>>,
        tab: Tabpage,
        cwd: &str,
        home: &str,
    ) -> Self {
        let mut candidates = Self::default();
        for (owner, buffers) in visited.iter() {
            let group = if owner == tab {
                &mut candidates.current
            } else {
                &mut candidates.other
            };
            group.extend(buffers.iter().map(|(id, path)| {
                let file = display_path(path, cwd, home);
                let width = file.display_name().width();
                Candidate { id, file, width }
            }));
        }
        candidates
    }
}

pub(super) struct List {
    pub(super) input: Buffer,
    pub(super) candidates: Candidates,
    pub(super) width: usize,
    pub(super) selection: Selection,
}

impl List {
    pub(super) fn forget(&mut self, buf: Buffer) {
        self.candidates.current.retain(|c| c.id != buf);
        self.candidates.other.retain(|c| c.id != buf);
        self.selection.forget(buf);
    }
}

pub(super) struct Row {
    pub(super) buf: Buffer,
    pub(super) line: usize,
    pub(super) end: usize,
}

#[derive(Default)]
pub(super) struct Selection {
    pub(super) rows: Vec<Row>,
    index: usize,
}

impl Selection {
    fn forget(&mut self, buf: Buffer) {
        let Some(removed) = self.rows.iter().position(|row| row.buf == buf) else {
            return;
        };

        // position identified an element of this unchanged vector.
        self.rows.remove(removed);
        if removed < self.index || self.index == self.rows.len() {
            self.index = self.index.saturating_sub(1);
        }
    }

    pub(super) fn reset(&mut self) {
        self.index = 0;
        self.rows.clear();
    }

    pub(super) fn current(&self) -> Option<&Row> {
        self.rows.get(self.index)
    }

    pub(super) fn step(&mut self, forward: bool) {
        let last = self.rows.len().saturating_sub(1);
        self.index = match (forward, self.index) {
            (true, i) if i < last => i.saturating_add(1),
            (true, _) => 0,
            (false, 0) => last,
            (false, i) => i.saturating_sub(1),
        };
    }
}
