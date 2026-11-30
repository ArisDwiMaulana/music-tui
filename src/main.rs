mod app;
mod event;
mod player;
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
    // ratatui's hook leaves the alternate screen but not the hidden cursor.
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous_hook(info);
        let _ = crossterm::execute!(io::stdout(), crossterm::cursor::Show);
    }));
    let result = run(&mut terminal, App::new(client)).await;
    ratatui::restore();
    result
}

async fn run(terminal: &mut ratatui::DefaultTerminal, mut app: App) -> io::Result<()> {
    while !app.should_quit {
        app.poll();
        terminal.draw(|frame| ui::draw(frame, &app))?;
        match event::next(TICK)? {
            Event::Key(key) => app.on_key(key),
            // Tick keeps the loop responsive to finished searches and mpv errors.
            Event::Tick => {}
        }
    }
    app.shutdown().await;
    Ok(())
}
