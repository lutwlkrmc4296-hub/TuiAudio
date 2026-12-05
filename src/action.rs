use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::App;

pub fn action(app: &mut App, key_event: KeyEvent) {
    match key_event.code {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => {
            app.quit()
        }
        KeyCode::Char('h') => {
            app.back_dir();
        }
        KeyCode::Char('j') => {
            app.down_select();
        }
        KeyCode::Char('k') => {
            app.up_select();
        }
        //KeyCode::Char('l') => {
        //    app.enter_dir();
        //}
        _ => {}
    };
}
