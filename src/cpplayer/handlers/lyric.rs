//! Lyric-related API handlers.

use serde_json::{json, Value};

use crate::cpplayer::dispatcher::create_client_from_params;
use crate::cpplayer::response;

/// Handle `lyric/new` - Get song lyrics.
///
/// YouTube Music has lyrics but they're accessed differently.
/// The lyrics are available through the `next` endpoint.
/// This handler attempts to fetch lyrics if available.
pub fn handle_lyric(params: &Value) -> Value {
    let id = match params.get("id").and_then(|v| v.as_str()) {
        Some(id) => id,
        None => return response::error(400, "Missing 'id' parameter"),
    };

    let client = match create_client_from_params(params) {
        Ok(c) => c,
        Err(e) => return response::error(500, &e),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return response::error(500, &format!("Runtime error: {}", e)),
    };

    // Try to get lyrics via the next endpoint
    let body = serde_json::json!({
        "videoId": id
    });

    match rt.block_on(client.send_request("next", body)) {
        Ok(response_data) => {
            // Try to extract lyrics from the response
            // YTM lyrics are in contents.musicWatchFullscreenRenderer.lyrics
            let lyrics = extract_lyrics(&response_data);

            let lrc = lyrics
                .map(|l| json!({"lyric": l}))
                .unwrap_or_else(|| json!({"lyric": ""}));

            response::success(json!({
                "lrc": lrc,
                "yrc": {"lyric": ""},
                "tlyric": {"lyric": ""}
            }))
        }
        Err(e) => {
            // If lyrics can't be fetched, return empty
            response::success(json!({
                "lrc": {"lyric": ""},
                "yrc": {"lyric": ""},
                "tlyric": {"lyric": ""},
                "msg": format!("Lyrics not available: {}", e)
            }))
        }
    }
}

/// Extract lyrics from YTM next endpoint response.
fn extract_lyrics(response: &Value) -> Option<String> {
    // Navigate to lyrics in the response
    // Path: contents.musicWatchFullscreenRenderer.lyrics
    let lyrics_content = response
        .get("contents")
        .and_then(|c| c.get("musicWatchFullscreenRenderer"))
        .and_then(|r| r.get("lyrics"))
        .and_then(|l| l.get("lyrics"))
        .and_then(|l| l.get("runs"))
        .and_then(|r| r.as_array());

    if let Some(runs) = lyrics_content {
        let mut lyrics_text = String::new();
        for run in runs {
            if let Some(text) = run.get("text").and_then(|t| t.as_str()) {
                lyrics_text.push_str(text);
            }
        }

        if !lyrics_text.is_empty() {
            // Convert to LRC format (simplified - just add timestamps)
            let lines: Vec<&str> = lyrics_text.split('\n').collect();
            let mut lrc = String::new();

            for (i, line) in lines.iter().enumerate() {
                if !line.trim().is_empty() {
                    let minutes = i / 60;
                    let seconds = i % 60;
                    lrc.push_str(&format!("[{:02}:{:02}.00]{}\n", minutes, seconds, line));
                }
            }

            return Some(lrc);
        }
    }

    // Try alternative path for lyrics
    let alt_lyrics = response
        .get("contents")
        .and_then(|c| c.get("twoColumnWatchNextResults"))
        .and_then(|r| r.get("results"))
        .and_then(|r| r.get("results"))
        .and_then(|r| r.get("contents"))
        .and_then(|c| c.as_array())
        .and_then(|contents| {
            contents.iter().find(|c| {
                c.get("musicDescriptionShelfRenderer").is_some()
            })
        })
        .and_then(|c| c.get("musicDescriptionShelfRenderer"))
        .and_then(|r| r.get("description"))
        .and_then(|d| d.get("runs"))
        .and_then(|r| r.as_array());

    if let Some(runs) = alt_lyrics {
        let mut lyrics_text = String::new();
        for run in runs {
            if let Some(text) = run.get("text").and_then(|t| t.as_str()) {
                lyrics_text.push_str(text);
            }
        }

        if !lyrics_text.is_empty() {
            let lines: Vec<&str> = lyrics_text.split('\n').collect();
            let mut lrc = String::new();

            for (i, line) in lines.iter().enumerate() {
                if !line.trim().is_empty() {
                    let minutes = i / 60;
                    let seconds = i % 60;
                    lrc.push_str(&format!("[{:02}:{:02}.00]{}\n", minutes, seconds, line));
                }
            }

            return Some(lrc);
        }
    }

    None
}
