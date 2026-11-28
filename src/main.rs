mod app;
mod event;
mod ui;

use std::io;
use std::time::Duration;

use app::App;
use event::Event;

const TICK: Duration = Duration::from_millis(250);

fn main() -> io::Result<()> {
    // Raw mode, alternate screen, and the panic hook that restores them.
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let mut app = App::default();
    while !app.should_quit {
        terminal.draw(|frame| ui::draw(frame, &app))?;
        match event::next(TICK)? {
            Event::Key(key) => app.on_key(key),
            // Tick exists so async updates (M2+) can land without blocking input.
            Event::Tick => {}
        }
    }
    Ok(())
}
