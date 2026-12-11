use color_eyre::eyre::Result;
//内部の状態とかを保持しておく構造体

use rodio::{MixerDeviceSink, Player};
use std::{
    fs::File,
    path::{Path, PathBuf},
    vec,
};

pub struct App {
    //appの変数をアプリ内で変更出来たら面白そう。
    //マイクラのコマンド的な。

    //manage loop continue
    pub quit: bool,

    //enterを押して現在再生しているファイル
    pub queue: Vec<String>,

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
            queue: vec![],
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

    pub fn play(&mut self, files: &[PathBuf], index: usize) {
        //情報を流し込むようなデザインにしたい。案はない。
        //パイプから名前を入れて表示する的な。

        //playされたら前にplayしてたやつを捨てる。
        //読み込んだファイルがエラーだと曲が消えたまま
        //エラーだったら今再生してる曲を再生したままにしたい。
        self.queue = vec![];
        self.player.clear();

        //indexは選んだファイルの位置
        for path in &files[index..] {
            let file = match File::open(path) {
                Ok(path) => path,
                Err(_) => {
                    continue;
                }
            };

            //let filebuf = BufReader::new(file); BufReaderで包んだやつをtry_fromに渡すと動かない。

            let source = match rodio::Decoder::try_from(file) {
                Ok(source) => source,
                Err(e) => {
                    if path.is_dir() {
                        continue;
                    }
                    println!("decode failed: {:?}: {e} / {e:?}", path);
                    continue;
                }
            };

            self.queue.push(
                path.file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap(),
            );
            self.player.append(source);
        }

        self.player.play();
    }

    pub fn now_playing(&self) -> String {
        if self.player.len() == 0 {
            return "Pick your music for today!".to_string();
        }

        self.queue[self.queue.len() - self.player.len()].clone()
    }
}
