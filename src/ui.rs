use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Block, Paragraph};

use crate::app::App;

pub fn draw(frame: &mut Frame, _app: &App) {
    let [main, player] =
        Layout::vertical([Constraint::Min(3), Constraint::Length(3)]).areas(frame.area());
    let [sidebar, list] =
        Layout::horizontal([Constraint::Length(24), Constraint::Min(10)]).areas(main);

    frame.render_widget(Block::bordered().title(" Playlists "), sidebar);
    frame.render_widget(Block::bordered().title(" Results "), list);
    frame.render_widget(
        Paragraph::new("— tidak ada lagu —").block(Block::bordered().title(" Now Playing ")),
        player,
    );
}
