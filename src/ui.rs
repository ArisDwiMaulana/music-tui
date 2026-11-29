use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, List, ListItem, Paragraph};

use crate::app::App;

pub fn draw(frame: &mut Frame, app: &App) {
    let [main, search, player, status] = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let [sidebar, list] =
        Layout::horizontal([Constraint::Length(24), Constraint::Min(10)]).areas(main);

    frame.render_widget(Block::bordered().title(" Playlists "), sidebar);

    let items: Vec<ListItem> = app
        .results
        .iter()
        .map(|t| {
            ListItem::new(format!(
                "{:>3}:{:02}  {} — {} [{}]",
                t.duration_secs.unwrap_or(0) / 60,
                t.duration_secs.unwrap_or(0) % 60,
                t.title,
                t.artist,
                t.source.label()
            ))
        })
        .collect();
    frame.render_widget(
        List::new(items)
            .block(Block::bordered().title(format!(" Results ({}) ", app.results.len()))),
        list,
    );

    let search_title = if app.searching {
        " Search — mencari… "
    } else {
        " Search ( / ) "
    };
    frame.render_widget(
        Paragraph::new(app.search_input.as_str()).block(Block::bordered().title(search_title)),
        search,
    );
    if app.input_active {
        let x = search.x + 1 + app.search_input.chars().count() as u16;
        frame.set_cursor_position(Position::new(
            x.min(search.right().saturating_sub(2)),
            search.y + 1,
        ));
    }

    frame.render_widget(
        Paragraph::new("— tidak ada lagu —").block(Block::bordered().title(" Now Playing ")),
        player,
    );

    frame.render_widget(
        Paragraph::new(app.status.as_str()).style(Style::new().fg(Color::Yellow)),
        status,
    );
}
