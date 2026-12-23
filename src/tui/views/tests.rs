use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{backend::TestBackend, Terminal};

use super::render_select_subtitle;
use crate::provider::SubtitleSearchResult;
use crate::tui::app::{App, AppStep};

#[test]
fn subtitle_list_scrolls_to_selected_release() {
    let mut app = App::new(vec![], vec![]);
    app.step = AppStep::SelectSubtitle;
    app.subtitles = (0..40)
        .map(|i| SubtitleSearchResult {
            provider: "Jimaku.cc".to_string(),
            title: format!("Release {i:02}"),
            episode: None,
            language: "JP".to_string(),
            download_url: format!("https://example.com/{i}"),
            file_format: "srt".to_string(),
        })
        .collect();

    for _ in 0..35 {
        app.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    }
    assert_eq!(app.selected_sub_idx, 35);

    let backend = TestBackend::new(100, 20);
    let mut terminal = Terminal::new(backend).expect("test terminal initializes");
    terminal
        .draw(|frame| render_select_subtitle(frame, frame.area(), &mut app))
        .expect("subtitle view renders");

    let rendered: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .flat_map(|cell| cell.symbol().chars())
        .collect();
    assert!(rendered.contains("Release 35"));
    assert!(!rendered.contains("Release 00"));
}
