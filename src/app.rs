use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::player::Player;
use crate::search::{self, Track};

pub enum AppEvent {
    Search(u64, Result<Vec<Track>, String>),
}

pub struct App {
    pub should_quit: bool,
    pub input_active: bool,
    pub search_input: String,
    pub searching: bool,
    pub results: Vec<Track>,
    pub selected: usize,
    pub current: Option<Track>,
    pub paused: bool,
    pub status: String,
    client: reqwest::Client,
    player: Player,
    tx: UnboundedSender<AppEvent>,
    rx: UnboundedReceiver<AppEvent>,
    player_errors: UnboundedReceiver<String>,
    /// Only the newest search may write results.
    seq: u64,
}

impl App {
    pub fn new(client: reqwest::Client) -> Self {
        let (tx, rx) = unbounded_channel();
        let (player_tx, player_errors) = unbounded_channel();
        let player = Player::spawn(player_tx);
        Self {
            should_quit: false,
            input_active: false,
            search_input: String::new(),
            searching: false,
            results: Vec::new(),
            selected: 0,
            current: None,
            paused: false,
            status: String::new(),
            client,
            player,
            tx,
            rx,
            player_errors,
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
        match key.code {
            KeyCode::Char('/') => self.input_active = true,
            KeyCode::Enter => self.play_selected(),
            KeyCode::Char(' ') => self.toggle_pause(),
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => {
                if self.selected + 1 < self.results.len() {
                    self.selected += 1;
                }
            }
            // Esc = stop, karena tidak ada tombol stop di tabel §9.
            KeyCode::Esc => self.stop(),
            _ => {}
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
        self.input_active = false;
        self.status.clear();
        let client = self.client.clone();
        let tx = self.tx.clone();
        tokio::spawn(async move {
            let result = search::search(&client, &query).await;
            let _ = tx.send(AppEvent::Search(seq, result));
        });
    }

    fn play_selected(&mut self) {
        let Some(track) = self.results.get(self.selected).cloned() else {
            return;
        };
        self.player.play(&track.url);
        self.current = Some(track);
        self.paused = false;
        self.status.clear();
    }

    fn toggle_pause(&mut self) {
        if self.current.is_some() {
            self.paused = !self.paused;
            self.player.pause(self.paused);
        }
    }

    fn stop(&mut self) {
        self.player.stop();
        self.current = None;
        self.paused = false;
    }

    /// Drain finished searches and player errors; never blocks the UI.
    pub fn poll(&mut self) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                AppEvent::Search(seq, result) => {
                    if seq != self.seq {
                        continue;
                    }
                    self.searching = false;
                    match result {
                        Ok(tracks) => {
                            self.status = format!("{} hasil", tracks.len());
                            self.results = tracks;
                            self.selected = 0;
                        }
                        Err(err) => {
                            self.status = err;
                            self.results.clear();
                            self.selected = 0;
                        }
                    }
                }
            }
        }
        while let Ok(err) = self.player_errors.try_recv() {
            self.status = err;
        }
    }

    pub async fn shutdown(self) {
        self.player.shutdown().await;
    }
}
