pub mod app;

pub mod event;

use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

//for error check
use color_eyre::Result;

use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};

//use other files
use event::{Event, EventHandler};

fn main() -> Result<()> {
    color_eyre::install();

    //construct App struct
    let mut app = App::new();

    //initialize ratatui
    let mut terminal = ratatui::init();

    terminal.draw(|frame| frame.render_widget("Everest", frame.area()))?;
    while !app.quit {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                break;
            }
        }
    }
    ratatui::restore();

    Ok(())
}

#[derive(Debug, Default)]
pub struct App {
    quit: bool,
    current_path: String,
}

impl App {

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> Result<()> {
        todo!()
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self) {}
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {}
}


