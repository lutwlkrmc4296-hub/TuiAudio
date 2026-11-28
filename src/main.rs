use std::io;
use color_eyre::Result;
use crossterm::terminal;
use ratatui::{DefaultTerminal, Terminal, backend::CrosstermBackend};

fn main() -> Result<()> {

    ratatui::run(|terimanl| App::default().run(terminal))
    
}

#[derive(Debug,Default)]
pub struct App {
    quit: bool,
}

impl App {

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.quit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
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