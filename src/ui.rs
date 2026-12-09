use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect, Spacing},
    style::{Color, Style},
    widgets::{Block, List, Paragraph},
};

use crate::{app::App, browser::Browser};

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
                .spacing(Spacing::Overlap(0))
                .areas(frame.area());

        //color theme
        let theme = Style::default().fg(Color::White);

        Self {
            explorer_area,
            info_area,
            theme,
        }
    }

    //ここ整理したい。
    //レンダリングする内容をstructでまとめる?
    pub fn render(self, browser: &mut Browser, _app: &mut App, frame: &mut Frame) {
        //ここ修正する。
        let selected = browser.list_state.selected();

        let filename = selected
            .and_then(|i| browser.files.get(i))
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();

        let dir_name = browser
            .current_dir
            .file_name()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or("!unknown filename!".to_string());

        let filenames = if browser.display.is_empty() {
            vec!["no files".to_string()]
        } else {
            browser.display.clone()
        };

        //content
        let exproler = List::new(filenames)
            .block(Block::bordered().title(browser.current_dir.display().to_string()))
            .style(self.theme)
            .highlight_style(Style::new().reversed())
            .highlight_symbol("> ")
            .scroll_padding(4);

        let infos = Paragraph::new(filename.clone()).centered().block(
            Block::bordered()
                .title(dir_name)
                .border_style(self.theme)
                .border_type(ratatui::widgets::BorderType::Thick),
        );

        //render
        frame.render_stateful_widget(exproler, self.explorer_area, &mut browser.list_state);
        frame.render_widget(infos, self.info_area);
    }
}
