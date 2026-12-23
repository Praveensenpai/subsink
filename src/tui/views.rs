use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
    Frame,
};

use super::app::App;
use super::theme::*;

pub fn render_select_video(frame: &mut Frame<'_>, area: Rect, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    render_video_picker(frame, chunks[0], app);
    let right_info = build_video_info(app);
    let details = Paragraph::new(right_info).block(default_block("Video Details"));
    frame.render_widget(details, chunks[1]);
}

fn render_video_picker(frame: &mut Frame<'_>, area: Rect, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(5)])
        .split(area);

    let search_bar = Paragraph::new(format!("❯ {}", app.video_filter))
        .block(active_block("Filter Video Files (Type to search)"))
        .style(Style::default().fg(COLOR_HIGHLIGHT));
    frame.render_widget(search_bar, chunks[0]);

    let items: Vec<ListItem> = app
        .filtered_video_indices
        .iter()
        .enumerate()
        .map(|(display_idx, &real_idx)| build_video_list_item(app, display_idx, real_idx))
        .collect();

    let title = video_list_title(app);
    let list = List::new(items).block(default_block(&title));
    let selected = if app.filtered_video_indices.is_empty() {
        None
    } else {
        Some(app.selected_video_idx)
    };
    app.video_list_state.select(selected);
    frame.render_stateful_widget(list, chunks[1], &mut app.video_list_state);
}

fn build_video_list_item(app: &App, display_idx: usize, real_idx: usize) -> ListItem<'static> {
    let path = &app.videos[real_idx];
    let name = path.file_name().and_then(|f| f.to_str()).unwrap_or("video");
    let has_sub = app
        .video_has_subtitles
        .get(real_idx)
        .copied()
        .unwrap_or(false);
    let is_selected = display_idx == app.selected_video_idx;
    let style = if is_selected {
        style_selected()
    } else {
        style_normal()
    };
    let prefix = if is_selected { " ❯ " } else { "   " };
    let mut spans = vec![Span::styled(prefix, style)];
    if has_sub {
        spans.push(Span::styled(
            "[SUB] ",
            Style::default()
                .fg(COLOR_SUCCESS)
                .add_modifier(Modifier::BOLD),
        ));
    }
    spans.push(Span::styled(name.to_string(), style));
    Line::from(spans).into()
}

fn video_list_title(app: &App) -> String {
    let count = app.filtered_video_indices.len();
    let subbed_count = app.video_has_subtitles.iter().filter(|&&has| has).count();
    if app.hide_subtitled_videos && subbed_count > 0 {
        format!(
            "Discovered Videos ({} • {} subbed hidden)",
            count, subbed_count
        )
    } else if subbed_count > 0 {
        format!("Discovered Videos ({} • {} subbed)", count, subbed_count)
    } else {
        format!("Discovered Videos ({})", count)
    }
}

fn labeled_line(label: &str, value: Span<'static>, color: Color) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            label.to_string(),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ),
        value,
    ])
}

fn build_video_info(app: &App) -> Vec<Line<'static>> {
    let Some(&real_idx) = app.filtered_video_indices.get(app.selected_video_idx) else {
        return vec![Line::from("No video file selected.")];
    };

    let path = &app.videos[real_idx];
    let has_sub = app
        .video_has_subtitles
        .get(real_idx)
        .copied()
        .unwrap_or(false);
    let meta = crate::parser::parse_anime_filename(path);
    let size_str = std::fs::metadata(path)
        .map(|m| format!("{:.1} MB", m.len() as f64 / 1_048_576.0))
        .unwrap_or_else(|_| "Unknown".into());
    let file_name = path
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or("")
        .to_string();
    let sub_span = if has_sub {
        Span::styled("Present", Style::default().fg(COLOR_SUCCESS))
    } else {
        Span::styled("Missing", Style::default().fg(COLOR_HIGHLIGHT))
    };

    vec![
        labeled_line("File: ", Span::raw(file_name), COLOR_ACCENT),
        labeled_line("Size: ", Span::raw(size_str), COLOR_ACCENT),
        labeled_line("Detected Title: ", Span::raw(meta.title), COLOR_HIGHLIGHT),
        labeled_line(
            "Detected Episode: ",
            Span::raw(meta.episode.unwrap_or_else(|| "None".into())),
            COLOR_HIGHLIGHT,
        ),
        labeled_line("Subtitles: ", sub_span, COLOR_ACCENT),
        Line::from(vec![
            Span::styled("Full Path: ", Style::default().fg(COLOR_MUTED)),
            Span::styled(path.display().to_string(), Style::default().fg(COLOR_MUTED)),
        ]),
    ]
}

pub fn render_search_anime(frame: &mut Frame<'_>, area: Rect, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    render_anime_picker(frame, chunks[0], app);
    let right_info = build_anime_info(app);
    let details = Paragraph::new(right_info).block(default_block("Anime Metadata"));
    frame.render_widget(details, chunks[1]);
}

