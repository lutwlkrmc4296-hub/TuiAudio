//内部の状態とかを保持しておく構造体を書くファイル。
use color_eyre::Result;
use ratatui::Frame;

#[derive(Debug, Default)]
pub struct App {
    pub quit: bool,

    //for left-pane explorer
    pub current_path: String,
}

impl App {
    fn draw(&self, frame: &mut Frame) {
        todo!()
    }

    fn handle_events(&mut self) -> Result<()> {
        todo!()
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self) {}
}
