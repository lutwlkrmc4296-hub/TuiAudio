use ratatui::Frame;

use crate::app::App;

pub fn render(_app: &mut App, frame: &mut Frame) {
    frame.render_widget("", frame.area())
}

enum Screen {
    Main,
    Exproler,
    CommandLine,
}

impl Screen {}
