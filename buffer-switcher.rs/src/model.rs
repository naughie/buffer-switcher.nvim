use crate::buffer_list::{BufferId, BufferList};
use crate::pattern::{Pattern, Target};
use crate::rank::{self, Item, Match};

pub struct BufferUpdate {
    pub(crate) current_tab: BufferList,
    pub(crate) other_tabs: BufferList,
}

#[derive(Default)]
pub struct Ranking(pub(crate) Option<[Vec<RankedBuffer>; 2]>);

pub(crate) struct RankedBuffer {
    pub(crate) id: BufferId,
    pub(crate) name: String,
    pub(crate) metadata: (i64,),
    pub(crate) matched: Match,
}

pub(crate) fn ranking(current: &BufferList, other: &BufferList, input: Pattern<'_>) -> Ranking {
    fn collect<'a>(items: impl IntoIterator<Item = Item<'a>>) -> Vec<RankedBuffer> {
        items
            .into_iter()
            .map(|item| RankedBuffer {
                id: item.buf_id,
                name: item.content.display_name().to_owned(),
                metadata: item.metadata,
                matched: item.matched,
            })
            .collect()
    }

    Ranking(Some([
        collect(rank::rank(current, input)),
        collect(rank::rank(other, input)),
    ]))
}

pub(crate) fn display_path(path: &str, cwd: &str, home_dir: &str) -> Target {
    if let Some(rest) = path.strip_prefix(cwd) {
        let mut path = Target::with_capacity(rest.len() + 1);
        path.push('.');
        path.push_str(rest);
        path
    } else if let Some(rest) = path.strip_prefix(home_dir) {
        let mut path = Target::with_capacity(rest.len() + 1);
        path.push('~');
        path.push_str(rest);
        path
    } else {
        Target::from_str(path)
    }
}
