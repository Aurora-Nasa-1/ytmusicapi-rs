//! CPPlayer JNI Provider adapter for YouTube Music API.
//!
//! This module wraps the YTMusicClient to provide a JNI interface compatible
//! with CPPlayer's provider system. It maps CPPlayer's standardized API methods
//! to YouTube Music API calls and transforms responses to match the expected format.

mod dispatcher;
mod handlers;
mod response;

pub use dispatcher::dispatch_api_call;
pub use response::*;
