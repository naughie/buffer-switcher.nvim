use crate::buffer_list::{Candidates, List};

use glocal_states::{Buffer, Buffers, Tabpage, Tabs};

#[derive(Default)]
pub(super) struct Model {
    pub(super) visited: Tabs<Buffers<String>>,
    pub(super) lists: Tabs<List>,
}

pub(super) fn snapshot<E>(
    rows: impl Iterator<Item = Result<(Buffer, String, bool, bool), E>>,
) -> Result<Buffers<String>, E> {
    let mut buffers = Buffers::default();
    for row in rows {
        let (buf, path, listed, loaded) = row?;
        if listed && loaded && !path.is_empty() {
            buffers.set(buf, path);
        }
    }
    Ok(buffers)
}

impl Model {
    pub(super) fn candidates(&self, tab: Tabpage, cwd: &str, home: &str) -> Candidates {
        Candidates::new(&self.visited, tab, cwd, home)
    }

    pub(super) fn retain_live(&mut self, live: &[Tabpage]) {
        self.visited.retain(|tab, _| live.contains(&tab));
        self.lists.retain(|tab, _| live.contains(&tab));
    }

    pub(super) fn forget(&mut self, buf: Buffer) {
        self.lists.retain(|_, list| list.input != buf);
        self.unlist(buf);
    }

    fn unlist(&mut self, buf: Buffer) {
        for (_, buffers) in self.visited.iter_mut() {
            buffers.remove(buf);
        }
        for (_, list) in self.lists.iter_mut() {
            list.forget(buf);
        }
    }

    pub(super) fn visit(
        &mut self,
        tab: Tabpage,
        buf: Buffer,
        path: String,
        listed: bool,
        rename: bool,
    ) {
        if !listed || path.is_empty() {
            self.unlist(buf);
            return;
        }

        if rename {
            for (t, buffers) in self.visited.iter_mut() {
                if t != tab
                    && let Some(old) = buffers.get_mut(buf)
                {
                    old.clone_from(&path);
                }
            }
        }

        self.visited.get_or_default(tab).set(buf, path);
    }
}
