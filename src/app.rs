//内部の状態とかを保持しておく構造体
use dirs::{audio_dir, home_dir};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct App {
    //appの変数をアプリ内で変更出来たら面白そう。
    //マイクラのコマンド的な。

    //manage loop continue
    pub quit: bool,

    pub current_dir: PathBuf,

    //カーソルを合わせてるファイル
    pub selected_file: usize,

    //enterを押して現在再生しているファイル
    pub playing_file: Option<PathBuf>,

    //current_dirのファイルパスをまとめとくやつ
    pub files: Vec<PathBuf>,
}

impl App {
    pub fn new() -> Self {
        Self {
            quit: false,
            current_dir: audio_dir().unwrap_or_else(|| home_dir().unwrap()),
            selected_file: 0,
            playing_file: None,
            files: App::get_pathes(&audio_dir().unwrap_or_else(|| home_dir().unwrap())),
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

    pub fn enter_dir(&mut self) {
        if self.files[self.selected_file].is_file() {
            //play
            //情報を流し込むようなデザインにしたい。案はない。
            //パイプから名前を入れて表示する的な?
            todo!()
        } else if self.files[self.selected_file].is_dir() {
            //move directory
            todo!()
        } else {
            unimplemented!()
        }
    }

    pub fn get_pathes(path: &Path) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = vec![];

        //std::path::PathBufのdocsにあるread_dirのexampleそのまんま
        for entry in path.read_dir().expect("read_dir call failed").flatten() {
            files.push(entry.path());
        }

        //これって配列初期化されてないからディレクトリ移動しても情報残ったまんま?
        files
    }

    pub fn sort(&mut self) {
        // i wanna make function to choose sort type
        self.files.sort();
    }

    pub fn down_select(&mut self) {
        if self.selected_file > self.files.len() {
            self.selected_file = self.files.len();
        } else {
            self.selected_file += 1;
        }
    }

    pub fn up_select(&mut self) {
        if self.selected_file < 1 {
            self.selected_file = 0;
        } else {
            self.selected_file -= 1;
        }
    }
}
