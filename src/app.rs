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

    //enterを押して現在再生しているファイル
    pub playing_file: Option<PathBuf>,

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
            playing_file: None,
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
        self.player.clear();
        self.quit = true;
    }

    pub fn play(&self, files: &[PathBuf], index: usize) {
        //情報を流し込むようなデザインにしたい。案はない。
        //パイプから名前を入れて表示する的な。

        if self.playing_file.is_some() {
            //すでに入ってるキューを初期化
            self.player.clear();
        }

        //indexは選んだファイルの位置
        for file in &files[index..] {
            let path = file;

            let file = match File::open(path) {
                Ok(path) => path,
                Err(_) => {
                    continue;
                }
            };

            let filebuf = BufReader::new(file);

            let source = match rodio::Decoder::try_from(filebuf) {
                Ok(source) => source,
                Err(e) => {
                    println!("decode failed: {:?}: {e} / {e:?}", path);
                    continue;
                }
            };

            self.player.append(source);
        }

        self.player.play();
    }
}
