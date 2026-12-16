<p align="center">
  <img src="assets/icon-512.png" width="112" alt="InstaFast Plus" />
</p>

# InstaFast Plus

InstaFast Plus is a Rust desktop client for Instagram with per-account browser sessions and an encrypted SQLCipher vault.

<p align="center">
  <a href="https://discord.gg/8MnXbuKWaq">
    <img src="https://img.shields.io/badge/Join_Discord-Community_(EN_%7C_PT_%7C_ES)-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Join Discord Community" height="44">
  </a>
  <a href="https://ko-fi.com/apolinario">
    <img src="https://img.shields.io/badge/Support_on_Ko--fi-Donate-FF5E5B?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Support on Ko-fi" height="44">
  </a>
</p>

<p align="center">
  Support, release notes, and community discussions on the <a href="https://discord.gg/8MnXbuKWaq"><strong>ZapFast &amp; InstaFast Plus Discord Server</strong></a>. If you enjoy this project and want to help keep it going, consider <a href="https://ko-fi.com/apolinario"><strong>donating on Ko-fi</strong></a>.
</p>

<p align="center">
  <img src="assets/screenshot-home.jpg" alt="InstaFast Plus Home" width="860" />
</p>

## Platform support

| Platform | WebView | Vault key | Distribution |
| --- | --- | --- | --- |
| Linux x86_64 (Wayland and X11) | WebKitGTK 6.0 | Secret Service | tar.gz, AppImage, AUR |
| Windows x86_64 | WebView2 | Credential Manager | ZIP containing the executable |
| macOS 14+ (Apple Silicon and Intel) | WKWebView | Keychain | ZIP containing the app bundle |

Windows and macOS run the same injected mod and IPC engine (`js_start`, `js_end`, `themes`) as Linux, providing full feature parity across Ghost Mode (Ghost Story, Ghost Direct, inline double-check manual mark-as-read, Anti-Typing, Ghost Live, presence hiding), native inline media and full-carousel downloads, Story audio muxing, 3-second post-download open/folder bar, long-press HD profile pictures, Direct Anti-Delete archival and inline preservation, View-Once captures, live Unfollow Tracker sync and paced batch unfollowing, the authenticated + anonymous block vs deleted account checker, live `Ctrl+K` / `Cmd+K` profile search, inline translation, per-account proxy and session isolation with logout, encrypted `.ifbackup` preferences, and App Lock / per-chat protection.

Only OS-level integrations differ: Linux uses WebKitGTK native content-blocker rules alongside JS/DOM filtering and supports `fprintd`/`polkit` biometric unlock, while Windows and macOS use JS/DOM filtering inside WebView2/WKWebView and PIN/password App Lock.

WebView data stays local to its platform and profile. Sign in again when moving between Linux, Windows, and macOS.

## Features

### Privacy and Ghost Mode

- Ghost Story blocks REST and GraphQL story-seen mutations (`PolarisStoriesV3SeenMutation`, `StoriesUpdateSeenStateMutation`, and legacy `/stories/reel/seen`).
- Ghost Direct blocks HTTP, GraphQL, and binary MQTT/LightSpeed WebSocket read receipts.
- Manual mark-as-read adds an inline double-check button to both full-screen Direct and the minimized feed chat popup.
- Anti-typing, Ghost Live, and online presence suppression block outgoing typing, live heartbeat, and activity requests.
- App Lock and per-chat lock protect the window or individual Direct threads with a PIN or password (PBKDF2-HMAC-SHA256) and optional Linux biometric unlock (`fprintd`).

### Media downloads and viewing

- Native-style download icons sit directly inside feed posts, Stories, Reels, and Direct messages.
- Carousel posts open a menu to download either the active slide or every photo and video in the carousel.
- Story downloads support audio muxing via `ffmpeg` when music is attached.
- Completed downloads show a 3-second action bar to open the saved file or its folder.
- Clicking a profile picture opens Stories as usual; clicking and holding opens the full-resolution profile photo (`profile_pic_url_hd`).

### Direct Anti-Delete and encrypted vault

