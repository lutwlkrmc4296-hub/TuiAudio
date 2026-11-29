use std::io;
use color_eyre::{Result, eyre::Ok};
use crossterm::event::{self, Event};
use ratatui::{DefaultTerminal, Terminal, backend::CrosstermBackend};

fn main() -> Result<()> {

    let mut terminal = ratatui::init();

    terminal.draw(|frame| frame.render_widget("Everest", frame.area()))?;

    loop {
        if let Event::Key(_) = event::read()? {
            break;
        }
    }

    ratatui::restore();

    Ok(())
    
}

#[derive(Debug,Default)]
pub struct App {
    quit: bool,
}

impl App {

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.quit {
            //terminal.draw(|frame| self.draw(frame))?;
            //self.handle_events()?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> Result<()> {
        todo!()
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self) {}

}