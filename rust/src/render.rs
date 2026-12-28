use crate::buffer_list::{Candidates, Row, Selection};
use crate::pattern::Pattern;
use crate::rank;

use my_ui::{Border, Document, Layout, Screen, Size, UnicodeWidthStr};

const FRAME: &str = "BufferSwitcherFrame";

const CURRENT: &str = " ꒰Current Tab ꒱";
const OTHER: &str = " ꒰Other Tabs ꒱";
const PAD: &str = "   ";
const SIDES: usize = 2 * (1 + PAD.len());

pub(super) fn layout(candidates: &Candidates, screen: &Screen, border: &Border) -> (Layout, usize) {
    let names = candidates
        .current
        .iter()
        .chain(&candidates.other)
        .map(|buf| buf.width);
    let content = names.fold(CURRENT.width().max(OTHER.width()), usize::max);
    let width = content.saturating_add(SIDES).max(screen.columns / 4);
    let height = candidates
        .current
        .len()
        .saturating_add(candidates.other.len())
        .saturating_add(if candidates.current.len() == 1 { 4 } else { 5 });

    let layout = screen.layout(border, Size::new(width, height), Size::new(width, 1), false);
    // Keep long paths searchable without padding every row past the window edge.
    let width = content.min(layout.main.width.saturating_sub(SIDES));
    (layout, width)
}

pub(super) fn results(
    candidates: &Candidates,
    width: usize,
    input: &str,
    mut selection: Selection,
) -> (Document<'static>, Selection) {
    let pattern = Pattern::from_str(input);
    let mut doc = Document::default();
    selection.reset();

    let inner = width.saturating_add(2 * PAD.len());
    let rule = "─".repeat(inner);
    for (current, title, items) in [
        (true, CURRENT, &candidates.current),
        (false, OTHER, &candidates.other),
    ] {
        let row = doc.push(format!("╭{rule}╮"));
        doc.highlight(row, 0..rule.len().saturating_add(6), FRAME);
        doc.text(
            row,
            "╭───".len(),
            title,
            "BufferSwitcherFrameTitle",
            "overlay",
        );

        for item in rank::rank(items, pattern) {
            let name = item.buffer.file.display_name();
            let padding = width
                .saturating_sub(item.buffer.width)
                .saturating_add(PAD.len());
            let line = format!("│{PAD}{name}{:padding$}│", "");
            let end = line.len().saturating_sub("│".len());
            let row = doc.push(line);
            doc.highlight(row, 0.."│".len(), FRAME);
            doc.highlight(row, end..end.saturating_add("│".len()), FRAME);
            let matches = item.ranges();
            if current && (!matches.is_empty() || items.len() == 1) {
                selection.rows.push(Row {
                    buf: item.buffer.id,
                    line: row,
                    end: end.saturating_sub(1),
                });
            }
            for range in matches {
                let offset = "│".len().saturating_add(PAD.len());
                doc.highlight(
                    row,
                    range.start.saturating_add(offset)..range.end.saturating_add(offset),
                    "BufferSwitcherMatched",
                );
            }
        }
        if current && items.len() != 1 {
            let row = usize::from(!selection.rows.is_empty());
            doc.below(row, format!("│{}│", " ".repeat(inner)), FRAME);
        }
        let row = doc.push(format!("╰{rule}╯"));
        doc.highlight(row, 0..rule.len().saturating_add(6), FRAME);
    }

    select(&mut doc, &selection);
    (doc, selection)
}

fn select(doc: &mut Document<'_>, selection: &Selection) {
    if let Some(row) = selection.current() {
        doc.select(row.line, "│ ".len()..row.end, "BufferSwitcherCursor");
    }
}

pub(super) fn highlight(selection: &Selection) -> Document<'static> {
    let mut doc = Document::default();
    select(&mut doc, selection);
    doc
}
