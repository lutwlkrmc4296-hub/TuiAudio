//キー入力を受け付けるスレッドの作成
use std::{
    io::ErrorKind::TooManyLinks,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use color_eyre::{Result, eyre::Ok};
use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyEvent, MouseEvent};

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Tick,

    Key(KeyEvent),

    Mouse(MouseEvent),

    Resize(u16, u16),
}

pub struct EventHandler {
    #[allow(dead_code)]
    sender: mpsc::Sender<Event>,
    receiver: mpsc::Receiver<Event>,
    #[allow(dead_code)]
    handler: thread::JoinHandle<()>,
}

impl EventHandler {
    pub fn new(tick_rate: u64) -> Self {
        let tick_rate = Duration::from_millis(tick_rate);
        let (sender, receiver) = mpsc::channel();
        let handler = {
            let sender = sender.clone();

            //ratatuiチュートリアルからそのままパクってきた。
            thread::spawn(move || {
                let mut last_tick = Instant::now();
                loop {
                    let timeout = tick_rate
                        .checked_sub(last_tick.elapsed())
                        .unwrap_or(tick_rate);

                    if event::poll(timeout).expect("unable to poll for event") {
                        //ここでキーの読み取り。
                        match event::read().expect("unable to read event") {
                            //それぞれのEventに送る。
                            CrosstermEvent::Key(e) => {
                                //event to deal with key pressed
                                todo!()
                            }
                            CrosstermEvent::Mouse(e) => {
                                //event to deal with Mouse move or mouse click
                                todo!()
                            }
                            CrosstermEvent::Resize(w, h) => {
                                //culculate
                                todo!()
                            }
                            CrosstermEvent::FocusGained | CrosstermEvent::FocusLost => Ok(()), // no need to deal
                            _e => unimplemented!("{_e:#?}"), //exeption
                        }
                        .expect("failed to send terminal event")
                    }

                    if last_tick.elapsed() >= tick_rate {
                        //no input
                        sender.send(Event::Tick).expect("failed to send tick event");
                        last_tick = Instant::now();
                    }
                }
            })
        };

        Self {
            sender,
            receiver,
            handler,
        }
    }

    pub fn next() -> Result<Event> {
        todo!()
    }
}
