//内部の状態とかを保持しておく構造体
use dirs::audio_dir;
use std::path::PathBuf;

#[derive(Debug, Default)]
pub struct App {
    pub quit: bool,

    //開いてるディレクトリ
    pub current_dir: PathBuf,

    //カーソルを合わせてるファイル
    pub selected_file: Option<PathBuf>,

    //enterを押して現在再生しているファイル
    pub playing_file: Option<PathBuf>,
}

impl App {
    pub fn new() -> Self {
        Self {
            quit: false,
            current_dir: audio_dir().unwrap_or_else(|| dirs::home_dir().unwrap()),
            selected_file: None,
            playing_file: None,
        }
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.quit = true;
    }

    pub fn back_dir(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            self.current_dir = parent.to_path_buf();
        }
    }
}
