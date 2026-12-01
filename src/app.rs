//内部の状態とかを保持しておく構造体
use dirs::audio_dir;
use std::path::PathBuf;

#[derive(Debug, Default)]
pub struct App {
    pub quit: bool,

    //for left-pane explorer
    pub current_dir: PathBuf,

    pub selected_file: Option<PathBuf>,
}

impl App {
    pub fn new() -> Self {
        //windows environment
        let current_dir = audio_dir().unwrap_or_else(|| PathBuf::from("~"));

        Self {
            quit: false,
            current_dir: current_dir,
            selected_file: None,
        }
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.quit = true;
    }
}
