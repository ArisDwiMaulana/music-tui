mod app;
mod event;
mod search;
mod ui;

use std::io;
use std::time::Duration;

use app::App;
use event::Event;

const TICK: Duration = Duration::from_millis(250);

#[tokio::main]
async fn main() -> io::Result<()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(io::Error::other)?;

    // Raw mode, alternate screen, and the panic hook that restores them.
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, App::new(client));
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal, mut app: App) -> io::Result<()> {
    while !app.should_quit {
        app.poll();
        terminal.draw(|frame| ui::draw(frame, &app))?;
        match event::next(TICK)? {
            Event::Key(key) => app.on_key(key),
            // Tick keeps the loop responsive to finished searches.
            Event::Tick => {}
        }
    }
    Ok(())
}
