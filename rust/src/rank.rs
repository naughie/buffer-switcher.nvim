use crate::buffer_list::Candidate;
use crate::pattern::Pattern;

use std::cmp::Reverse;
use std::ops::{ControlFlow, Range};
use std::slice;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Suffix,
    Substring(u16),
    Fuzzy(u16),
}

pub(super) struct Item<'a> {
    pub(super) buffer: &'a Candidate,
    matched: Match,
}

enum Match {
    Substring(Range<usize>),
    Fuzzy(Vec<Range<usize>>),
    None,
}

impl Item<'_> {
    pub(super) fn ranges(&self) -> &[Range<usize>] {
        match &self.matched {
            Match::Substring(range) => slice::from_ref(range),
            Match::Fuzzy(ranges) => ranges,
            Match::None => &[],
        }
    }
}

fn score(buffer: &Candidate, pattern: Pattern) -> Option<(Rank, Match)> {
    let mut matches = pattern.test(&buffer.file);
    let mut ranges = Vec::new();
    let result = matches.try_for_each(|step| step.map_continue(|item| ranges.push(item.range)));
    let ControlFlow::Break(last) = result else {
        return None;
    };

    if ranges.is_empty() {
        let rank = match last.roffset {
            0 => Rank::Suffix,
            offset => Rank::Substring(offset.try_into().unwrap_or(u16::MAX)),
        };
        return Some((rank, Match::Substring(last.range)));
    }

    let penalty = last.roffset.saturating_add(last.range.len());
    ranges.push(last.range);
    Some((
        Rank::Fuzzy(penalty.try_into().unwrap_or(u16::MAX)),
        Match::Fuzzy(ranges),
    ))
}

pub(super) fn rank<'a>(
    buffers: &'a [Candidate],
    pattern: Pattern,
) -> impl Iterator<Item = Item<'a>> {
    let mut matches = Vec::new();
    let mut others = Vec::new();

    if !pattern.is_empty() {
        for buffer in buffers {
            match score(buffer, pattern) {
                Some((rank, matched)) => matches.push((rank, Item { buffer, matched })),
                None => others.push(buffer),
            }
        }

        matches.sort_unstable_by_key(|(rank, item)| {
            let name = item.buffer.file.display_name();
            (*rank, name.len(), name, Reverse(item.buffer.id))
        });
    }

    let unfiltered = if pattern.is_empty() { buffers } else { &[] };
    let remaining = others.into_iter().chain(unfiltered);
    matches
        .into_iter()
        .map(|(_, item)| item)
        .chain(remaining.map(|buffer| Item {
            buffer,
            matched: Match::None,
        }))
}
