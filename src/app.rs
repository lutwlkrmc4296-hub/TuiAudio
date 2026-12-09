use color_eyre::eyre::{Ok, Result};
//内部の状態とかを保持しておく構造体
use dirs::{audio_dir, home_dir};
use ratatui::widgets::ListState;
use rodio::{MixerDeviceSink, Player};
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
};

pub struct App {
    //appの変数をアプリ内で変更出来たら面白そう。
    //マイクラのコマンド的な。

    //manage loop continue
    pub quit: bool,

    pub current_dir: PathBuf,

    //カーソルを合わせてるファイル
    pub list_state: ListState,

    //enterを押して現在再生しているファイル
    pub playing_file: Option<PathBuf>,

    //current_dirのファイルパスをまとめとくやつ
    pub files: Vec<PathBuf>,

    //画面に表示するファイル名(上限数は後で決める。)
    pub display: Vec<String>,

    //rodio
    #[allow(dead_code)]
    handle: MixerDeviceSink,

    player: Player,
}

impl App {
    pub fn new() -> Result<Self> {
        let current_dir = audio_dir().unwrap_or_else(|| home_dir().unwrap());
        let files = App::get_pathes(&current_dir);
        let display = App::make_display(&files);
        let mut list_state = ListState::default();
        let handle =
            rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
        let player = rodio::Player::connect_new(handle.mixer());
        list_state.select(if files.is_empty() { None } else { Some(0) });

        Ok(Self {
            quit: false,
            current_dir,
            list_state,
            playing_file: None,
            files,
            display,
            handle,
            player,
        })
    }

    //made by claude
    fn path_to_name(path: &Path) -> String {
        path.file_name() // Option<&OsStr>
            .map(|n| n.to_string_lossy().into_owned()) // Cow<str> -> String
            .unwrap_or_default() // None なら空文字
    }
    pub fn make_display(files: &[PathBuf]) -> Vec<String> {
        files
            .iter()
            .map(|p| {
                let name = App::path_to_name(p);
                if p.is_dir() {
                    format!("/{}", name)
                } else {
                    name
                }
            })
            .collect()
    }

    pub fn tick(&self) {}

    pub fn quit(&mut self) {
        self.quit = true;
    }

    pub fn back_dir(&mut self) {
        if let Some(parent) = self.current_dir.parent() {
            self.current_dir = parent.to_path_buf();
            self.move_dir();
        }
    }

    pub fn enter_dir(&mut self) {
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

            self.player.append(source);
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
        self.files = App::get_pathes(&self.current_dir);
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

    fn is_audio(path: &Path) -> bool {
        //made by claude
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("wav") || e.eq_ignore_ascii_case("m4a"))
            .unwrap_or(false)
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
