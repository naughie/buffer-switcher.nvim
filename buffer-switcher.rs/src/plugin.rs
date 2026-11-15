use crate::buffer_list::{Buffer, BufferId, BufferList};
use crate::model::{self, BufferUpdate, RankedBuffer, Ranking};
use crate::pattern::Pattern;
use crate::rank::MatchIntoIter;
use crate::states::States;

use nvim_router::prelude::{
    Array, ArrayIter, Bin, DecodeError, FromParams, IntoResponse, Map, Neovim,
    NeovimHandler as Handler, NeovimWriter, Nil, Object, Untagged,
};

use std::convert::Infallible;
use std::vec::IntoIter;

pub struct RankInput(Bin);

impl FromParams for RankInput {
    fn from_params(params: Array) -> Result<Self, DecodeError> {
        let (input,) = <(Bin,)>::from_params(params)?;
        input.as_str().map_err(DecodeError::InvalidUtf8)?;
        Ok(Self(input))
    }
}

impl RankInput {
    fn pattern(&self) -> Pattern<'_> {
        Pattern::from_str(self.0.as_str().expect("rank input UTF-8 was checked"))
    }
}

impl FromParams for BufferUpdate {
    fn from_params(params: Array) -> Result<Self, DecodeError> {
        let (current, other, cwd) = <(Array, Array, Bin)>::from_params(params)?;
        let cwd = cwd.as_str().map_err(DecodeError::InvalidUtf8)?;
        let home_dir = std::env::home_dir();
        let home_dir = home_dir
            .as_ref()
            .and_then(|path| path.to_str())
            .unwrap_or_default();

        Ok(Self {
            current_tab: to_list(current, cwd, home_dir),
            other_tabs: to_list(other, cwd, home_dir),
        })
    }
}

fn to_list(buffers: Array, cwd: &str, home_dir: &str) -> BufferList {
    buffers
        .filter_map(|value| {
            let Object::Array(value) = value else {
                return None;
            };
            let (id, path, metadata) = <(i64, Bin, Array)>::from_params(value).ok()?;
            let (tab,) = <(i64,)>::from_params(metadata).ok()?;
            let path = path.as_str().ok()?;
            Some(Buffer {
                id: BufferId(id),
                file: model::display_path(path, cwd, home_dir),
                metadata: (tab,),
            })
        })
        .collect()
}

type EncodedBuffer = (i64, String, (i64,), ArrayIter<Matches>);
type EncodedBuffers = ArrayIter<Buffers>;

impl IntoResponse for Ranking {
    type Value = Untagged<Map<[(&'static str, EncodedBuffers); 2]>, Nil>;
    type Error = Infallible;

    fn into_response(self) -> Result<Self::Value, Infallible> {
        Ok(match self.0 {
            Some([current, other]) => Untagged::Left(Map([
                ("current_tab", ArrayIter(Buffers(current.into_iter()))),
                ("other_tabs", ArrayIter(Buffers(other.into_iter()))),
            ])),
            None => Untagged::Right(Nil),
        })
    }
}

pub struct Buffers(IntoIter<RankedBuffer>);

impl Iterator for Buffers {
    type Item = EncodedBuffer;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|item| {
            (
                item.id.0,
                item.name,
                item.metadata,
                ArrayIter(Matches(item.matched.into_iter())),
            )
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl ExactSizeIterator for Buffers {}

pub struct Matches(MatchIntoIter);

impl Iterator for Matches {
    type Item = Map<[(&'static str, usize); 2]>;

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }

    fn next(&mut self) -> Option<Self::Item> {
        self.0
            .next()
            .map(|range| Map([("start_idx", range.start), ("end_idx", range.end)]))
    }
}

impl ExactSizeIterator for Matches {}

#[derive(Debug, Clone, Default)]
pub struct NeovimHandler {
    states: States,
}

impl<W: NeovimWriter> Handler<W> for NeovimHandler {
    type Request = Result<RankInput, DecodeError>;
    type Notification = Result<BufferUpdate, DecodeError>;
    type Response = Ranking;

    fn new() -> Self {
        Self::default()
    }

    async fn handle_request(
        &self,
        name: &str,
        params: Self::Request,
        _neovim: Neovim<W>,
    ) -> Ranking {
        if name != "rank" {
            return Ranking::default();
        }
        let Ok(input) = params else {
            return Ranking::default();
        };

        self.states.ranking(input.pattern()).await
    }

    async fn handle_notify(&self, name: &str, params: Self::Notification, _neovim: Neovim<W>) {
        if name == "update_buffers"
            && let Ok(update) = params
        {
            self.states.update(update).await;
        }
    }
}
