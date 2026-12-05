use ratatui::{
    Frame,
    layout::{Constraint, Layout, Spacing},
    widgets::{Block, List, Paragraph},
};

use crate::app::App;

pub fn render(app: &App, frame: &mut Frame) {
    //area setting
    let [explorer_area, info_area] = Layout::horizontal([Constraint::Fill(3), Constraint::Fill(4)])
        .spacing(Spacing::Overlap(4))
        .areas(frame.area());

    //content
    let exproler = List::new(app.display.clone())
        .block(Block::bordered().title(app.current_dir.display().to_string()))
        .highlight_symbol(">");

    let infos = Paragraph::new(app.selected_file.to_string()).block(
        Block::bordered().title(
            app.files
                .get(app.selected_file)
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        ),
    );
    //render
    frame.render_widget(exproler, explorer_area);
    frame.render_widget(infos, info_area);
}
