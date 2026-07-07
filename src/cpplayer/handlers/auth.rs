//! Auth-related API handlers.

use serde_json::{json, Value};

use crate::cpplayer::dispatcher::create_client_from_params;
use crate::cpplayer::response;

/// Handle `login/status` - Check login status.
///
/// For YouTube Music, we check if the client has valid authentication.
pub fn handle_login_status(params: &Value) -> Value {
    let client = match create_client_from_params(params) {
        Ok(c) => c,
        Err(e) => return response::error(500, &e),
    };

    if client.is_authenticated() {
        // Try to verify the auth by making a simple request
        let rt = match tokio::runtime::Runtime::new() {
            Ok(rt) => rt,
            Err(e) => return response::error(500, &format!("Runtime error: {}", e)),
        };

        // Try to get library playlists to verify auth
        match rt.block_on(client.get_library_playlists(Some(1))) {
            Ok(_) => {
                response::success(json!({
                    "data": {
                        "profile": {
                            "userId": "ytm_user",
                            "nickname": "YouTube Music User",
                            "avatarUrl": "",
                            "signature": "",
                            "follows": 0,
                            "followeds": 0
                        }
                    }
                }))
            }
            Err(_) => {
                // Auth might be invalid
                response::success(json!({
                    "data": {
                        "profile": null
                    },
                    "msg": "Authentication invalid or expired"
                }))
            }
        }
    } else {
        response::success(json!({
            "data": {
                "profile": null
            },
            "msg": "Not authenticated"
        }))
    }
}

/// Handle `register/anonimous` - Anonymous registration.
///
/// YouTube Music doesn't require explicit anonymous registration.
/// Returns a success response.
pub fn handle_register_anonymous(_params: &Value) -> Value {
    response::success(json!({
        "cookie": ""
    }))
}

/// Handle `user/detail` - Get user details.
pub fn handle_user_detail(params: &Value) -> Value {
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

    // Try to get user info via library playlists (indirect way)
    match rt.block_on(client.get_library_playlists(Some(1))) {
        Ok(_) => {
            response::success(json!({
                "profile": {
                    "userId": "ytm_user",
                    "nickname": "YouTube Music User",
                    "avatarUrl": "",
                    "signature": "",
                    "follows": 0,
                    "followeds": 0
                }
            }))
        }
        Err(e) => response::error(500, &format!("Failed to get user details: {}", e)),
    }
}

/// Handle `settings/schema` - Get provider settings schema.
pub fn handle_settings_schema(_params: &Value) -> Value {
    response::success(json!({
        "data": [
            {
                "key": "cookie",
                "name": "YouTube Music Cookie",
                "type": "input",
                "description": "Paste your YouTube Music cookie here. Get it from browser DevTools (F12 > Network > cookie header).",
                "defaultValue": ""
            },
            {
                "key": "language",
                "name": "Language",
                "type": "select",
                "description": "Response language",
                "defaultValue": "en",
                "options": [
                    {"label": "English", "value": "en"},
                    {"label": "Chinese", "value": "zh"},
                    {"label": "Japanese", "value": "ja"},
                    {"label": "Korean", "value": "ko"}
                ]
            }
        ]
    }))
}

/// Handle `settings/save` - Save provider settings.
pub fn handle_settings_save(params: &Value) -> Value {
    let _settings = match params.get("settings").and_then(|v| v.as_str()) {
        Some(s) => s,
        None => return response::error(400, "Missing 'settings' parameter"),
    };

    // Settings are stored by CPPlayer, we just acknowledge
    response::success(json!({}))
}
