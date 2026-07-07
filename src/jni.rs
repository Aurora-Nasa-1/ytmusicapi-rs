//! JNI entry points for CPPlayer.

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::jstring;

use crate::cpplayer::dispatch_api_call;

/// Start native server (no-op for YTM provider).
///
/// YouTube Music doesn't require a separate server process.
#[unsafe(no_mangle)]
pub extern "C" fn Java_cp_player_provider_JniProvider_startNativeServer(
    _env: JNIEnv,
    _class: JClass,
    _host: JString,
    _port: i32,
) {
    // No-op: YouTube Music API doesn't need a local server
}

/// Call API method (core function).
///
/// Dispatches the API call to the appropriate handler based on method name.
#[unsafe(no_mangle)]
pub extern "C" fn Java_cp_player_provider_JniProvider_nativeCallApi(
    mut env: JNIEnv,
    _class: JClass,
    method: JString,
    params_json: JString,
) -> jstring {
    let method: String = match env.get_string(&method) {
        Ok(s) => s.into(),
        Err(e) => {
            let error_msg = format!("{{\"code\": 500, \"msg\": \"Failed to read method: {}\"}}", e);
            let output = env.new_string(&error_msg).unwrap();
            return output.into_raw();
        }
    };

    let params: String = match env.get_string(&params_json) {
        Ok(s) => s.into(),
        Err(e) => {
            let error_msg = format!("{{\"code\": 500, \"msg\": \"Failed to read params: {}\"}}", e);
            let output = env.new_string(&error_msg).unwrap();
            return output.into_raw();
        }
    };

    let response = dispatch_api_call(&method, &params);

    let output = env.new_string(&response).unwrap();
    output.into_raw()
}

/// Analyze audio file (stub).
///
/// YouTube Music doesn't provide audio analysis via API.
#[unsafe(no_mangle)]
pub extern "C" fn Java_cp_player_provider_JniProvider_analyzeAudioFile(
    mut env: JNIEnv,
    _class: JClass,
    _path: JString,
) -> jstring {
    let response = r#"{"code": -1, "msg": "Audio analysis not supported by YouTube Music provider"}"#;
    let output = env.new_string(response).unwrap();
    output.into_raw()
}
