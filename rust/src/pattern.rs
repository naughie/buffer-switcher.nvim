use std::iter;
use std::ops::ControlFlow;

type Range = std::ops::Range<usize>;

fn normalize(c: char) -> Option<char> {
    if c.is_whitespace() {
        Some(' ')
    } else if c.is_control() {
        None
    } else {
        Some(c)
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Target(String);

impl Target {
    pub(super) fn from_str(s: &str) -> Self {
        Self::with_prefix("", s)
    }

    pub(super) fn with_prefix(prefix: &str, path: &str) -> Self {
        let mut name = String::with_capacity(prefix.len().saturating_add(path.len()));
        name.push_str(prefix);
        name.extend(path.chars().filter_map(normalize));
        Self(name)
    }

    pub(super) fn display_name(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pattern<'a>(&'a str);

#[cfg_attr(test, derive(Debug, PartialEq))]
pub(super) struct MatchItem {
    pub(super) range: Range,
    pub(super) roffset: usize,
}

impl<'a> Pattern<'a> {
    pub(super) fn from_str(input: &'a str) -> Self {
        Self(input.trim_matches(|c| normalize(c).is_none()))
    }

    pub(super) fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    fn chars(self) -> impl Iterator<Item = char> + Clone + 'a {
        self.0.chars().rev().filter_map(normalize)
    }

    fn substring(self, name: &str) -> Option<MatchItem> {
        let mut pattern = self.chars();
        let last = pattern.next()?;
        let mut chars = name.char_indices().rev();

        'candidate: while let Some((i, c)) = chars.find(|&(_, c)| eq_char(c, last)) {
            let mut start = i;
            let mut rest = chars.clone();
            for pat in pattern.clone() {
                let (idx, c) = rest.next()?;
                if !eq_char(c, pat) {
                    continue 'candidate;
                }
                start = idx;
            }

            // char_indices yields the byte start of a complete character in name.
            let end = i + c.len_utf8();
            return Some(MatchItem {
                range: start..end,
                roffset: name.len() - end,
            });
        }
        None
    }

    // Prefer the rightmost substring. Otherwise yield contiguous runs from
    // right to left. Only Break completes a match.
    pub(super) fn test(
        self,
        target: &Target,
    ) -> impl Iterator<Item = ControlFlow<MatchItem, MatchItem>> {
        let name = target.display_name();
        let mut substring = self.substring(name);
        let mut pattern = self.chars();
        let mut next = if substring.is_none() {
            pattern.next()
        } else {
            None
        };
        let mut chars = name.char_indices().rev();

        iter::from_fn(move || {
            if let Some(item) = substring.take() {
                return Some(ControlFlow::Break(item));
            }

            let pat = next.take()?;
            let (i, c) = chars.find(|&(_, c)| eq_char(c, pat))?;
            // The character at byte i is wholly contained in name.
            let end = i + c.len_utf8();
            let mut item = MatchItem {
                range: i..end,
                roffset: name.len() - end,
            };

            for pat in &mut pattern {
                let (start, c) = chars.next()?;
                if !eq_char(c, pat) {
                    next = Some(pat);
                    return Some(ControlFlow::Continue(item));
                }
                item.range.start = start;
            }
            Some(ControlFlow::Break(item))
        })
    }
}

fn eq_char(target: char, pat: char) -> bool {
    if pat.is_uppercase() {
        target == pat
    } else {
        target.to_lowercase().eq(pat.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_matches<const N: usize>(
        name: &str,
        pattern: &str,
        expected: [(Range, usize); N],
    ) -> Result<(), String> {
        let target = Target::from_str(name);
        let pat = Pattern::from_str(pattern);
        let expected = expected.map(|(range, roffset)| MatchItem { range, roffset });

        let mut matches = Vec::new();
        let result = pat
            .test(&target)
            .try_for_each(|step| step.map_continue(|item| matches.push(item)));

        // A partial fuzzy match is discarded unless the pattern completes.
        match result {
            ControlFlow::Break(item) => matches.push(item),
            ControlFlow::Continue(()) => matches.clear(),
        }

        if matches != expected {
            return Err(format!(
                "pattern {pattern:?} in {name:?} expected {expected:?}, got {matches:?}"
            ));
        }

        Ok(())
    }

    #[test]
    fn no_matches() -> Result<(), String> {
        check_matches("", "", [])?;
        check_matches("foo", "", [])?;
        check_matches("", "foo", [])?;

        check_matches("abcd", "xyz", [])?;
        check_matches("abcd", "zbcd", [])?;
        check_matches("abcd", "zd", [])?;
        check_matches("abcd", "zabcd", [])?;
        check_matches("abcd", "zacd", [])
    }

    #[test]
    fn substr() -> Result<(), String> {
        check_matches("abcd", "d", [(3..4, 0)])?;
        check_matches("abcd", "cd", [(2..4, 0)])?;
        check_matches("abcd", "abcd", [(0..4, 0)])?;

        check_matches("abcd", "c", [(2..3, 1)])?;
        check_matches("abcd", "bc", [(1..3, 1)])?;
        check_matches("abcd", "ab", [(0..2, 2)])?;

        check_matches("abcdbc", "abc", [(0..3, 3)])
    }

    #[test]
    fn fuzzy() -> Result<(), String> {
        check_matches("abcdefgh", "ac", [(2..3, 5), (0..1, 7)])?;
        check_matches("abcdefgh", "cdfgh", [(5..8, 0), (2..4, 4)])?;
        check_matches("abcdefgh", "abch", [(7..8, 0), (0..3, 5)])
    }

    #[test]
    fn normalization() -> Result<(), String> {
        check_matches("ABCD", "abcd", [(0..4, 0)])?;
        check_matches("A\tB\0\u{3}CD", "a bcd", [(0..5, 0)])?;
        check_matches("ΑΒΗ", "αβη", [(0..("ΑΒΗ".len()), 0)])?;

        check_matches("aBH", "Abh", [])?;
        check_matches("ABH", "Abh", [(0..3, 0)])?;
        check_matches("αΒΗ", "Αβη", [])?;
        check_matches("ΑΒΗ", "Αβη", [(0..("ΑΒΗ".len()), 0)])
    }

    #[test]
    fn pattern_is_empty() -> Result<(), String> {
        for (pattern, expected) in [("", true), ("\0\0\0", true), ("abc", false)] {
            let empty = Pattern::from_str(pattern).is_empty();
            if empty != expected {
                return Err(format!(
                    "is_empty() for {pattern:?} expected {expected}, got {empty}"
                ));
            }
        }

        Ok(())
    }
}