- Incoming Direct messages and media are archived locally in an encrypted SQLCipher database so unsent messages stay visible inline.
- View-once media can be archived locally for replay inside the native viewer.
- Encrypted `.ifbackup` (AES-256-GCM) export and import cover local settings and vault data.

### Feed, navigation, and account tools

- Content blockers and DOM collapse rules hide feed, Story, Reels, and Shopping ads without breaking Instagram's virtualized feed scroll.
- `Ctrl+K` opens the command palette with live Instagram profile search.
- Unfollow Tracker syncs followers and following lists, lists non-reciprocal accounts, and supports paced batch unfollowing with automatic GraphQL fallback and cooldowns.
- Block checker runs an authenticated probe plus a zero-cookie public check to distinguish blocked accounts from deleted or deactivated profiles.
- Multi-account profiles isolate WebKit cookies, storage, proxies, and vault namespaces, with a built-in logout action for the active account.

## System requirements (Linux)

- GTK 4 (`gtk4`)
- WebKitGTK 6.0 (`webkitgtk-6.0`)
- GStreamer base, good, bad, and libav plugins (`gst-plugins-base`, `gst-plugins-good`, `gst-plugins-bad`, `gst-libav`) for H.264/VP9/AV1 video playback
- `ffmpeg` (optional, for muxing Stories with music)
- `fprintd` or `pkexec` (optional, for biometric unlock)
- Rust 1.98+ (edition 2024) when building from source

## Installation

### Prebuilt Linux release

Download `instafast-plus-v0.1.0-linux-x86_64.tar.gz` from the [GitHub Releases](https://github.com/lucasapolinarioo/instafast-plus/releases) page, extract it, and run:

```bash
tar -xzf instafast-plus-v0.1.0-linux-x86_64.tar.gz
cd instafast-plus-v0.1.0-linux-x86_64
./instafast-plus
```

### Windows and macOS packages

Download the ZIP for your operating system and CPU from [GitHub Releases](https://github.com/lucasapolinarioo/instafast-plus/releases) or the artifacts of a desktop workflow run. Extract before opening the executable or app bundle.

- Windows requires the [Microsoft Edge WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Windows 11 includes it.
- The macOS workflow creates an ad-hoc-signed app. Public distribution through Gatekeeper requires Developer ID signing and notarization.

### Arch Linux (AUR)

AUR packaging files (`PKGBUILD` and `.SRCINFO`) live under [packaging/aur/instafast-plus](packaging/aur/instafast-plus) (build from source) and [packaging/aur/instafast-plus-bin](packaging/aur/instafast-plus-bin) (prebuilt binary):

```bash
cd packaging/aur/instafast-plus-bin
makepkg -si
```

### Build from source

```bash
git clone https://github.com/lucasapolinarioo/instafast-plus.git
cd instafast-plus
cargo build --release --locked
```

On Windows, build with the Rust MSVC toolchain, Visual Studio C++ Build Tools, Perl, and NASM. Run `target/release/instafast-plus.exe`. On macOS, install the Xcode command-line tools. To build the app bundle locally:

```bash
MACOSX_DEPLOYMENT_TARGET=14.0 cargo build --release --locked
mkdir -p dist
bash packaging/macos/package.sh target/release/instafast-plus dist/instafast-plus-macos.zip 0.1.0
```

On Linux, run `target/release/instafast-plus` after installing the system dependencies above.

## CLI options

- `--demo` opens an offline interactive sandbox in a temporary directory.
- `--account <ID>` launches with a specific isolated account profile.
- `--safe-mode` disables Linux WebView mods. Windows and macOS already run without those mods.
- `--disable-dmabuf` on Linux sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` before GTK/WebKit initialization.
- On Linux X11 with an Intel GPU, the app sets `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1` before GTK/WebKit initialization to keep GPU rendering and accelerated compositing active while using the shared-memory buffer transport. Existing `WEBKIT_DMABUF_RENDERER_FORCE_SHM` or `WEBKIT_DISABLE_DMABUF_RENDERER` values are respected, so setting either one yourself overrides the automatic guard.
- `--reset-lock` clears the App Lock and per-chat lock verifiers.
- `--quit` asks a running instance to exit cleanly.

## License

MIT. See [LICENSE](LICENSE).
