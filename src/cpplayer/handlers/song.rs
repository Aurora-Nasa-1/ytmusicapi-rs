//! Song-related API handlers.

use serde_json::{json, Value};

use crate::cpplayer::dispatcher::create_client_from_params;
use crate::cpplayer::response;

/// Handle `song/url/v1` - Get song playback URL.
///
/// Note: YouTube Music doesn't provide direct streaming URLs via the same API.
/// This uses the `player` endpoint which returns playback data.
/// The actual streaming URL may require additional processing.
pub fn handle_song_url(params: &Value) -> Value {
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

    match rt.block_on(client.get_song(id)) {
        Ok(song) => {
            // YTM player endpoint returns metadata but not direct streaming URLs
            // We return the video ID and metadata; the actual URL would need
            // additional processing (signature decryption, etc.)
            let video_id = &song.video_details.video_id;

            response::success(json!({
                "data": [{
                    "id": video_id,
                    "url": format!("https://music.youtube.com/watch?v={}", video_id),
                    "br": 128000,
                    "size": 0,
                    "type": "mp4",
                    "fee": 0
                }]
            }))
        }
        Err(e) => response::error(500, &format!("Failed to get song: {}", e)),
    }
}

/// Handle `song/detail` - Get song details.
pub fn handle_song_detail(params: &Value) -> Value {
    let ids = match params.get("ids").and_then(|v| v.as_str()) {
        Some(ids) => ids,
        None => return response::error(400, "Missing 'ids' parameter"),
    };

    let client = match create_client_from_params(params) {
        Ok(c) => c,
        Err(e) => return response::error(500, &e),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return response::error(500, &format!("Runtime error: {}", e)),
    };

    let id_list: Vec<&str> = ids.split(',').map(|s| s.trim()).collect();
    let mut songs = Vec::new();

    for id in &id_list {
        if id.is_empty() {
            continue;
        }

        match rt.block_on(client.get_song(id)) {
            Ok(song) => {
                let details = &song.video_details;
                let duration_ms = details
                    .length_seconds
                    .parse::<u64>()
                    .unwrap_or(0)
                    * 1000;

                let artists = vec![crate::types::Artist {
                    name: details.author.clone(),
                    id: None,
                }];

                let thumbnails = vec![crate::types::Thumbnail {
                    url: format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", details.video_id),
                    width: Some(480),
                    height: Some(360),
                }];

                songs.push(response::song_to_cpplayer(
                    &details.video_id,
                    &details.title,
                    &artists,
                    None,
                    Some(duration_ms),
                    &thumbnails,
                ));
            }
            Err(_) => {
                // Skip songs that can't be fetched
                continue;
            }
        }
    }

    response::success(json!({"songs": songs}))
}

/// Handle `likelist` - Get liked songs list.
pub fn handle_likelist(params: &Value) -> Value {
    let client = match create_client_from_params(params) {
        Ok(c) => c,
        Err(e) => return response::error(500, &e),
    };

    if !client.is_authenticated() {
        return response::error(401, "Authentication required");
    }

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return response::error(500, &format!("Runtime error: {}", e)),
    };

    match rt.block_on(client.get_liked_songs(Some(1000))) {
        Ok(playlist) => {
            let ids: Vec<Value> = playlist
                .tracks
                .iter()
                .filter_map(|t| t.video_id.as_ref())
                .map(|id| Value::String(id.clone()))
                .collect();

            response::success(json!({"ids": ids}))
        }
        Err(e) => response::error(500, &format!("Failed to get liked songs: {}", e)),
    }
}

/// Handle `like` - Like/unlike a song.
pub fn handle_like(params: &Value) -> Value {
    let id = match params.get("id").and_then(|v| v.as_str()) {
        Some(id) => id,
        None => return response::error(400, "Missing 'id' parameter"),
    };

    let like = params
        .get("like")
        .and_then(|v| v.as_str())
        .unwrap_or("true")
        == "true";

    let client = match create_client_from_params(params) {
        Ok(c) => c,
        Err(e) => return response::error(500, &e),
    };

    if !client.is_authenticated() {
        return response::error(401, "Authentication required");
    }

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return response::error(500, &format!("Runtime error: {}", e)),
    };

    let result = if like {
        rt.block_on(client.like_song(id))
    } else {
        rt.block_on(client.unlike_song(id))
    };

    match result {
        Ok(_) => response::success(json!({})),
        Err(e) => response::error(500, &format!("Failed to like/unlike: {}", e)),
    }
}

/// Handle `scrobble` - Report playback progress.
///
/// YouTube Music doesn't have a direct scrobble API equivalent.
/// This is a stub that returns success.
pub fn handle_scrobble(_params: &Value) -> Value {
    // YTM doesn't have a direct scrobble API
    // The player handles this internally
    response::success(json!({}))
}
