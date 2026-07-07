//! Search-related API handlers.

use serde_json::{json, Value};

use crate::cpplayer::dispatcher::create_client_from_params;
use crate::cpplayer::response;

/// Handle `cloudsearch` - Search for songs, playlists, artists, albums.
///
/// Note: YouTube Music search is different from NetEase.
/// The `type` parameter maps as follows:
/// - 1 = songs (MUSIC_VIDEO_TYPE_OMV)
/// - 100 = artists
/// - 10 = albums
/// - 1000 = playlists
pub fn handle_search(params: &Value) -> Value {
    let keywords = match params.get("keywords").and_then(|v| v.as_str()) {
        Some(k) => k,
        None => return response::error(400, "Missing 'keywords' parameter"),
    };

    let search_type = params
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("1");

    let client = match create_client_from_params(params) {
        Ok(c) => c,
        Err(e) => return response::error(500, &e),
    };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return response::error(500, &format!("Runtime error: {}", e)),
    };

    // Use the browse/search endpoint
    let search_filter = match search_type {
        "1" => "Songs",
        "100" => "Artists",
        "10" => "Albums",
        "1000" => "Playlists",
        _ => "Songs",
    };

    let body = serde_json::json!({
        "query": keywords,
        "params": search_filter
    });

    match rt.block_on(client.send_request("search", body)) {
        Ok(response_data) => {
            // Parse the search response
            let mut result = json!({});

            // Navigate to the search results
            if let Some(contents) = response_data
                .get("contents")
                .and_then(|c| c.get("tabbedSearchResultsRenderer"))
                .and_then(|t| t.get("tabs"))
                .and_then(|t| t.as_array())
                .and_then(|tabs| tabs.first())
                .and_then(|tab| tab.get("tabRenderer"))
                .and_then(|t| t.get("content"))
                .and_then(|c| c.get("sectionListRenderer"))
                .and_then(|s| s.get("contents"))
                .and_then(|c| c.as_array())
            {
                match search_type {
                    "1" => {
                        // Parse songs
                        let songs = parse_search_songs(contents);
                        result = json!({
                            "songs": songs,
                            "songCount": songs.len()
                        });
                    }
                    "100" => {
                        // Parse artists
                        let artists = parse_search_artists(contents);
                        result = json!({
                            "artists": artists,
                            "artistCount": artists.len()
                        });
                    }
                    "10" => {
                        // Parse albums
                        let albums = parse_search_albums(contents);
                        result = json!({
                            "albums": albums,
                            "albumCount": albums.len()
                        });
                    }
                    "1000" => {
                        // Parse playlists
                        let playlists = parse_search_playlists(contents);
                        result = json!({
                            "playlists": playlists,
                            "playlistCount": playlists.len()
                        });
                    }
                    _ => {}
                }
            }

            response::success(json!({"result": result}))
        }
        Err(e) => response::error(500, &format!("Search failed: {}", e)),
    }
}

/// Handle `search/hot/detail` - Get hot search terms.
///
/// YouTube Music doesn't have a direct equivalent.
/// Returns an empty list.
pub fn handle_hot_search(_params: &Value) -> Value {
    response::success(json!({"data": []}))
}

/// Handle `search/suggest` - Get search suggestions.
///
/// YouTube Music has search suggestions but the API is different.
/// Returns an empty list for now.
pub fn handle_search_suggest(_params: &Value) -> Value {
    response::success(json!({"result": {"allMatch": []}}))
}

/// Parse songs from search results.
fn parse_search_songs(contents: &[Value]) -> Vec<Value> {
    let mut songs = Vec::new();

    for section in contents {
        // Look for musicShelfRenderer or musicCardShelfRenderer
        if let Some(shelf) = section.get("musicShelfRenderer") {
            if let Some(items) = shelf.get("contents").and_then(|c| c.as_array()) {
                for item in items {
                    if let Some(renderer) = item.get("musicResponsiveListItemRenderer") {
                        if let Some(song) = parse_search_song_item(renderer) {
                            songs.push(song);
                        }
                    }
                }
            }
        }
    }

    songs
}