fn render_anime_picker(frame: &mut Frame<'_>, area: Rect, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(5)])
        .split(area);

    let search_bar = Paragraph::new(format!("❯ {}", app.anime_query))
        .block(active_block("Search Anime Title (Type to search live)"))
        .style(Style::default().fg(COLOR_HIGHLIGHT));
    frame.render_widget(search_bar, chunks[0]);

    let items: Vec<ListItem> = app
        .filtered_anime_indices
        .iter()
        .enumerate()
        .map(|(display_idx, &real_idx)| {
            let entry = &app.anime_entries[real_idx];
            let is_selected = display_idx == app.selected_anime_idx;
            let style = if is_selected {
                style_selected()
            } else {
                style_normal()
            };
            let prefix = if is_selected { " ❯ " } else { "   " };
            ListItem::new(format!("{}{}", prefix, entry)).style(style)
        })
        .collect();

    let title = format!("Database Matches ({})", app.filtered_anime_indices.len());
    let list = List::new(items).block(default_block(&title));
    let selected = if app.filtered_anime_indices.is_empty() {
        None
    } else {
        Some(app.selected_anime_idx)
    };
    app.anime_list_state.select(selected);
    frame.render_stateful_widget(list, chunks[1], &mut app.anime_list_state);
}

fn build_anime_info(app: &App) -> Vec<Line<'static>> {
    let Some(&real_idx) = app.filtered_anime_indices.get(app.selected_anime_idx) else {
        return vec![Line::from("No anime entry selected.")];
    };

    let entry = &app.anime_entries[real_idx];
    let mut lines = vec![Line::from(vec![
        Span::styled(
            "Romaji: ",
            Style::default()
                .fg(COLOR_ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(entry.name.clone()),
    ])];
    if let Some(ref en) = entry.english_name {
        lines.push(Line::from(vec![
            Span::styled(
                "English: ",
                Style::default()
                    .fg(COLOR_ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(en.clone()),
        ]));
    }
    if let Some(ref jp) = entry.japanese_name {
        lines.push(Line::from(vec![
            Span::styled(
                "Japanese: ",
                Style::default()
                    .fg(COLOR_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(jp.clone()),
        ]));
    }

    lines.push(Line::from(build_provider_badges(entry)));
    lines
}

fn build_provider_badges(entry: &crate::provider::UnifiedAnimeEntry) -> Vec<Span<'static>> {
    let mut badges = vec![Span::styled(
        "Providers: ",
        Style::default().fg(COLOR_MUTED),
    )];
    if entry.jimaku_id.is_some() {
        badges.push(Span::styled(
            "[Jimaku.cc] ",
            Style::default()
                .fg(COLOR_JIMAKU)
                .add_modifier(Modifier::BOLD),
        ));
    }
    if entry.kitsunekko_slug.is_some() {
        badges.push(Span::styled(
            "[Kitsunekko] ",
            Style::default()
                .fg(COLOR_KITSU)
                .add_modifier(Modifier::BOLD),
        ));
    }
    badges
}

pub fn render_select_subtitle(frame: &mut Frame<'_>, area: Rect, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    render_subtitle_picker(frame, chunks[0], app);
    let right_info = build_subtitle_info(app);
    let details = Paragraph::new(right_info)
        .block(default_block("Release Details"))
        .wrap(Wrap { trim: false });
    frame.render_widget(details, chunks[1]);
}

fn truncate_title(s: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let mut chars = s.chars();
    let count = s.chars().count();
    if count <= max_chars {
        s.to_owned()
    } else {
        let truncated: String = chars.by_ref().take(max_chars.saturating_sub(1)).collect();
        format!("{}…", truncated)
    }
}

fn render_subtitle_picker(frame: &mut Frame<'_>, area: Rect, app: &mut App) {
    // prefix(3) + "[XX] "(6) + "[Provider] "(~14) + 2 borders = ~25 overhead
    let avail_title_width = (area.width as usize).saturating_sub(25);

    let items: Vec<ListItem> = app
        .subtitles
        .iter()
        .enumerate()
        .map(|(i, sub)| {
            let is_selected = i == app.selected_sub_idx;
            let style = if is_selected {
                style_selected()
            } else {
                style_normal()
            };
            let prefix = if is_selected { " ❯ " } else { "   " };
            let prov_color = if sub.provider == "Jimaku.cc" {
                COLOR_JIMAKU
            } else {
                COLOR_KITSU
            };
            let display_title = truncate_title(&sub.title, avail_title_width);
            Line::from(vec![
                Span::raw(prefix),
                Span::styled(
                    format!("[{}] ", sub.language),
                    Style::default().fg(COLOR_SUCCESS),
                ),
                Span::styled(
                    format!("[{}] ", sub.provider),
                    Style::default().fg(prov_color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(display_title, style),
            ])
            .into()
        })
        .collect();

    let title = format!("Available Subtitle Releases ({})", app.subtitles.len());
    let list = List::new(items).block(active_block(&title));
    let selected = if app.subtitles.is_empty() {
        None
    } else {
        Some(app.selected_sub_idx)
    };
    app.subtitle_list_state.select(selected);
    frame.render_stateful_widget(list, area, &mut app.subtitle_list_state);
}

fn build_subtitle_info(app: &App) -> Vec<Line<'static>> {
    let Some(sub) = app.subtitles.get(app.selected_sub_idx) else {
        return vec![Line::from("No subtitle selected.")];
    };

    vec![
        Line::from(vec![
            Span::styled(
                "Title: ",
                Style::default()
                    .fg(COLOR_ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(sub.title.clone()),
        ]),
        Line::from(vec![
            Span::styled(
                "Provider: ",
                Style::default()
                    .fg(COLOR_ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(sub.provider.clone()),
        ]),
        Line::from(vec![
            Span::styled(
                "Format: ",
                Style::default()
                    .fg(COLOR_HIGHLIGHT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(sub.file_format.clone()),
        ]),
        Line::from(vec![
            Span::styled("Download URL: ", Style::default().fg(COLOR_MUTED)),
            Span::styled(sub.download_url.clone(), Style::default().fg(COLOR_MUTED)),
        ]),
    ]
}

#[cfg(test)]
mod tests;
