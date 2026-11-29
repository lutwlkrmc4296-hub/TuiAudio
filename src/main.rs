use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line,Text},
    widgets::{Block,Paragraph, Widget},
    DefaultTerminal,Frame
};
use std::io;

fn main() -> Result<()> {
    color_eyre::install();

    let mut terminal = ratatui::init();

    terminal.draw(|frame| frame.render_widget("Everest", frame.area()))?;
    loop {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                break;
            }
        }
    }

    println!("finished");
    ratatui::restore();

    Ok(())
}

#[derive(Debug, Default)]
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
    fn render(self, area: Rect, buf: &mut Buffer) {
        
    }
}