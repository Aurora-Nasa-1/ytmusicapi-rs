//! API method dispatcher for CPPlayer.

use serde_json::{json, Value};

use crate::BrowserAuth;
use crate::YTMusicClient;
use crate::cpplayer::handlers;
use crate::cpplayer::response;

/// Dispatch an API call to the appropriate handler.
///
/// # Arguments
/// * `method` - The CPPlayer API method name (already mapped via apiMap)
/// * `params` - JSON parameters from CPPlayer
///
/// # Returns
/// JSON response string in CPPlayer format.
pub fn dispatch_api_call(method: &str, params: &str) -> String {
    let params: Value = match serde_json::from_str(params) {
        Ok(v) => v,
        Err(e) => {
            return serde_json::to_string(&response::error(400, &format!("Invalid JSON: {}", e)))
                .unwrap_or_default();
        }
    };

    let result = match method {
        // Required APIs
        "song/url/v1" | "song/url/v1/302" | "song/download/url/v1" => {
            handlers::song::handle_song_url(&params)
        }
        "song/detail" => handlers::song::handle_song_detail(&params),
        "lyric/new" => handlers::lyric::handle_lyric(&params),

        // Search APIs
        "cloudsearch" => handlers::search::handle_search(&params),
        "search/hot/detail" => handlers::search::handle_hot_search(&params),
        "search/suggest" => handlers::search::handle_search_suggest(&params),

        // Auth APIs
        "login/status" => handlers::auth::handle_login_status(&params),
        "register/anonimous" => handlers::auth::handle_register_anonymous(&params),
        "login/qr/key" => response::not_supported(),
        "login/qr/create" => response::not_supported(),
        "login/qr/check" => response::not_supported(),
        "login" => response::not_supported(),
        "login/cellphone" => response::not_supported(),
        "captcha/sent" => response::not_supported(),
        "logout" => response::not_supported(),

        // Playlist APIs
        "playlist/detail" => handlers::playlist::handle_playlist_detail(&params),
        "playlist/track/all" => handlers::playlist::handle_playlist_tracks(&params),
        "user/playlist" | "user/playlist/create" | "user/playlist/collect" => {
            handlers::playlist::handle_user_playlists(&params)
        }
        "playlist/create" => handlers::playlist::handle_create_playlist(&params),
        "playlist/delete" => handlers::playlist::handle_delete_playlist(&params),
        "playlist/tracks" => handlers::playlist::handle_playlist_edit_tracks(&params),
        "playlist/subscribe" => response::not_supported(),

        // User APIs
        "user/detail" => handlers::auth::handle_user_detail(&params),
        "user/cloud" => response::not_supported(),
        "likelist" => handlers::song::handle_likelist(&params),
        "like" => handlers::song::handle_like(&params),
        "recommend/songs" => response::not_supported(),
        "recommend/resource" => response::not_supported(),
        "recommend/songs/dislike" => response::not_supported(),

        // Artist APIs
        "artist/detail" => response::not_supported(),
        "artist/songs" => response::not_supported(),
        "artist/album" => response::not_supported(),

        // Playback APIs
        "scrobble" => handlers::song::handle_scrobble(&params),
        "personal_fm" => response::not_supported(),
        "playmode/intelligence/list" => response::not_supported(),

        // Comment APIs
        "comment/music" | "comment/playlist" | "comment/album" | "comment/mv"
        | "comment/dj" | "comment/video" | "comment/floor" | "comment/like"
        | "comment" => response::not_supported(),

        // Message APIs
        "pl/count" | "msg/recentcontact" | "msg/private" | "msg/private/history"
        | "msg/private/mark/read" | "send/text" => response::not_supported(),

        // Discovery APIs
        "toplist" | "toplist_detail" | "top_song" | "top_album" | "top_artists"
        | "top_playlist" | "top_playlist_highquality" | "personalized"
        | "personalized_newsong" | "banner" | "history_recommend_songs"
        | "history_recommend_songs_detail" => response::not_supported(),

        // Similar APIs
        "simi_song" | "simi_artist" | "simi_playlist" => response::not_supported(),

        // Sign-in
        "daily/signin" => response::not_supported(),

        // Settings
        "settings/schema" => handlers::auth::handle_settings_schema(&params),
        "settings/save" => handlers::auth::handle_settings_save(&params),

        // Unknown method
        _ => response::not_supported(),
    };

    serde_json::to_string(&result).unwrap_or_default()
}

/// Create a YTMusicClient from request parameters.
///
/// If `cookie` is present in params, creates an authenticated client.
/// Otherwise, creates an unauthenticated client.
pub(crate) fn create_client_from_params(params: &Value) -> Result<YTMusicClient, String> {
    let mut builder = YTMusicClient::builder();

    if let Some(cookie) = params.get("cookie").and_then(|v| v.as_str()) {
        if !cookie.is_empty() {
            let auth = BrowserAuth {
                cookie: cookie.to_string(),
                x_goog_authuser: "0".to_string(),
                origin: "https://music.youtube.com".to_string(),
            };
            builder = builder.with_browser_auth(auth);
        }
    }

    builder.build().map_err(|e| format!("Failed to create client: {}", e))
}
