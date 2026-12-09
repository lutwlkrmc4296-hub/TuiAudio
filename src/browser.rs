use dirs::{audio_dir, home_dir};
use ratatui::widgets::ListState;
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
};

use crate::app::App;

pub struct Browser {
    pub current_dir: PathBuf,
    //カーソルを合わせてるファイル
    pub list_state: ListState,

    //enterを押して現在再生しているファイル
    pub playing_file: Option<PathBuf>,

    //current_dirのファイルパスをまとめとくやつ
    pub files: Vec<PathBuf>,

    //画面に表示するファイル名(上限数は後で決める。)
    pub display: Vec<String>,
}
impl Browser {
    pub fn new() -> Self {
        let current_dir = audio_dir().unwrap_or_else(|| home_dir().unwrap());
        let mut files = Browser::get_pathes(&current_dir);
        let display = App::make_display(&files);
        let mut list_state = ListState::default();
        list_state.select(if files.is_empty() { None } else { Some(0) });
        files.sort();
        Self {
            current_dir,
            list_state,
            playing_file: None,
            files,
            display,
        }
    }
    pub fn back_dir(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            self.current_dir = parent.to_path_buf();
            self.move_dir();
        }
    }

    pub fn enter_dir(&mut self, app: &App) {
        let Some(i) = self.list_state.selected() else {
            return;
        };

        if self.files.is_empty() {
            return;
        }

        if self.files[i].is_file() {
            //play
            //情報を流し込むようなデザインにしたい。案はない。
            //パイプから名前を入れて表示する的な。

            let file = BufReader::new(File::open(&self.files[i]).unwrap());

            let source = rodio::Decoder::try_from(file).unwrap();

            app.player.append(source);
        } else if self.files[i].is_dir() {
            //move directory

            self.current_dir = self.files[i].clone(); //なぜかcloneが必要
            self.move_dir();
        } else {
            unimplemented!("unknown files selected")
        }
    }

    fn move_dir(&mut self) {
        self.list_state.select_first();
        self.files = Browser::get_pathes(&self.current_dir);
        self.sort();
        self.display = App::make_display(&self.files.clone());
    }

    pub fn get_pathes(path: &Path) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = vec![];

        //std::path::PathBufのdocsにあるread_dirのexampleそのまんま

        for entry in path.read_dir().expect("read_dir call failed").flatten() {
            let p = entry.path();
            if p.is_dir() || App::is_audio(&p) {
                files.push(entry.path());
            }
        }
        files
    }
    pub fn sort(&mut self) {
        // i wanna make function to choose sort type
        self.files.sort();
    }

    pub fn down_select(&mut self) {
        self.list_state.select_next();
    }

    pub fn up_select(&mut self) {
        self.list_state.select_previous();
    }
}
