use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::search::{self, Track};

type SearchResult = (u64, Result<Vec<Track>, String>);

pub struct App {
    pub should_quit: bool,
    pub input_active: bool,
    pub search_input: String,
    pub searching: bool,
    pub results: Vec<Track>,
    pub status: String,
    client: reqwest::Client,
    tx: UnboundedSender<SearchResult>,
    rx: UnboundedReceiver<SearchResult>,
    /// Only the newest search may write results.
    seq: u64,
}

impl App {
    pub fn new(client: reqwest::Client) -> Self {
        let (tx, rx) = unbounded_channel();
        Self {
            should_quit: false,
            input_active: false,
            search_input: String::new(),
            searching: false,
            results: Vec::new(),
            status: String::new(),
            client,
            tx,
            rx,
            seq: 0,
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }
        if self.input_active {
            match key.code {
                KeyCode::Esc => self.input_active = false,
                KeyCode::Enter => self.start_search(),
                KeyCode::Backspace => {
                    self.search_input.pop();
                }
                KeyCode::Char(c) => self.search_input.push(c),
                _ => {}
            }
            return;
        }
        if key.code == KeyCode::Char('/') {
            self.input_active = true;
        }
    }

    fn start_search(&mut self) {
        let query = self.search_input.trim().to_string();
        if query.is_empty() {
            self.status = "query kosong".to_string();
            return;
        }
        self.seq += 1;
        let seq = self.seq;
        self.searching = true;
        self.status.clear();
        let client = self.client.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let result = search::search(&client, &query).await;
            let _ = tx.send((seq, result));
        });
    }

    /// Drain finished searches; never blocks the UI.
    pub fn poll(&mut self) {
        while let Ok((seq, result)) = self.rx.try_recv() {
            if seq != self.seq {
                continue;
            }
            self.searching = false;
            match result {
                Ok(tracks) => {
                    self.status = format!("{} hasil", tracks.len());
                    self.results = tracks;
                }
                Err(err) => {
                    self.status = err;
                    self.results.clear();
                }
            }
        }
    }
}
