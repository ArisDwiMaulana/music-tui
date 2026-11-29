pub mod jamendo;
pub mod youtube;

use std::future::Future;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Jamendo,
    YouTube,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Jamendo => "Jamendo",
            Source::YouTube => "YouTube",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Track {
    /// Dipakai untuk cache/dedup di M7.
    #[allow(dead_code)]
    pub id: String,
    pub title: String,
    pub artist: String,
    /// Dipakai untuk memutar di M3.
    #[allow(dead_code)]
    pub url: String,
    pub source: Source,
    pub duration_secs: Option<u32>,
}

/// Jamendo first; YouTube only when Jamendo is empty or fails.
pub async fn search(client: &reqwest::Client, query: &str) -> Result<Vec<Track>, String> {
    chain(|| jamendo::search(client, query), || youtube::search(query)).await
}

/// Takes lazy providers so the fallback is only started when needed.
async fn chain<JF, J, YF, Y>(jamendo: JF, youtube: YF) -> Result<Vec<Track>, String>
where
    JF: FnOnce() -> J,
    J: Future<Output = Result<Vec<Track>, String>>,
    YF: FnOnce() -> Y,
    Y: Future<Output = Result<Vec<Track>, String>>,
{
    let jamendo_err = match jamendo().await {
        Ok(tracks) if !tracks.is_empty() => return Ok(tracks),
        Ok(_) => None,
        Err(err) => Some(err),
    };
    match youtube().await {
        Ok(tracks) if !tracks.is_empty() => Ok(tracks),
        Ok(_) => Err(match jamendo_err {
            Some(err) => format!("tidak ada hasil; Jamendo: {err}"),
            None => "tidak ada hasil".to_string(),
        }),
        Err(err) => Err(match jamendo_err {
            Some(jamendo_err) => format!("Jamendo: {jamendo_err} · YouTube: {err}"),
            None => err,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(source: Source) -> Track {
        Track {
            id: "1".to_string(),
            title: "t".to_string(),
            artist: "a".to_string(),
            url: "u".to_string(),
            source,
            duration_secs: None,
        }
    }

    #[tokio::test]
    async fn jamendo_results_skip_youtube() {
        let called = std::cell::Cell::new(false);
        let tracks = chain(
            || async { Ok(vec![track(Source::Jamendo)]) },
            || async {
                called.set(true);
                Ok(vec![track(Source::YouTube)])
            },
        )
        .await
        .unwrap();
        assert_eq!(tracks[0].source, Source::Jamendo);
        assert!(!called.get());
    }

    #[tokio::test]
    async fn empty_jamendo_falls_back() {
        let tracks = chain(
            || async { Ok(Vec::new()) },
            || async { Ok(vec![track(Source::YouTube)]) },
        )
        .await
        .unwrap();
        assert_eq!(tracks[0].source, Source::YouTube);
    }

    #[tokio::test]
    async fn jamendo_error_falls_back() {
        let tracks = chain(
            || async { Err("jamendo down".to_string()) },
            || async { Ok(vec![track(Source::YouTube)]) },
        )
        .await
        .unwrap();
        assert_eq!(tracks[0].source, Source::YouTube);
    }

    #[tokio::test]
    async fn both_empty_is_error() {
        let err = chain(|| async { Ok(Vec::new()) }, || async { Ok(Vec::new()) })
            .await
            .unwrap_err();
        assert_eq!(err, "tidak ada hasil");
    }

    #[tokio::test]
    async fn both_failing_reports_both() {
        let err = chain(
            || async { Err("jamendo down".to_string()) },
            || async { Err("yt-dlp hilang".to_string()) },
        )
        .await
        .unwrap_err();
        assert!(err.contains("jamendo down"));
        assert!(err.contains("yt-dlp hilang"));
    }
}