/// Parse a single song from search results.
fn parse_search_song_item(renderer: &Value) -> Option<Value> {
    let flex_columns = renderer.get("flexColumns")?.as_array()?;

    // Get video ID from play button
    let video_id = renderer
        .get("overlay")
        .and_then(|o| o.get("musicItemThumbnailOverlayRenderer"))
        .and_then(|o| o.get("content"))
        .and_then(|c| c.get("musicPlayButtonRenderer"))
        .and_then(|p| p.get("playNavigationEndpoint"))
        .and_then(|p| p.get("watchEndpoint"))
        .and_then(|w| w.get("videoId"))
        .and_then(|v| v.as_str())
        .unwrap_or("");

    // Get title from first flex column
    let title = flex_columns
        .first()
        .and_then(|col| col.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|r| r.get("text"))
        .and_then(|t| t.get("runs"))
        .and_then(|r| r.as_array())
        .and_then(|runs| runs.first())
        .and_then(|run| run.get("text"))
        .and_then(|t| t.as_str())
        .unwrap_or("");

    // Get artists from second flex column
    let artists = flex_columns
        .get(1)
        .and_then(|col| col.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|r| r.get("text"))
        .and_then(|t| t.get("runs"))
        .and_then(|r| r.as_array())
        .map(|runs| {
            runs.iter()
                .filter_map(|run| {
                    run.get("text")
                        .and_then(|t| t.as_str())
                        .map(|name| {
                            json!({
                                "id": run
                                    .get("navigationEndpoint")
                                    .and_then(|n| n.get("browseEndpoint"))
                                    .and_then(|b| b.get("browseId"))
                                    .and_then(|b| b.as_str())
                                    .unwrap_or("0"),
                                "name": name
                            })
                        })
                })
                .collect::<Vec<Value>>()
        })
        .unwrap_or_default();

    // Get album from third flex column (if exists)
    let album = flex_columns
        .get(2)
        .and_then(|col| col.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|r| r.get("text"))
        .and_then(|t| t.get("runs"))
        .and_then(|r| r.as_array())
        .and_then(|runs| runs.first())
        .and_then(|run| run.get("text"))
        .and_then(|t| t.as_str())
        .map(|name| {
            json!({
                "id": "0",
                "name": name,
                "picUrl": ""
            })
        });

    // Get thumbnail
    let thumbnail = renderer
        .get("thumbnail")
        .and_then(|t| t.get("musicThumbnailRenderer"))
        .and_then(|t| t.get("thumbnail"))
        .and_then(|t| t.get("thumbnails"))
        .and_then(|t| t.as_array())
        .and_then(|t| t.first())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .unwrap_or("");

    Some(json!({
        "id": video_id,
        "name": title,
        "ar": artists,
        "al": album.unwrap_or_else(|| json!({"id": "0", "name": "", "picUrl": thumbnail})),
        "dt": 0,
        "publishTime": 0
    }))
}

/// Parse artists from search results.
fn parse_search_artists(contents: &[Value]) -> Vec<Value> {
    let mut artists = Vec::new();

    for section in contents {
        if let Some(shelf) = section.get("musicShelfRenderer") {
            if let Some(items) = shelf.get("contents").and_then(|c| c.as_array()) {
                for item in items {
                    if let Some(renderer) = item.get("musicResponsiveListItemRenderer") {
                        if let Some(artist) = parse_search_artist_item(renderer) {
                            artists.push(artist);
                        }
                    }
                }
            }
        }
    }

    artists
}

/// Parse a single artist from search results.
fn parse_search_artist_item(renderer: &Value) -> Option<Value> {
    let flex_columns = renderer.get("flexColumns")?.as_array()?;

    let name = flex_columns
        .first()
        .and_then(|col| col.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|r| r.get("text"))
        .and_then(|t| t.get("runs"))
        .and_then(|r| r.as_array())
        .and_then(|runs| runs.first())
        .and_then(|run| run.get("text"))
        .and_then(|t| t.as_str())
        .unwrap_or("");

    let id = renderer
        .get("navigationEndpoint")
        .and_then(|n| n.get("browseEndpoint"))
        .and_then(|b| b.get("browseId"))
        .and_then(|b| b.as_str())
        .unwrap_or("0");

    let thumbnail = renderer
        .get("thumbnail")
        .and_then(|t| t.get("musicThumbnailRenderer"))
        .and_then(|t| t.get("thumbnail"))
        .and_then(|t| t.get("thumbnails"))
        .and_then(|t| t.as_array())
        .and_then(|t| t.first())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .unwrap_or("");

    Some(json!({
        "id": id,
        "name": name,
        "picUrl": thumbnail,
        "alias": [],
        "albumSize": 0
    }))
}

