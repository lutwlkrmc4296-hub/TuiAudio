//modules
pub mod app;

pub mod event;

pub mod tui;

pub mod ui;

pub mod action;

//------------------------------------
//use crates

use color_eyre::Result;
use ratatui::{Terminal, backend::CrosstermBackend};

//use other files
use app::App;
use event::{Event, EventHandler};
use tui::Tui;

fn main() -> Result<()> {
    color_eyre::install()?;

    //construct App struct
    let mut app = App::new()?;

    //initialize struct
    let backend = CrosstermBackend::new(std::io::stderr());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(250);

    let mut tui = Tui::new(terminal, events);

    //ソートするタイミングがわからん
    //初期化するとき、更新するときにソートするかも
    app.sort();

    //set panic_hook and raw_mode
    tui.enter()?;

    while !app.quit {
        //描画実行
        tui.draw(&mut app)?;

        match tui.events.next()? {
            //キーの入力以外受け付けない。
            Event::Tick => {}
            Event::Key(key_event) => action::action(&mut app, key_event),
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
        }
    }

    tui.exit()?;
    Ok(())
}
