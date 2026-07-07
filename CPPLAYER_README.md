# YouTube Music Provider for CPPlayer

This is a JNI-based music provider for [CPPlayer](https://github.com/cp-player) that uses YouTube Music as the data source.

## Features

- **Search**: Search for songs, artists, albums, and playlists
- **Playlists**: View and manage your YouTube Music playlists
- **Liked Songs**: Access your liked songs collection
- **Song Details**: Get song metadata including artist and album info
- **Settings**: Configure your YouTube Music cookie for authentication

## Installation

### Pre-built Module

1. Download the latest `cpplayer-ytmusic-arm64.zip` from [Releases](../../releases)
2. Open CPPlayer
3. Go to **Settings → Module Management → Import Module**
4. Select the downloaded `.zip` file

### Build from Source

```bash
# Install Rust and Android target
rustup target add aarch64-linux-android

# Install Android NDK (e.g., via Android Studio or sdkmanager)
export ANDROID_NDK_HOME=/path/to/ndk

# Build
cargo build --release --target aarch64-linux-android --features jni --lib

# Package
cp target/aarch64-linux-android/release/libytmusicapi.so .
zip -r cpplayer-ytmusic.zip manifest.json libytmusicapi.so
```

## Authentication

To use authenticated features (playlists, liked songs, etc.):

1. Open [YouTube Music](https://music.youtube.com) in your browser
2. Sign in to your Google account
3. Open Developer Tools (F12)
4. Go to the **Network** tab
5. Refresh the page
6. Click on any request to `music.youtube.com`
7. In **Request Headers**, copy the full `cookie` value
8. In CPPlayer, go to the provider settings and paste your cookie

### Cookie Format

Your cookie should look something like:
```
SID=...; SSID=...; HSID=...; SAPISID=...; __Secure-3PAPISID=...; ...
```

**Important**: The cookie must include `__Secure-3PAPISID` for authentication to work.

## Supported APIs

| Feature | Status | Notes |
|---------|--------|-------|
| Search (songs, artists, albums, playlists) | ✅ | Via `cloudsearch` |
| Song URL | ⚠️ | Returns watch URL, not direct stream |
| Song Details | ✅ | Via `song/detail` |
| Lyrics | ⚠️ | Limited availability |
| Playlists | ✅ | View, create, delete |
| Liked Songs | ✅ | Via `likelist` |
| Like/Unlike | ✅ | Via `like` |
| Login Status | ✅ | Cookie-based |
| Comments | ❌ | Not available |
| Hot Search | ❌ | Not available |
| Recommendations | ❌ | Not available |

## Limitations

1. **Streaming URLs**: YouTube Music doesn't provide direct streaming URLs via the same API. The provider returns a watch URL that can be opened in a browser or handled by a capable player.

2. **Lyrics**: Lyrics availability depends on the song and region. Not all songs have lyrics.

3. **No QR Login**: YouTube Music uses Google account authentication, which requires browser cookies instead of QR code login.

4. **ID Format**: YouTube uses alphanumeric video IDs (e.g., `dQw4w9WgXcQ`) instead of numeric IDs.

## Troubleshooting

### "Authentication required" errors
- Make sure your cookie is valid and not expired
- Re-copy the cookie from your browser
- Ensure the cookie includes `__Secure-3PAPISID`

### No search results
- Check your internet connection
- Verify the cookie is valid (if using authenticated features)

### Module not loading
- Ensure the `.so` file is for the correct architecture (arm64 for most devices)
- Check CPPlayer logs for error messages

## Development

See the main [README](README.md) for the underlying YouTube Music API client library.

## License

MIT
