//内部の状態とかを保持しておく構造体
use dirs::audio_dir;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct App {
    pub quit: bool,

    //開いてるディレクトリ
    pub current_dir: PathBuf,

    //カーソルを合わせてるファイル
    pub selected_file: Option<PathBuf>,

    //enterを押して現在再生しているファイル
    pub playing_file: Option<PathBuf>,

    //current_dirのファイル情報
    pub files: Vec<PathBuf>,
}

impl App {
    pub fn new() -> Self {
        Self {
            quit: false,
            current_dir: audio_dir().unwrap_or_else(|| dirs::home_dir().unwrap()),
            selected_file: None,
            playing_file: None,
            files: App::get_pathes(&audio_dir().unwrap_or_else(|| dirs::home_dir().unwrap())),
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

    pub fn get_pathes(path: &Path) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = vec![];

        for entry in path.read_dir().expect("read_dir call failed").flatten() {
            files.push(entry.path());
        }

        files
    }
}
