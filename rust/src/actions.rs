use crate::buffer_list::List;
use crate::render;
use crate::state::Model;

use glocal_states::{Buffer, Buffers, Tabpage};
use my_ui::{self as ui, Border, Client, Result, Screen, Ui};
use nvim_router::prelude::{Map, Object, api};

use tokio::sync::{Mutex, RwLock};

use std::env;
use std::mem;
use std::path::Path;

#[derive(Default)]
pub(super) struct State {
    border: RwLock<Border>,
    model: Mutex<Model>,
}

pub(super) enum Event {
    Border(Border),
    Startup(Tabpage, Buffers<String>),
    Tabs(Vec<Tabpage>),
    Visit {
        tab: Tabpage,
        buf: Buffer,
        path: String,
        listed: bool,
        rename: bool,
    },
    Forget(Buffer),
    Tab(Tabpage, Command),
}

pub(super) enum Command {
    Open,
    Close,
    Rank(Buffer, String),
    Next,
    Previous,
    OpenSelected,
}

pub(super) async fn apply(state: &State, nvim: &Client, event: Event) -> Result {
    match event {
        Event::Border(border) => *state.border.write().await = border,
        Event::Startup(tab, buffers) => {
            state.model.lock().await.visited.set(tab, buffers);
        }
        Event::Tabs(live) => state.model.lock().await.retain_live(&live),
        Event::Visit {
            tab,
            buf,
            path,
            listed,
            rename,
        } => {
            state
                .model
                .lock()
                .await
                .visit(tab, buf, path, listed, rename);
        }
        Event::Forget(buf) => state.model.lock().await.forget(buf),
        Event::Tab(tab, command) => {
            let mut model = state.model.lock().await;
            let ui = Ui {
                plugin: "buffer-switcher",
                tab,
            };

            match command {
                Command::Open => open(nvim, ui, &mut model, &state.border).await?,
                Command::Close => close(nvim, ui, &mut model).await?,
                Command::Rank(buf, text) => rank(nvim, ui, &mut model, buf, &text).await?,
                Command::Next => step(nvim, ui, &mut model, true).await?,
                Command::Previous => step(nvim, ui, &mut model, false).await?,
                Command::OpenSelected => open_selected(nvim, ui, &mut model).await?,
            }
        }
    }
    Ok(())
}

async fn open(nvim: &Client, ui: Ui, state: &mut Model, border: &RwLock<Border>) -> Result {
    let cwd: String = nvim
        .request::<api::NvimCallFunction, _>(("getcwd", ()))
        .await?;
    let home = env::home_dir();
    let home = home.as_deref().and_then(Path::to_str).unwrap_or_default();
    let candidates = state.candidates(ui.tab, &cwd, home);

    let screen = Screen::read(nvim).await?;
    let border = border.read().await;
    let (layout, width) = render::layout(&candidates, &screen, &border);
    let main = ui
        .show(nvim, "results", &border, layout.main, Default::default())
        .await?;

    let opts = ui::Options {
        companion: true,
        close_pair: true,
        ..Default::default()
    };
    let input = ui
        .show(nvim, "input", &border, layout.companion, opts)
        .await?;
    drop(border);

    // Set wrap after opening the input so it inherits the editor's setting.
    nvim.request::<api::NvimSetOptionValue, Object>(("wrap", false, Map([("win", main.win.id())])))
        .await?;
    let (doc, selection) = render::results(&candidates, width, "", Default::default());
    doc.draw(nvim, main, false).await?;

    if state.lists.get(ui.tab).map(|old| old.input) == Some(input.buf) {
        ui::replace(nvim, input.buf, &[]).await?;
    }
    state.lists.set(
        ui.tab,
        List {
            input: input.buf,
            candidates,
            width,
            selection,
        },
    );
    ui::command(nvim, input.win, "startinsert").await
}

async fn rank(nvim: &Client, ui: Ui, state: &mut Model, buf: Buffer, text: &str) -> Result {
    if let Some(list) = state.lists.get_mut(ui.tab)
        && list.input == buf
        && ui.panel(true).await.is_some_and(|input| input.buf == buf)
        && let Some(main) = ui.panel(false).await
    {
        let (doc, selection) = render::results(
            &list.candidates,
            list.width,
            text,
            mem::take(&mut list.selection),
        );
        doc.draw(nvim, main, false).await?;
        list.selection = selection;
    }
    Ok(())
}

async fn close(nvim: &Client, ui: Ui, state: &mut Model) -> Result {
    if ui.panel(false).await.is_none() || state.lists.remove(ui.tab).is_none() {
        return Ok(());
    }

    if let Some(input) = ui.panel(true).await {
        ui::command(nvim, input.win, "stopinsert").await?;
    }
    ui.close(nvim, false).await
}

async fn step(nvim: &Client, ui: Ui, state: &mut Model, forward: bool) -> Result {
    if let Some(list) = state.lists.get_mut(ui.tab)
        && let Some(main) = ui.panel(false).await
    {
        list.selection.step(forward);
        render::highlight(&list.selection)
            .update(nvim, main)
            .await?;
    }
    Ok(())
}

async fn open_selected(nvim: &Client, ui: Ui, state: &mut Model) -> Result {
    let Some(buf) = state
        .lists
        .get(ui.tab)
        .and_then(|list| list.selection.current())
        .map(|row| row.buf)
    else {
        return Ok(());
    };
    if ui.panel(false).await.is_none() {
        return Ok(());
    }

    ui::close_all(nvim, ui.tab).await?;
    state.lists.remove(ui.tab);
    nvim.request::<api::NvimExecLua, Object>((
        r#"
local tab, buf = ...
local api = vim.api
if api.nvim_get_current_tabpage() ~= tab or not api.nvim_buf_is_valid(buf) then return end
vim.cmd.stopinsert()
api.nvim_set_current_buf(buf)
"#,
        (ui.tab.id(), buf.id()),
    ))
    .await?;
    Ok(())
}
