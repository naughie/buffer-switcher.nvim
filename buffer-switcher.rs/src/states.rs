use crate::buffer_list::BufferList;
use crate::model::{self, BufferUpdate, Ranking};
use crate::pattern::Pattern;

use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Debug, Default)]
struct Buffers {
    current_tab: BufferList,
    other_tabs: BufferList,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct States(Arc<Mutex<Buffers>>);

impl States {
    pub(crate) async fn update(&self, update: BufferUpdate) {
        let mut states = self.0.lock().await;
        states.current_tab = update.current_tab;
        states.other_tabs = update.other_tabs;
    }

    pub(crate) async fn ranking(&self, input: Pattern<'_>) -> Ranking {
        let states = self.0.lock().await;
        model::ranking(&states.current_tab, &states.other_tabs, input)
    }
}
