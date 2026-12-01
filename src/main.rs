//modules
pub mod app;

pub mod event;

pub mod tui;

pub mod ui;

//-------------------
//use crates
use color_eyre::Result;
use ratatui::{
    DefaultTerminal, Terminal,
    backend::CrosstermBackend,
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};
use std::io::stderr;

//use other files
use app::App;
use event::{Event, EventHandler};
use tui::Tui;

fn main() -> Result<()> {
    color_eyre::install();

    //construct App struct
    let mut app = App::new();

    //initialize struct
    let backend = CrosstermBackend::new(std::io::stderr());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(250);
    let mut tui = Tui::new(terminal, events);

    //set panic_hook and raw_mode
    tui.enter()?;

    while !app.quit {
        //描画実行
        //描画内容は別で
        tui.draw(&mut app)?;

        //processing for each enum Event

        //match tui.events.next()? {}
    }

    Ok(())
}
