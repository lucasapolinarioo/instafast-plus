## What's new in v0.2.6

### Track specific profiles
You can now monitor followers and following changes for any public or followed Instagram account from the Followers & Unfollow Tracker panel (under the `Track User` tab on Linux, or the `Track specific user` section on Windows and macOS). The first sync saves a local baseline in the encrypted vault. Subsequent syncs record who unfollowed the target, who started following them, who the target unfollowed, and who they started following, with filters by event type.

### Anonymous profile viewer
A new `View anonymously` button next to the block checker lets you open a profile without your account cookies, so public profiles remain visible even if the user blocked your main account. On Linux, it opens an isolated ephemeral WebKitGTK window that routes clicks on public posts and reels to Instagram's public embed player, paired with a public summary tab. On Windows and macOS, it loads the public profile summary and links to open the profile or posts in your browser. Stories still require a logged-in account on Instagram's servers, so viewing stories from a blocked account requires a secondary profile in the Accounts menu.

### Complete CLI and desktop localization (PR #6)
Thanks to @fajarsulaksono for localizing the remaining Portuguese-only surfaces across the CLI (`--help` and startup logs), WebView unfollow/sync engine messages, and Windows/macOS desktop shell toasts, dialogs, and validation errors. PR #6 also fixed a Windows/macOS compile error in the tracked-target removal handler.

### Bug fixes and desktop improvements
- Added a Linux X11 Intel GPU guard that sets `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1` before WebKitGTK starts. It keeps GPU rendering and accelerated compositing enabled while forcing the shared-memory buffer transport, avoiding WebKitWebProcess freezes during full navigation on WebKitGTK 2.54.0. Existing WebKit renderer environment variables are respected.
- Fixed unclickable link stickers in Stories on Linux, Windows, and macOS by handling `NewWindowAction`, `connect_create`, and `with_new_window_req_handler` for external URLs and internal Instagram links (#7).
- Hid the Windows console window on release builds (`windows_subsystem = "windows"`) and added the application window icon on Windows and macOS (#2).