/// Parse albums from search results.
fn parse_search_albums(contents: &[Value]) -> Vec<Value> {
    let mut albums = Vec::new();

    for section in contents {
        if let Some(shelf) = section.get("musicShelfRenderer") {
            if let Some(items) = shelf.get("contents").and_then(|c| c.as_array()) {
                for item in items {
                    if let Some(renderer) = item.get("musicResponsiveListItemRenderer") {
                        if let Some(album) = parse_search_album_item(renderer) {
                            albums.push(album);
                        }
                    }
                }
            }
        }
    }

    albums
}

/// Parse a single album from search results.
fn parse_search_album_item(renderer: &Value) -> Option<Value> {
    let flex_columns = renderer.get("flexColumns")?.as_array()?;

    let name = flex_columns
        .first()
        .and_then(|col| col.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|r| r.get("text"))
        .and_then(|t| t.get("runs"))
        .and_then(|r| r.as_array())
        .and_then(|runs| runs.first())
        .and_then(|run| run.get("text"))
        .and_then(|t| t.as_str())
        .unwrap_or("");

    let artist = flex_columns
        .get(1)
        .and_then(|col| col.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|r| r.get("text"))
        .and_then(|t| t.get("runs"))
        .and_then(|r| r.as_array())
        .and_then(|runs| runs.first())
        .and_then(|run| run.get("text"))
        .and_then(|t| t.as_str())
        .unwrap_or("");

    let id = renderer
        .get("navigationEndpoint")
        .and_then(|n| n.get("browseEndpoint"))
        .and_then(|b| b.get("browseId"))
        .and_then(|b| b.as_str())
        .unwrap_or("0");

    let thumbnail = renderer
        .get("thumbnail")
        .and_then(|t| t.get("musicThumbnailRenderer"))
        .and_then(|t| t.get("thumbnail"))
        .and_then(|t| t.get("thumbnails"))
        .and_then(|t| t.as_array())
        .and_then(|t| t.first())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .unwrap_or("");

    Some(json!({
        "id": id,
        "name": name,
        "artist": {"id": "0", "name": artist},
        "picUrl": thumbnail,
        "publishTime": 0
    }))
}

/// Parse playlists from search results.
fn parse_search_playlists(contents: &[Value]) -> Vec<Value> {
    let mut playlists = Vec::new();

    for section in contents {
        if let Some(shelf) = section.get("musicShelfRenderer") {
            if let Some(items) = shelf.get("contents").and_then(|c| c.as_array()) {
                for item in items {
                    if let Some(renderer) = item.get("musicResponsiveListItemRenderer") {
                        if let Some(playlist) = parse_search_playlist_item(renderer) {
                            playlists.push(playlist);
                        }
                    }
                }
            }
        }
    }

    playlists
}

/// Parse a single playlist from search results.
fn parse_search_playlist_item(renderer: &Value) -> Option<Value> {
    let flex_columns = renderer.get("flexColumns")?.as_array()?;

    let name = flex_columns
        .first()
        .and_then(|col| col.get("musicResponsiveListItemFlexColumnRenderer"))
        .and_then(|r| r.get("text"))
        .and_then(|t| t.get("runs"))
        .and_then(|r| r.as_array())
        .and_then(|runs| runs.first())
        .and_then(|run| run.get("text"))
        .and_then(|t| t.as_str())
        .unwrap_or("");

    let id = renderer
        .get("navigationEndpoint")
        .and_then(|n| n.get("browseEndpoint"))
        .and_then(|b| b.get("browseId"))
        .and_then(|b| b.as_str())
        .unwrap_or("0");

    let thumbnail = renderer
        .get("thumbnail")
        .and_then(|t| t.get("musicThumbnailRenderer"))
        .and_then(|t| t.get("thumbnail"))
        .and_then(|t| t.get("thumbnails"))
        .and_then(|t| t.as_array())
        .and_then(|t| t.first())
        .and_then(|t| t.get("url"))
        .and_then(|u| u.as_str())
        .unwrap_or("");

    Some(json!({
        "id": id,
        "name": name,
        "coverImgUrl": thumbnail,
        "trackCount": 0,
        "creator": {"nickname": "YouTube Music", "userId": "0"}
    }))
}
