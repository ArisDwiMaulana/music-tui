use std::io;
use std::time::Duration;

use crossterm::event::{self, Event as CrosstermEvent, KeyEvent, KeyEventKind};

pub enum Event {
    Key(KeyEvent),
    Tick,
}

/// Wait up to `timeout` for input; returns `Tick` when nothing happened.
pub fn next(timeout: Duration) -> io::Result<Event> {
    if event::poll(timeout)?
        && let CrosstermEvent::Key(key) = event::read()?
        && key.kind == KeyEventKind::Press
    {
        return Ok(Event::Key(key));
    }
    Ok(Event::Tick)
}
