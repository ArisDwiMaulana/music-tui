use std::time::Duration;

use serde::Deserialize;
use tokio::process::Command;

use super::{Source, Track};

const TIMEOUT: Duration = Duration::from_secs(20);
const LIMIT: u8 = 5;

#[derive(Deserialize)]
struct Raw {
    id: String,
    title: String,
    channel: Option<String>,
    uploader: Option<String>,
    duration: Option<u64>,
}

pub async fn search(query: &str) -> Result<Vec<Track>, String> {
    // Query is one separate argv element, never a shell string.
    let search_arg = format!("ytsearch{LIMIT}:{query}");
    let output = tokio::time::timeout(
        TIMEOUT,
        Command::new("yt-dlp")
            .args([search_arg.as_str(), "--flat-playlist", "--dump-json"])
            .output(),
    )
    .await
    .map_err(|_| "yt-dlp timeout".to_string())?
    .map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "yt-dlp tidak ditemukan di PATH".to_string(),
        _ => format!("gagal menjalankan yt-dlp: {e}"),
    })?;

    let tracks = parse(&String::from_utf8_lossy(&output.stdout));
    if tracks.is_empty() && !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let first = stderr.lines().next().unwrap_or("").trim();
        return Err(if first.is_empty() {
            format!("yt-dlp exit {}", output.status)
        } else {
            format!("yt-dlp: {first}")
        });
    }
    Ok(tracks)
}

fn parse(stdout: &str) -> Vec<Track> {
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Raw>(line.trim()).ok())
        .map(|raw| Track {
            url: format!("https://www.youtube.com/watch?v={}", raw.id),
            id: raw.id,
            title: raw.title,
            artist: raw.channel.or(raw.uploader).unwrap_or_default(),
            source: Source::YouTube,
            duration_secs: raw.duration.map(|d| d.try_into().unwrap_or(u32::MAX)),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_one_json_object_per_line_and_builds_watch_url() {
        let stdout = concat!(
            r#"{"id": "abc123", "title": "Song", "channel": "Chan", "duration": 28800}"#,
            "\n",
            r#"{"id": "def456", "title": "Other", "uploader": "Up", "duration": null}"#,
            "\n",
            "not json at all\n",
        );
        let tracks = parse(stdout);
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].url, "https://www.youtube.com/watch?v=abc123");
        assert_eq!(tracks[0].artist, "Chan");
        assert_eq!(tracks[0].duration_secs, Some(28800));
        assert_eq!(tracks[0].source, Source::YouTube);
        assert_eq!(tracks[1].artist, "Up");
        assert_eq!(tracks[1].duration_secs, None);
    }

    #[test]
    fn empty_output_is_empty() {
        assert!(parse("").is_empty());
    }
}
