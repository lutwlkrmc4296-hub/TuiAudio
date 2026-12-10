use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{app::App, browser::Browser};

pub fn action(browser: &mut Browser, app: &mut App, key_event: KeyEvent) {
    match key_event.code {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => {
            app.quit()
        }
        KeyCode::Char('h') => {
            browser.back_dir();
        }
        KeyCode::Char('j') => {
            browser.down_select();
        }
        KeyCode::Char('k') => {
            browser.up_select();
        }
        KeyCode::Char('l') => {
            browser.selected(app);
        }
        KeyCode::Enter => {
            let Some(i) = browser.list_state.selected() else {
                //選んでるファイルのindexを取得
                return;
            };
            app.play(&browser.files.clone(), i);
        }
        _ => {}
    };
}
