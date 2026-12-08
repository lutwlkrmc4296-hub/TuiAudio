use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect, Spacing},
    style::{Color, Style},
    widgets::{Block, List, Paragraph},
};

use crate::app::App;

pub struct UI {
    explorer_area: Rect,
    info_area: Rect,
    theme: Style,
}

impl UI {
    pub fn new(frame: &Frame) -> Self {
        //area setting
        let [explorer_area, info_area] =
            Layout::horizontal([Constraint::Fill(3), Constraint::Fill(4)])
                .spacing(Spacing::Overlap(4))
                .areas(frame.area());

        //color theme
        let theme = Style::default().fg(Color::Green);

        Self {
            explorer_area,
            info_area,
            theme,
        }
    }

    //ここ整理したい。
    //レンダリングする内容をstructでまとめる?
    pub fn render(self, app: &mut App, frame: &mut Frame) {
        //colour theme

        //ここ修正する。
        let Some(i) = app.list_state.selected() else {
            return;
        };

        //content
        let exproler = List::new(app.display.clone())
            .block(Block::bordered().title(app.current_dir.display().to_string()))
            .style(self.theme)
            .highlight_style(Style::new().reversed())
            .highlight_symbol("> ")
            .scroll_padding(4);

        let infos = Paragraph::new(i.to_string()).block(
            Block::bordered()
                .title(
                    app.files
                        .get(i)
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                )
                .border_style(self.theme)
                .border_type(ratatui::widgets::BorderType::Thick),
        );

        //render
        frame.render_stateful_widget(exproler, self.explorer_area, &mut app.list_state);
        frame.render_widget(infos, self.info_area);
    }
}
