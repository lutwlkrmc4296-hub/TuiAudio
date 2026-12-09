use color_eyre::eyre::Result;
//内部の状態とかを保持しておく構造体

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

    //rodio
    #[allow(dead_code)]
    handle: MixerDeviceSink,

    pub player: Player,
}

impl App {
    pub fn new() -> Result<Self> {
        let handle =
            rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
        let player = rodio::Player::connect_new(handle.mixer());

        Ok(Self {
            quit: false,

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

    pub fn is_audio(path: &Path) -> bool {
        //made by claude
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("wav") || e.eq_ignore_ascii_case("m4a"))
            .unwrap_or(false)
    }
}
