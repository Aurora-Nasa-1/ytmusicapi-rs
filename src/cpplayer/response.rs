//! Response transformation helpers for CPPlayer format.

use serde_json::{json, Value};

/// Create a success response with code 200.
pub fn success(data: Value) -> Value {
    let mut resp = json!({"code": 200});
    if let Value::Object(map) = data {
        for (k, v) in map {
            resp[k] = v;
        }
    }
    resp
}

/// Create an error response with a message.
pub fn error(code: i64, msg: &str) -> Value {
    json!({"code": code, "msg": msg})
}

/// Create a "not supported" response.
pub fn not_supported() -> Value {
    json!({"code": -1, "msg": "This method is not supported by YouTube Music provider"})
}

/// Create a song detail object in CPPlayer format.
///
/// CPPlayer expects:
/// ```json
/// {
///     "id": 123456,
///     "name": "Song Name",
///     "dt": 240000,
///     "ar": [{"id": 1, "name": "Artist"}],
///     "al": {"id": 1, "name": "Album", "picUrl": "https://..."}
/// }
/// ```
pub fn song_to_cpplayer(
    video_id: &str,
    title: &str,
    artists: &[crate::types::Artist],
    album: Option<&crate::types::Album>,
    duration_ms: Option<u64>,
    thumbnails: &[crate::types::Thumbnail],
) -> Value {
    let ar: Vec<Value> = artists
        .iter()
        .map(|a| {
            json!({
                "id": a.id.as_deref().unwrap_or("0"),
                "name": a.name
            })
        })
        .collect();

    let al = album
        .map(|a| {
            let pic_url = thumbnails
                .first()
                .map(|t| t.url.as_str())
                .unwrap_or("");
            json!({
                "id": a.id.as_deref().unwrap_or("0"),
                "name": a.name,
                "picUrl": pic_url
            })
        })
        .unwrap_or_else(|| {
            let pic_url = thumbnails
                .first()
                .map(|t| t.url.as_str())
                .unwrap_or("");
            json!({
                "id": "0",
                "name": "",
                "picUrl": pic_url
            })
        });

    json!({
        "id": video_id,
        "name": title,
        "dt": duration_ms.unwrap_or(0),
        "ar": ar,
        "al": al
    })
}

/// Create a playlist summary in CPPlayer format.
pub fn playlist_to_cpplayer(playlist: &crate::types::PlaylistSummary) -> Value {
    let cover = playlist
        .thumbnails
        .first()
        .map(|t| t.url.as_str())
        .unwrap_or("");

    json!({
        "id": playlist.playlist_id,
        "name": playlist.title,
        "coverImgUrl": cover,
        "trackCount": playlist.count.unwrap_or(0),
        "subscribed": false,
        "creator": {
            "nickname": "YouTube Music",
            "userId": "0"
        }
    })
}

/// Create a full playlist in CPPlayer format.
pub fn playlist_detail_to_cpplayer(playlist: &crate::types::Playlist) -> Value {
    let cover = playlist
        .thumbnails
        .first()
        .map(|t| t.url.as_str())
        .unwrap_or("");

    let creator = playlist.author.as_ref().map(|a| {
        json!({
            "nickname": a.name,
            "userId": a.id.as_deref().unwrap_or("0")
        })
    }).unwrap_or_else(|| {
        json!({
            "nickname": "YouTube Music",
            "userId": "0"
        })
    });

    json!({
        "id": playlist.id,
        "name": playlist.title,
        "coverImgUrl": cover,
        "trackCount": playlist.track_count.unwrap_or(playlist.tracks.len() as u32),
        "subscribed": !playlist.owned,
        "creator": creator,
        "description": playlist.description.as_deref().unwrap_or("")
    })
}
