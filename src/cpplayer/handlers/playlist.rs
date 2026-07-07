//! Playlist-related API handlers.

use serde_json::{json, Value};

use crate::cpplayer::dispatcher::create_client_from_params;
use crate::cpplayer::response;

/// Handle `playlist/detail` - Get playlist details.
pub fn handle_playlist_detail(params: &Value) -> Value {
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

    match rt.block_on(client.get_playlist(id, Some(100))) {
        Ok(playlist) => {
            let detail = response::playlist_detail_to_cpplayer(&playlist);

            // Convert tracks to CPPlayer format
            let tracks: Vec<Value> = playlist
                .tracks
                .iter()
                .map(|track| {
                    let artists: Vec<Value> = track
                        .artists
                        .iter()
                        .map(|a| {
                            json!({
                                "id": a.id.as_deref().unwrap_or("0"),
                                "name": a.name
                            })
                        })
                        .collect();

                    let album = track.album.as_ref().map(|a| {
                        let pic = track
                            .thumbnails
                            .first()
                            .map(|t| t.url.as_str())
                            .unwrap_or("");
                        json!({
                            "id": a.id.as_deref().unwrap_or("0"),
                            "name": a.name,
                            "picUrl": pic
                        })
                    }).unwrap_or_else(|| {
                        let pic = track
                            .thumbnails
                            .first()
                            .map(|t| t.url.as_str())
                            .unwrap_or("");
                        json!({
                            "id": "0",
                            "name": "",
                            "picUrl": pic
                        })
                    });

                    let duration_ms = track.duration_seconds.unwrap_or(0) * 1000;

                    json!({
                        "id": track.video_id.as_deref().unwrap_or(""),
                        "name": track.title.as_deref().unwrap_or(""),
                        "ar": artists,
                        "al": album,
                        "dt": duration_ms
                    })
                })
                .collect();

            response::success(json!({
                "playlist": detail,
                "songs": tracks
            }))
        }
        Err(e) => response::error(500, &format!("Failed to get playlist: {}", e)),
    }
}

/// Handle `playlist/track/all` - Get all tracks in a playlist.
pub fn handle_playlist_tracks(params: &Value) -> Value {
    let id = match params.get("id").and_then(|v| v.as_str()) {
        Some(id) => id,
        None => return response::error(400, "Missing 'id' parameter"),
    };

    let limit = params
        .get("limit")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(1000);

    let client = match create_client_from_params(params) {
        Ok(c) => c,
        Err(e) => return response::error(500, &e),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return response::error(500, &format!("Runtime error: {}", e)),
    };

    match rt.block_on(client.get_playlist(id, Some(limit))) {
        Ok(playlist) => {
            let songs: Vec<Value> = playlist
                .tracks
                .iter()
                .map(|track| {
                    let artists: Vec<Value> = track
                        .artists
                        .iter()
                        .map(|a| {
                            json!({
                                "id": a.id.as_deref().unwrap_or("0"),
                                "name": a.name
                            })
                        })
                        .collect();

                    let album = track.album.as_ref().map(|a| {
                        let pic = track
                            .thumbnails
                            .first()
                            .map(|t| t.url.as_str())
                            .unwrap_or("");
                        json!({
                            "id": a.id.as_deref().unwrap_or("0"),
                            "name": a.name,
                            "picUrl": pic
                        })
                    }).unwrap_or_else(|| {
                        let pic = track
                            .thumbnails
                            .first()
                            .map(|t| t.url.as_str())
                            .unwrap_or("");
                        json!({
                            "id": "0",
                            "name": "",
                            "picUrl": pic
                        })
                    });

                    let duration_ms = track.duration_seconds.unwrap_or(0) * 1000;

                    json!({
                        "id": track.video_id.as_deref().unwrap_or(""),
                        "name": track.title.as_deref().unwrap_or(""),
                        "ar": artists,
                        "al": album,
                        "dt": duration_ms
                    })
                })
                .collect();

            response::success(json!({"songs": songs}))
        }
        Err(e) => response::error(500, &format!("Failed to get playlist tracks: {}", e)),
    }
}

/// Handle `user/playlist` - Get user's playlists.
pub fn handle_user_playlists(params: &Value) -> Value {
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

    match rt.block_on(client.get_library_playlists(Some(100))) {
        Ok(playlists) => {
            let playlist_items: Vec<Value> = playlists
                .iter()
                .map(|p| response::playlist_to_cpplayer(p))
                .collect();

            response::success(json!({"playlist": playlist_items}))
        }
        Err(e) => response::error(500, &format!("Failed to get playlists: {}", e)),
    }
}

/// Handle `playlist/create` - Create a new playlist.
pub fn handle_create_playlist(params: &Value) -> Value {
    let name = match params.get("name").and_then(|v| v.as_str()) {
        Some(n) => n,
        None => return response::error(400, "Missing 'name' parameter"),
    };

    let privacy = params
        .get("privacy")
        .and_then(|v| v.as_str())
        .unwrap_or("0");

    let privacy_status = match privacy {
        "10" => crate::types::Privacy::Private,
        _ => crate::types::Privacy::Public,
    };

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

    match rt.block_on(client.create_playlist(name, None, privacy_status)) {
        Ok(result) => response::success(json!({
            "playlist": {
                "id": result.playlist_id,
                "name": name
            }
        })),
        Err(e) => response::error(500, &format!("Failed to create playlist: {}", e)),
    }
}

/// Handle `playlist/delete` - Delete a playlist.
pub fn handle_delete_playlist(params: &Value) -> Value {
    let id = match params.get("id").and_then(|v| v.as_str()) {
        Some(id) => id,
        None => return response::error(400, "Missing 'id' parameter"),
    };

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

    match rt.block_on(client.delete_playlist(id)) {
        Ok(_) => response::success(json!({})),
        Err(e) => response::error(500, &format!("Failed to delete playlist: {}", e)),
    }
}

/// Handle `playlist/tracks` - Add/remove tracks from a playlist.
pub fn handle_playlist_edit_tracks(params: &Value) -> Value {
    let op = match params.get("op").and_then(|v| v.as_str()) {
        Some(op) => op,
        None => return response::error(400, "Missing 'op' parameter"),
    };

    let pid = match params.get("pid").and_then(|v| v.as_str()) {
        Some(pid) => pid,
        None => return response::error(400, "Missing 'pid' parameter"),
    };

    let tracks = match params.get("tracks").and_then(|v| v.as_str()) {
        Some(t) => t,
        None => return response::error(400, "Missing 'tracks' parameter"),
    };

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

    let video_ids: Vec<String> = tracks
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    match op {
        "add" => {
            match rt.block_on(client.add_playlist_items(pid, &video_ids, false)) {
                Ok(_) => response::success(json!({})),
                Err(e) => response::error(500, &format!("Failed to add tracks: {}", e)),
            }
        }
        "del" => {
            // For delete, we need to get the playlist first to find set_video_ids
            // This is a simplified version - in practice, you'd need to match tracks
            response::error(500, "Delete operation requires playlist context")
        }
        _ => response::error(400, "Invalid 'op' parameter, use 'add' or 'del'"),
    }
}
