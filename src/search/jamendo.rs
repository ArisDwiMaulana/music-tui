use serde::Deserialize;

use super::{Source, Track};

const ENDPOINT: &str = "https://api.jamendo.com/v3.0/tracks/";
const LIMIT: &str = "5";

#[derive(Deserialize)]
struct Response {
    headers: Headers,
    results: Vec<RawTrack>,
}

#[derive(Deserialize)]
struct Headers {
    status: String,
}

#[derive(Deserialize)]
struct RawTrack {
    id: String,
    name: String,
    artist_name: String,
    audio: String,
    duration: u32,
}

pub async fn search(client: &reqwest::Client, query: &str) -> Result<Vec<Track>, String> {
    let client_id = std::env::var("JAMENDO_CLIENT_ID")
        .map_err(|_| "JAMENDO_CLIENT_ID tidak di-set".to_string())?;
    let response = client
        .get(ENDPOINT)
        .query(&[
            ("client_id", client_id.as_str()),
            ("format", "json"),
            ("search", query),
            ("limit", LIMIT),
            ("audioformat", "mp32"),
        ])
        .send()
        .await
        // URL request memuat client_id: jangan sampai tercetak lewat error.
        .map_err(|e| format!("gagal request: {}", e.without_url()))?;

    let status = response.status();
    if !status.is_success() {
        return Err(format!("HTTP {status}"));
    }
    let body = response
        .text()
        .await
        .map_err(|e| format!("gagal baca body: {}", e.without_url()))?;
    parse(&body)
}

fn parse(body: &str) -> Result<Vec<Track>, String> {
    let response: Response =
        serde_json::from_str(body).map_err(|e| format!("JSON tidak valid: {e}"))?;
    if response.headers.status != "success" {
        return Err(format!("status Jamendo: {}", response.headers.status));
    }
    Ok(response
        .results
        .into_iter()
        .filter(|t| !t.audio.is_empty())
        .map(|t| Track {
            id: t.id,
            title: t.name,
            artist: t.artist_name,
            url: t.audio,
            source: Source::Jamendo,
            duration_secs: Some(t.duration),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: &str = r#"{
        "headers": {"status": "success", "code": 0},
        "results": [
            {"id": "1446611", "name": "Great and beautiful view", "artist_name": "Giocol",
             "audio": "https://prod-1.storage.jamendo.com/?trackid=1", "duration": 245},
            {"id": "2", "name": "No audio", "artist_name": "x", "audio": "", "duration": 10}
        ]
    }"#;

    #[test]
    fn maps_fields_and_skips_tracks_without_audio() {
        let tracks = parse(OK).unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].id, "1446611");
        assert_eq!(tracks[0].title, "Great and beautiful view");
        assert_eq!(tracks[0].artist, "Giocol");
        assert_eq!(tracks[0].source, Source::Jamendo);
        assert_eq!(tracks[0].duration_secs, Some(245));
    }

    #[test]
    fn empty_results_is_ok() {
        let body = r#"{"headers": {"status": "success"}, "results": []}"#;
        assert!(parse(body).unwrap().is_empty());
    }

    #[test]
    fn failed_headers_status_is_error() {
        let body = r#"{"headers": {"status": "failed"}, "results": []}"#;
        assert!(parse(body).unwrap_err().contains("failed"));
    }

    #[test]
    fn invalid_json_is_error() {
        assert!(parse("<html>").unwrap_err().contains("JSON tidak valid"));
    }
}
