use crate::actions::{self, Command, Event, State};
use crate::state::snapshot;

use glocal_states::{Buffer, Tabpage};
use my_ui::{Border, Client, Error, Result, report};
use nvim_router::prelude::{Array, FromParams as _, NeovimHandler, Nil, Object};

use tokio::io::Stdout;

#[derive(Default)]
pub struct Handler {
    state: State,
}

impl NeovimHandler<Stdout> for Handler {
    type Response = std::result::Result<Nil, &'static str>;

    async fn handle_request(&self, _: &str, _: Array, _: Client) -> Self::Response {
        Err("Unknown request")
    }

    async fn handle_notify(&self, name: &str, args: Array, nvim: Client) {
        let result = match decode(name, args) {
            Ok(event) => actions::apply(&self.state, &nvim, event).await,
            Err(e) => Err(e),
        };
        if result.is_err() {
            report(&nvim, &format!("buffer-switcher::{name}"), result).await;
        }
    }
}

fn decode(name: &str, args: Array) -> Result<Event> {
    let command = match name {
        "border" => {
            let (border,) = <(Array,)>::from_params(args)?;
            return Ok(Event::Border(Border::decode(border)?));
        }
        "startup" => {
            let (tab, rows) = <(Tabpage, Array)>::from_params(args)?;
            let rows = rows.into_iter().filter_map(|row| match row {
                Object::Array(row) => Some(<(Buffer, String, bool, bool)>::from_params(row)),
                _ => None,
            });
            return Ok(Event::Startup(tab, snapshot(rows)?));
        }
        "tabs" => return Ok(Event::Tabs(<(Vec<Tabpage>,)>::from_params(args)?.0)),
        "visit" => {
            let (tab, buf, path, listed, rename) =
                <(Tabpage, Buffer, String, bool, bool)>::from_params(args)?;
            return Ok(Event::Visit {
                tab,
                buf,
                path,
                listed,
                rename,
            });
        }
        "forget" => return Ok(Event::Forget(<(Buffer,)>::from_params(args)?.0)),
        "rank" => {
            let (tab, buf, text) = <(Tabpage, Buffer, String)>::from_params(args)?;
            return Ok(Event::Tab(tab, Command::Rank(buf, text)));
        }
        "open" => Command::Open,
        "close" => Command::Close,
        "select_next" => Command::Next,
        "select_prev" => Command::Previous,
        "open_selected_buf" => Command::OpenSelected,
        _ => return Err(Error::Invalid("Unknown buffer action")),
    };

    let (tab,) = <(Tabpage,)>::from_params(args)?;
    Ok(Event::Tab(tab, command))
}
