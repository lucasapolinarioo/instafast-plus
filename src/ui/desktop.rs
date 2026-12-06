//! Desktop shell for WebView2 and WKWebView. The local toolbar and lock screen
//! use a separate webview from Instagram.
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, bail};
use serde::Deserialize;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::run_return::EventLoopExtRunReturn;
use tao::window::{Window, WindowBuilder};
use tray_icon::TrayIcon;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use wry::http::{Response, header};
use wry::{NewWindowResponse, Rect, WebView, WebViewBuilder};

use crate::core::accounts::{add_account, remove_account, switch_account};
use crate::core::app_lock::{AppLockState, UnlockOutcome};
use crate::core::config::{AppConfig, ConfigStore, Language, LockMethod, ProxyKind};
use crate::core::crypto::generate_session_nonce;
use crate::core::instance::InstanceCommand;
use crate::core::paths::AppPaths;
use crate::core::url_cleaner::{
    clean_url, is_embedded_auth_or_challenge_url, is_instagram_internal_url, is_safe_external_url,
};
use crate::ipc::{
    IgSearchProfile, JsEnvelope, JsEvent, RustCommand, SyncUserEntry, UnfollowTarget,
    copy_text_to_clipboard,
};
use crate::mods::compile_all;
use crate::mods::demo_sandbox::build_demo_html;
use crate::ui::block_checker::{
    AuthProfileProbe, PublicProfileProbe, check_public_instagram_profile, evaluate_block_verdict,
};
use crate::ui::{LaunchOptions, desktop_features as features};
use crate::vault::{
    AntiDeleteFilter, DownloadMediaType, DownloadRequest, DownloadStatus, NotificationKind,
    RecordDeletedMessageInput, RecordDirectMessageInput, RecordViewOnceInput, TranslationContext,
    TranslationRequest,
};
use zeroize::Zeroizing;

const HOME: &str = "https://www.instagram.com/";
const TOOLBAR_HEIGHT: f64 = 52.0;
const RAIL_WIDTH: f64 = 69.0;
#[cfg(windows)]
const SHELL_URL: &str = "http://ifplus.localhost/";
#[cfg(target_os = "macos")]
const SHELL_URL: &str = "ifplus://localhost/";

enum DesktopEvent {
    Instance(InstanceCommand),
    Ready,
    Action(Action),
    Activity,
    ProtectedChat(String),
    MediaFound {
        account: String,
        page: String,
        data: String,
    },
    DownloadChanged,
    DownloadCompleted(String),
    ClearRecentDownload(u64),
    MediaProcessed(Result<(), String>),
    Js(JsEvent),
    DispatchBrowser(RustCommand),
    BlockVerdict {
        title: String,
        detail: String,
        is_alert: bool,
    },
    UpdateAvailable(crate::core::updater::UpdateInfo),
    UpdateInstallResult(Result<(), String>),
}

#[derive(Default)]
struct DesktopFeatures {
    allowed_chat: Option<String>,
    selected_chat: Option<String>,
    last_chat_attempt: Option<Instant>,
    downloads: bool,
    panel: Option<AuxPanel>,
    receipt: Option<features::ReceiptGrant>,
    browser_nonce: String,
    recent_download: Option<(u64, String)>,
    recent_download_gen: u64,
    toast: String,
    followers_sync_status: String,
    target_sync_status: String,
    unfollow_status: String,
    unfollow_running: bool,
    block_verdict: Option<(String, String, bool)>,
    profile_search_results: Vec<IgSearchProfile>,
    profile_search_error: Option<String>,
    update_info: Option<crate::core::updater::UpdateInfo>,
    update_installing: bool,
    update_error: String,
}

#[derive(Clone, Copy, PartialEq, serde::Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AuxPanel {
    Vault,
    Followers,
    Palette,
    Accounts,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Action {
    Home,
    Explore,
    Reels,
    Direct,
    Stories,
    IgSearch,
    IgNotifications,
    ViewerProfile,
    Back,
    Forward,
    Reload,
    Settings,
    Done,
    Downloads,
    DownloadsFolder,
    ConvertAudio,
    MuxAudio,
    SaveChatSecret {
        current: String,
        secret: String,
        confirm: String,
    },
    SaveMedia,
    MarkRead,
    OpenPanel {
        panel: AuxPanel,
    },
    OpenProfile {
        username: String,
    },
    ImportFollowers,
    ExportPreferences {
        passphrase: String,
        confirm: String,
    },
    ImportPreferences {
        passphrase: String,
    },

    CancelMedia {
        id: i64,
    },
    SavePrivacy {
        options: BTreeMap<String, bool>,
    },
    Chat {
        chat: String,
        operation: ChatOperation,
        secret: String,
    },
    Lock,
    Unlock {
        secret: String,
    },
    SaveLock {
        method: LockMethod,
        current: String,
        secret: String,
        confirm: String,
        minutes: u32,
    },
    DisableLock {
        current: String,
    },
    SwitchAccount {
        id: String,
    },
    AddAccount {
        name: String,
    },
    RemoveAccount {
        id: String,
    },
    Logout,
    ToggleTheme,
    ToggleGhost,
    OpenFile {
        path: String,
    },
    OpenFolder {
        path: String,
    },
    SyncFollowers,
    CancelFollowersSync,
    StartUnfollow {
        usernames: Vec<String>,
    },
    PauseUnfollow,
    ResumeUnfollow,
    StopUnfollow,
    CheckBlockStatus {
        username: String,
    },
    SearchProfiles {
        query: String,
    },
    TraySettings {
        close_to_tray: bool,
        start_minimized_to_tray: bool,
    },
    SetLanguage {
        language: String,
    },
    InstallUpdate,
    DismissUpdate,
    SyncTargetFollowers {
        target_username: String,
    },
    CancelTargetFollowersSync,
    RemoveTrackedTarget {
        target_username: String,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum ChatOperation {
    Hide,
    Lock,
    Unprotect,
    Open,
}

pub fn run(mut options: LaunchOptions) -> anyhow::Result<()> {
    #[cfg(target_os = "macos")]
    {
        let version = std::process::Command::new("/usr/bin/sw_vers")
            .arg("-productVersion")
            .output()?;
        let major = std::str::from_utf8(&version.stdout)?
            .trim()
            .split('.')
            .next()
            .and_then(|part| part.parse::<u32>().ok());
        anyhow::ensure!(
            version.status.success() && major.is_some_and(|major| major >= 14),
            crate::core::i18n::tr(
                options.config.language,
                "InstaFast Plus requer macOS 14 ou mais recente.",
                "InstaFast Plus requires macOS 14 or newer.",
            )
        );
    }
    let mut event_loop = EventLoopBuilder::<DesktopEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_title("InstaFast Plus")
        .with_inner_size(LogicalSize::new(
            options.config.window_width,
            options.config.window_height,
        ))
        .with_maximized(options.config.window_maximized)
        .with_visible(false)
        .build(&event_loop)?;
    let shell_data = tempfile::tempdir()?;
    let shell_result = build_shell(&window, shell_data.path(), proxy.clone());
    #[cfg(windows)]
    let shell_result = shell_result.context(crate::core::i18n::tr(
        options.config.language,
        "Falha ao iniciar a interface. Verifique se o Microsoft Edge WebView2 Runtime está instalado.",
        "Failed to start the interface. Make sure the Microsoft Edge WebView2 Runtime is installed.",
    ));
    let shell = shell_result?;
    let mut browser = None;
    let mut tray = None;
    let mut lock = AppLockState::from_config(&options.config);
    let mut settings = false;
    let mut pending = options.initial_url.take().filter(|url| instagram_url(url));
    let store = ConfigStore::from_paths(&options.paths);
    let mut error = String::new();
    let mut ready = false;
    let mut extra = DesktopFeatures::default();

    if let Some(guard) = options.instance_guard.as_ref() {
        let receiver = guard.receiver().clone();
        let proxy = proxy.clone();
        options.tokio_rt.spawn(async move {
            while let Ok(command) = receiver.recv().await {
                if proxy.send_event(DesktopEvent::Instance(command)).is_err() {
                    break;
                }
            }
        });
    }

    let progress = options.download_progress_rx.clone();
    let progress_proxy = proxy.clone();
    options.tokio_rt.spawn(async move {
        let mut last = Instant::now();
        while let Ok(event) = progress.recv().await {
            if event.status == DownloadStatus::Completed && !event.local_path.is_empty() {
                let _ = progress_proxy
                    .send_event(DesktopEvent::DownloadCompleted(event.local_path.clone()));
            }
            if matches!(
                event.status,
                DownloadStatus::Completed | DownloadStatus::Failed | DownloadStatus::Cancelled
            ) || last.elapsed() >= Duration::from_millis(300)
            {
                if progress_proxy
                    .send_event(DesktopEvent::DownloadChanged)
                    .is_err()
                {
                    break;
                }
                last = Instant::now();
            }
        }
    });

    let result = event_loop.run_return(|event, _, flow| {
        *flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(500));
        let mut refresh = lock.check_inactivity();
        if refresh {
            settings = false;
        }
        match event {
            Event::NewEvents(StartCause::Init) => {
                if !options.is_demo {
                    tray = build_tray(proxy.clone())
                        .map_err(|err| log::warn!("tray: {err}"))
                        .ok();
                    let upd_proxy = proxy.clone();
                    let net_proxy = options
                        .config
                        .active_account()
                        .map(|a| a.proxy.clone())
                        .filter(|p| p.kind != ProxyKind::System);
                    options.tokio_rt.spawn(async move {
                        tokio::time::sleep(Duration::from_secs(2)).await;
                        if let Ok(Some(info)) =
                            crate::core::updater::check_latest_release(net_proxy.as_ref()).await
                        {
                            let _ = upd_proxy.send_event(DesktopEvent::UpdateAvailable(info));
                        }
                    });
                }
                let start_hidden =
                    options.config.start_minimized_to_tray && tray.is_some() && pending.is_none();
                window.set_visible(!start_hidden);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                save_geometry(&window, &mut options.config, &store);
                if options.config.close_to_tray && tray.is_some() {
                    window.set_visible(false);
                    if extra.allowed_chat.take().is_some() {
                        browser.take();
                    }
                    lock.lock_now();
                    settings = false;
                    refresh = true;
                } else {
                    *flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                refresh = true;
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => lock.note_activity(),
            Event::UserEvent(DesktopEvent::Activity) if window.is_focused() => lock.note_activity(),
            #[cfg(target_os = "macos")]
            Event::Reopen {
                has_visible_windows: false,
                ..
            } => {
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
            }
            Event::UserEvent(DesktopEvent::Ready) => {
                ready = true;
                refresh = true;
            }
            Event::UserEvent(DesktopEvent::Instance(InstanceCommand::Quit)) => {
                save_geometry(&window, &mut options.config, &store);
                *flow = ControlFlow::Exit;
            }
            Event::UserEvent(DesktopEvent::Instance(command)) => {
                if let InstanceCommand::Open(url) = &command
                    && instagram_url(&url)
                    && !options.is_demo
                {
                    pending = Some(url.to_owned());
                    settings = false;
                } else if command == InstanceCommand::Panic {
                    if extra.allowed_chat.take().is_some() {
                        browser.take();
                    }
                    lock.lock_now();
                    window.set_visible(false);
                    settings = false;
                    refresh = true;
                }
                if !matches!(command, InstanceCommand::Panic) {
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                    refresh = true;
                }
            }
            Event::UserEvent(DesktopEvent::Action(action)) => {
                lock.note_activity();
                error.clear();
                let result = match action {
                    Action::SaveMedia if !lock.is_locked() => {
                        queue_media_probe(&options, browser.as_ref(), proxy.clone())
                    }
                    Action::MarkRead if !lock.is_locked() => {
                        grant_read_receipt(&options, &mut browser, &mut extra, &mut pending)
                    }
                    Action::ImportFollowers
                        if !lock.is_locked() && extra.panel == Some(AuxPanel::Followers) =>
                    {
                        import_followers(&options)
                    }
                    Action::ExportPreferences {
                        passphrase,
                        confirm,
                    } if !lock.is_locked() && extra.panel == Some(AuxPanel::Vault) => {
                        export_preferences(
                            &options.config,
                            &Zeroizing::new(passphrase),
                            &Zeroizing::new(confirm),
                        )
                    }
                    Action::ImportPreferences { passphrase }
                        if !lock.is_locked() && extra.panel == Some(AuxPanel::Vault) =>
                    {
                        import_preferences(&mut options.config, &store, &Zeroizing::new(passphrase))
                            .map(|changed| {
                                if changed {
                                    pending = browser
                                        .take()
                                        .and_then(|view| view.url().ok())
                                        .filter(|url| instagram_url(url));
                                    settings = false;
                                    extra.panel = None;
                                }
                            })
                    }
                    Action::CancelMedia { id } if !lock.is_locked() => cancel_media(&options, id),
                    Action::ConvertAudio | Action::MuxAudio if !lock.is_locked() => {
                        process_local_media(
                            &options,
                            matches!(action, Action::MuxAudio),
                            proxy.clone(),
                        )
                    }
                    Action::OpenFile { path } if !lock.is_locked() => {
                        open::that_detached(&path).map_err(Into::into)
                    }
                    Action::OpenFolder { path } if !lock.is_locked() => {
                        let p = std::path::Path::new(&path);
                        let target = if p.is_file() {
                            p.parent().unwrap_or(p)
                        } else {
                            p
                        };
                        open::that_detached(target).map_err(Into::into)
                    }
                    Action::Logout if !lock.is_locked() => {
                        if let Some(view) = browser.as_ref() {
                            let _ = view.clear_all_browsing_data();
                            let _ = view.load_url("https://www.instagram.com/accounts/login/");
                        } else {
                            pending = Some("https://www.instagram.com/accounts/login/".to_owned());
                        }
                        extra.panel = None;
                        extra.downloads = false;
                        settings = false;
                        extra.toast = crate::core::i18n::tr(
                            options.config.language,
                            "Sessão encerrada. Faça login novamente.",
                            "Logged out. Please sign in again.",
                        )
                        .to_owned();
                        Ok(())
                    }
                    Action::ToggleTheme if !lock.is_locked() => {
                        let mut next = options.config.clone();
                        next.theme_id = if next.theme_id == "instagram_light" {
                            "instagram_dark".to_owned()
                        } else {
                            "instagram_light".to_owned()
                        };
                        store.save(&next).map_err(anyhow::Error::from).map(|()| {
                            options.config = next;
                            dispatch_browser_config(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &options.config,
                            );
                        })
                    }
                    Action::ToggleGhost if !lock.is_locked() => {
                        let mut next = options.config.clone();
                        let enable = !(next.ghost_story || next.ghost_direct || next.ghost_live);
                        next.ghost_story = enable;
                        next.ghost_direct = enable;
                        next.ghost_live = enable;
                        next.anti_typing = enable;
                        store.save(&next).map_err(anyhow::Error::from).map(|()| {
                            options.config = next;
                            dispatch_browser_config(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &options.config,
                            );
                            extra.toast = crate::core::i18n::tr(
                                options.config.language,
                                if enable {
                                    "Modo Fantasma ativado."
                                } else {
                                    "Modo Fantasma desativado."
                                },
                                if enable {
                                    "Ghost Mode enabled."
                                } else {
                                    "Ghost Mode disabled."
                                },
                            )
                            .to_owned();
                        })
                    }
                    Action::SyncFollowers if !lock.is_locked() => {
                        extra.followers_sync_status = crate::core::i18n::tr(
                            options.config.language,
                            "Sincronizando seguidores e seguindo...",
                            "Syncing followers and following...",
                        )
                        .to_owned();
                        dispatch_to_browser(
                            browser.as_ref(),
                            &extra.browser_nonce,
                            &RustCommand::SyncFollowersNow,
                        );
                        Ok(())
                    }
                    Action::CancelFollowersSync if !lock.is_locked() => {
                        extra.followers_sync_status = crate::core::i18n::tr(
                            options.config.language,
                            "Sincronização cancelada.",
                            "Sync cancelled.",
                        )
                        .to_owned();
                        dispatch_to_browser(
                            browser.as_ref(),
                            &extra.browser_nonce,
                            &RustCommand::CancelFollowersSync,
                        );
                        Ok(())
                    }
                    Action::SyncTargetFollowers { target_username } if !lock.is_locked() => {
                        let clean = target_username.trim().trim_start_matches('@').to_ascii_lowercase();
                        if !clean.is_empty() {
                            extra.target_sync_status = format!(
                                "@{clean}: {}",
                                crate::core::i18n::tr(
                                    options.config.language,
                                    "sincronizando...",
                                    "syncing...",
                                )
                            );
                            dispatch_to_browser(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &RustCommand::SyncTargetFollowers {
                                    target_username: clean,
                                },
                            );
                        }
                        Ok(())
                    }
                    Action::CancelTargetFollowersSync if !lock.is_locked() => {
                        extra.target_sync_status = crate::core::i18n::tr(
                            options.config.language,
                            "Sincronização cancelada.",
                            "Sync cancelled.",
                        )
                        .to_owned();
                        dispatch_to_browser(
                            browser.as_ref(),
                            &extra.browser_nonce,
                            &RustCommand::CancelTargetFollowersSync,
                        );
                        Ok(())
                    }
                    Action::RemoveTrackedTarget { target_username } if !lock.is_locked() => {
                        // `active_account_id` is a `String` field (not `Option`), and
                        // `VaultService::remove_tracked_target` takes `&str` and returns
                        // `VaultResult<()>`; the `match` arms evaluate to
                        // `Result<(), anyhow::Error>`, so map via `anyhow::Error::from`.
                        options
                            .vault
                            .remove_tracked_target(
                                &options.config.active_account_id,
                                &target_username,
                            )
                            .map_err(anyhow::Error::from)
                    }
                    Action::StartUnfollow { usernames } if !lock.is_locked() => {
                        let acc = options.config.active_account_id.clone();
                        let all_targets = options
                            .vault
                            .non_reciprocal_targets(&acc, &options.config.unfollow_whitelist)
                            .unwrap_or_default();
                        let targets: Vec<UnfollowTarget> = if usernames.is_empty() {
                            all_targets.into_iter().take(20).collect()
                        } else {
                            usernames
                                .into_iter()
                                .map(|u| {
                                    let uid = all_targets
                                        .iter()
                                        .find(|t| t.username.eq_ignore_ascii_case(&u))
                                        .and_then(|t| t.user_id.clone());
                                    UnfollowTarget {
                                        username: u,
                                        user_id: uid,
                                    }
                                })
                                .collect()
                        };
                        if targets.is_empty() {
                            extra.unfollow_status = crate::core::i18n::tr(
                                options.config.language,
                                "Nenhuma conta não recíproca na fila.",
                                "No non-reciprocal accounts in queue.",
                            )
                            .to_owned();
                        } else {
                            let names: Vec<String> =
                                targets.iter().map(|t| t.username.clone()).collect();
                            extra.unfollow_running = true;
                            extra.unfollow_status = format!(
                                "{} {} {}",
                                crate::core::i18n::tr(
                                    options.config.language,
                                    "Iniciando unfollow de",
                                    "Starting unfollow for",
                                ),
                                targets.len(),
                                crate::core::i18n::tr(
                                    options.config.language,
                                    "conta(s)...",
                                    "account(s)...",
                                ),
                            );
                            dispatch_to_browser(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &RustCommand::UnfollowUsers {
                                    usernames: names,
                                    targets,
                                    delay_min_secs: 6,
                                    delay_max_secs: 14,
                                    delay_min_ms: 6_000,
                                    delay_max_ms: 14_000,
                                    burst_size: 10,
                                    burst_pause_min_secs: 30,
                                    burst_pause_max_secs: 60,
                                    precheck_show_many: true,
                                    profile: "balanced".to_owned(),
                                    hourly_cap: 40,
                                    daily_cap: 150,
                                    already_done_hour: 0,
                                    already_done_day: 0,
                                    run_id: uuid::Uuid::new_v4().to_string(),
                                },
                            );
                        }
                        Ok(())
                    }
                    Action::PauseUnfollow if !lock.is_locked() => {
                        dispatch_to_browser(
                            browser.as_ref(),
                            &extra.browser_nonce,
                            &RustCommand::PauseAutoUnfollow,
                        );
                        Ok(())
                    }
                    Action::ResumeUnfollow if !lock.is_locked() => {
                        dispatch_to_browser(
                            browser.as_ref(),
                            &extra.browser_nonce,
                            &RustCommand::ResumeAutoUnfollow,
                        );
                        Ok(())
                    }
                    Action::StopUnfollow if !lock.is_locked() => {
                        extra.unfollow_running = false;
                        dispatch_to_browser(
                            browser.as_ref(),
                            &extra.browser_nonce,
                            &RustCommand::StopAutoUnfollow,
                        );
                        Ok(())
                    }
                    Action::CheckBlockStatus { username } if !lock.is_locked() => {
                        let clean = username
                            .trim()
                            .trim_start_matches("https://www.instagram.com/")
                            .trim_start_matches("https://instagram.com/")
                            .trim_matches('/')
                            .trim_start_matches('@')
                            .to_owned();
                        if !clean.is_empty() {
                            extra.block_verdict = Some((
                                format!(
                                    "{} @{clean}...",
                                    crate::core::i18n::tr(
                                        options.config.language,
                                        "Verificando",
                                        "Checking",
                                    )
                                ),
                                crate::core::i18n::tr(
                                    options.config.language,
                                    "Executando consulta autenticada e verificação pública...",
                                    "Running authenticated and public lookup...",
                                )
                                .to_owned(),
                                false,
                            ));
                            dispatch_to_browser(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &RustCommand::CheckUserBlockStatus {
                                    request_id: uuid::Uuid::new_v4().to_string(),
                                    username: clean,
                                },
                            );
                        }
                        Ok(())
                    }
                    Action::SearchProfiles { query } if !lock.is_locked() => {
                        let q = query.trim().to_owned();
                        if q.is_empty() {
                            extra.profile_search_results.clear();
                            extra.profile_search_error = None;
                        } else {
                            dispatch_to_browser(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &RustCommand::SearchIgProfiles {
                                    request_id: uuid::Uuid::new_v4().to_string(),
                                    query: q,
                                },
                            );
                        }
                        Ok(())
                    }
                    Action::Forward if !lock.is_locked() => {
                        if let Some(view) = browser.as_ref() {
                            let _ = view.evaluate_script("history.forward()");
                        }
                        Ok(())
                    }
                    Action::Stories if !lock.is_locked() => {
                        if options.is_demo {
                            dispatch_to_browser(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &RustCommand::NavigateTab {
                                    tab: "stories".to_owned(),
                                },
                            );
                        } else {
                            dispatch_to_browser(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &RustCommand::OpenStories,
                            );
                        }
                        Ok(())
                    }
                    Action::IgSearch if !lock.is_locked() => {
                        dispatch_to_browser(
                            browser.as_ref(),
                            &extra.browser_nonce,
                            &RustCommand::ToggleIgSearch,
                        );
                        Ok(())
                    }
                    Action::IgNotifications if !lock.is_locked() => {
                        dispatch_to_browser(
                            browser.as_ref(),
                            &extra.browser_nonce,
                            &RustCommand::ToggleIgNotifications,
                        );
                        Ok(())
                    }
                    Action::ViewerProfile if !lock.is_locked() => {
                        if options.is_demo {
                            dispatch_to_browser(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &RustCommand::NavigateTab {
                                    tab: "profile".to_owned(),
                                },
                            );
                        } else {
                            dispatch_to_browser(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &RustCommand::OpenViewerProfile,
                            );
                        }
                        Ok(())
                    }
                    Action::SetLanguage { language } if !lock.is_locked() => {
                        let mut next = options.config.clone();
                        next.language = if language == "pt-BR" || language == "pt_br" {
                            Language::PtBr
                        } else {
                            Language::En
                        };
                        store.save(&next).map_err(anyhow::Error::from).map(|()| {
                            options.config = next;
                            options
                                .vault
                                .set_notification_language(options.config.language);
                            dispatch_browser_config(
                                browser.as_ref(),
                                &extra.browser_nonce,
                                &options.config,
                            );
                        })
                    }
                    Action::DismissUpdate if !lock.is_locked() => {
                        extra.update_info = None;
                        extra.update_installing = false;
                        extra.update_error.clear();
                        Ok(())
                    }
                    Action::InstallUpdate if !lock.is_locked() => {
                        if let Some(info) = extra.update_info.clone()
                            && !extra.update_installing
                        {
                            extra.update_installing = true;
                            extra.update_error.clear();
                            let net_proxy = options
                                .config
                                .active_account()
                                .map(|a| a.proxy.clone())
                                .filter(|p| p.kind != ProxyKind::System);
                            let upd_proxy = proxy.clone();
                            options.tokio_rt.spawn(async move {
                                let res = crate::core::updater::download_and_install_update(
                                    &info,
                                    net_proxy.as_ref(),
                                )
                                .await
                                .map_err(|e| e.to_string());
                                let _ =
                                    upd_proxy.send_event(DesktopEvent::UpdateInstallResult(res));
                            });
                        }
                        Ok(())
                    }
                    _ => apply_action(
                        action,
                        &mut options.config,
                        &store,
                        &mut lock,
                        &mut settings,
                        &mut pending,
                        &mut browser,
                        &mut extra,
                    ),
                };
                if let Err(err) = result {
                    if !lock.is_locked() {
                        settings = true;
                    }
                    error = err.to_string();
                }
                refresh = true;
            }
            Event::UserEvent(DesktopEvent::ProtectedChat(id))
                if !lock.is_locked()
                    && extra.allowed_chat.as_deref() != Some(id.as_str())
                    && (options.config.is_chat_hidden(&id)
                        || options.config.is_chat_locked(&id)) =>
            {
                extra.selected_chat = Some(id);
                extra.downloads = false;
                extra.panel = None;
                settings = true;
                refresh = true;
            }
            Event::UserEvent(DesktopEvent::MediaFound {
                account,
                page,
                data,
            }) if !lock.is_locked()
                && account == options.config.active_account_id
                && browser.as_ref().and_then(|view| view.url().ok()).as_deref()
                    == Some(page.as_str()) =>
            {
                error = queue_displayed_media(&options, &page, &data)
                    .err()
                    .map(|err| err.to_string())
                    .unwrap_or_default();
                extra.panel = None;
                extra.downloads = true;
                settings = true;
                refresh = true;
            }
            Event::UserEvent(DesktopEvent::MediaProcessed(result))
                if extra.downloads && settings =>
            {
                error = result.err().unwrap_or_else(|| {
                    crate::core::i18n::tr(options.config.language, "Arquivo salvo.", "File saved.")
                        .to_owned()
                });
                refresh = true;
            }
            Event::UserEvent(DesktopEvent::DownloadChanged) if extra.downloads && settings => {
                refresh = true
            }
            Event::UserEvent(DesktopEvent::DownloadCompleted(path)) => {
                extra.recent_download_gen = extra.recent_download_gen.wrapping_add(1);
                let dl_gen = extra.recent_download_gen;
                extra.recent_download = Some((dl_gen, path));
                let p = proxy.clone();
                options.tokio_rt.spawn(async move {
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    let _ = p.send_event(DesktopEvent::ClearRecentDownload(dl_gen));
                });
                refresh = true;
            }
            Event::UserEvent(DesktopEvent::ClearRecentDownload(dl_gen)) => {
                if extra
                    .recent_download
                    .as_ref()
                    .is_some_and(|(g, _)| *g == dl_gen)
                {
                    extra.recent_download = None;
                    refresh = true;
                }
            }
            Event::UserEvent(DesktopEvent::DispatchBrowser(cmd)) => {
                dispatch_to_browser(browser.as_ref(), &extra.browser_nonce, &cmd);
            }
            Event::UserEvent(DesktopEvent::BlockVerdict {
                title,
                detail,
                is_alert,
            }) => {
                extra.block_verdict = Some((title, detail, is_alert));
                refresh = true;
            }
            Event::UserEvent(DesktopEvent::UpdateAvailable(info)) => {
                extra.update_info = Some(info);
                extra.update_installing = false;
                extra.update_error.clear();
                refresh = true;
            }
            Event::UserEvent(DesktopEvent::UpdateInstallResult(res)) => {
                extra.update_installing = false;
                match res {
                    Ok(()) => {
                        save_geometry(&window, &mut options.config, &store);
                        *flow = ControlFlow::Exit;
                    }
                    Err(err) => {
                        extra.update_error = err;
                        if let Some(info) = extra.update_info.as_ref() {
                            let _ = open::that_detached(&info.html_url);
                        }
                        refresh = true;
                    }
                }
            }
            Event::UserEvent(DesktopEvent::Js(js_event)) if !lock.is_locked() => {
                handle_desktop_js_event(
                    js_event,
                    &options,
                    browser.as_ref(),
                    &mut extra,
                    &mut settings,
                    proxy.clone(),
                );
                refresh = true;
            }
            _ => (),
        }

        if lock.is_locked() {
            extra.allowed_chat = None;
            extra.selected_chat = None;
            extra.downloads = false;
            extra.panel = None;
            extra.receipt = None;
        }
        if lock.is_locked()
            && let Some(view) = browser.take()
        {
            if pending.is_none() && !options.is_demo {
                pending = view.url().ok().filter(|url| instagram_url(url));
            }
            refresh = true;
        }
        if !lock.is_locked() && !settings && (refresh || browser.is_some() && pending.is_some()) {
            let navigation = pending.take();
            if let Some(view) = browser.as_ref() {
                if let Some(url) = navigation
                    && let Err(err) = view.load_url(&url)
                {
                    error = err.to_string();
                }
            } else {
                let nonce = generate_session_nonce();
                match build_browser(
                    &window,
                    &options,
                    proxy.clone(),
                    navigation.as_deref(),
                    extra.allowed_chat.as_deref(),
                    extra.receipt.take().as_ref(),
                    &nonce,
                ) {
                    Ok(view) => {
                        extra.browser_nonce = nonce;
                        browser = Some(view);
                    }
                    Err(err) => {
                        error = err.to_string();
                        settings = true;
                    }
                }
            }
        }
        if refresh {
            let panel =
                lock.is_locked() || settings || browser.is_none() || extra.update_info.is_some();
            let (toolbar, content) = view_bounds(&window, panel);
            if let Some(view) = &browser {
                report(view.set_visible(!panel));
                report(view.set_bounds(content));
            }
            report(shell.set_bounds(toolbar));
            if ready {
                render_shell(&shell, &options, &lock, panel, &extra, &error);
            }
        }
    });

    options.vault.checkpoint()?;
    anyhow::ensure!(result == 0, "desktop event loop exited with code {result}");
    Ok(())
}

fn apply_action(
    action: Action,
    config: &mut AppConfig,
    store: &ConfigStore,
    lock: &mut AppLockState,
    settings: &mut bool,
    pending: &mut Option<String>,
    browser: &mut Option<WebView>,
    extra: &mut DesktopFeatures,
) -> anyhow::Result<()> {
    if lock.is_locked() {
        if let Action::Unlock { secret } = action {
            match lock.try_unlock(&zeroize::Zeroizing::new(secret)) {
                UnlockOutcome::Unlocked => (),
                UnlockOutcome::LockedOut { remaining } => {
                    bail!("Aguarde {} s.", remaining.as_secs() + 1)
                }
                UnlockOutcome::WrongSecret { .. } => bail!(
                    "{}",
                    crate::core::i18n::tr(
                        config.language,
                        "Credencial incorreta.",
                        "Incorrect credential.",
                    )
                ),
            }
        }
        return Ok(());
    }

    match action {
        Action::Home | Action::Explore | Action::Reels | Action::Direct => {
            let route = match action {
                Action::Explore => "explore/",
                Action::Reels => "reels/",
                Action::Direct => "direct/inbox/",
                _ => "",
            };
            *pending = Some(format!("{HOME}{route}"));
            extra.panel = None;
            *settings = false;
        }
        Action::Back => {
            if let Some(view) = browser {
                view.evaluate_script("history.back()")?;
            }
        }
        Action::Reload => {
            if let Some(view) = browser {
                view.reload()?;
            }
        }
        Action::Settings => {
            extra.panel = None;
            extra.downloads = false;
            extra.selected_chat = browser
                .as_ref()
                .and_then(|view| view.url().ok())
                .as_deref()
                .and_then(features::thread_id);
            *settings = true;
        }
        Action::Done => {
            if extra
                .selected_chat
                .as_ref()
                .is_some_and(|id| config.is_chat_locked(id) || config.is_chat_hidden(id))
                && extra.selected_chat != extra.allowed_chat
            {
                *pending = Some(format!("{HOME}direct/inbox/"));
            }
            extra.downloads = false;
            extra.panel = None;
            extra.selected_chat = None;
            *settings = false;
        }
        Action::Downloads => {
            extra.panel = None;
            extra.downloads = true;
            *settings = true;
        }
        Action::DownloadsFolder => {
            std::fs::create_dir_all(&config.download_dir)?;
            open::that_detached(&config.download_dir)?;
        }
        Action::SaveMedia
        | Action::ConvertAudio
        | Action::MuxAudio
        | Action::CancelMedia { .. }
        | Action::SetLanguage { .. }
        | Action::InstallUpdate
        | Action::DismissUpdate => (),
        Action::SaveChatSecret {
            current,
            secret,
            confirm,
        } => {
            let mut next = config.clone();
            let mut next_lock = lock.clone();
            if lock.is_enabled() || lock.chat_lock_verifier().is_some() {
                check_chat_attempt(extra)?;
                anyhow::ensure!(
                    next_lock.try_unlock_chat("", &Zeroizing::new(current))?,
                    crate::core::i18n::tr(
                        config.language,
                        "Credencial incorreta.",
                        "Incorrect credential.",
                    )
                );
                next_lock.relock_chat(None);
            }
            next_lock.setup_chat_lock(
                &mut next,
                LockMethod::Password,
                &Zeroizing::new(secret),
                &Zeroizing::new(confirm),
            )?;
            store.save(&next)?;
            *config = next;
            *lock = next_lock;
            if extra.allowed_chat.take().is_some() {
                browser.take();
            }
        }
        Action::OpenPanel { panel } => {
            extra.downloads = false;
            extra.panel = Some(panel);
            *settings = true;
        }
        Action::OpenProfile { username } => {
            *pending = Some(
                features::profile_url(&username).context(crate::core::i18n::tr(
                    config.language,
                    "Nome de usuário inválido.",
                    "Invalid username.",
                ))?,
            );
            extra.panel = None;
            *settings = false;
        }
        Action::Stories
        | Action::IgSearch
        | Action::IgNotifications
        | Action::ViewerProfile
        | Action::Forward
        | Action::MarkRead
        | Action::ImportFollowers
        | Action::ExportPreferences { .. }
        | Action::ImportPreferences { .. } => (),
        Action::SavePrivacy { options } => {
            let mut next = config.clone();
            features::apply_privacy(&mut next, &options);
            store.save(&next)?;
            *config = next;
            *pending = browser
                .take()
                .and_then(|view| view.url().ok())
                .filter(|url| instagram_url(url));
            *settings = false;
        }
        Action::Chat {
            chat,
            operation,
            secret,
        } => {
            let id = features::thread_id(&chat)
                .or_else(|| features::valid_chat(&chat).then_some(chat))
                .context(crate::core::i18n::tr(
                    config.language,
                    "Informe o link ou ID de uma conversa do Direct.",
                    "Provide the link or ID of a Direct conversation.",
                ))?;
            let was_protected = config.is_chat_locked(&id) || config.is_chat_hidden(&id);
            anyhow::ensure!(
                lock.is_enabled() || lock.chat_lock_verifier().is_some(),
                crate::core::i18n::tr(
                    config.language,
                    "Configure um PIN ou senha no App Lock para proteger conversas.",
                    "Set up a PIN or password in App Lock to protect chats.",
                )
            );
            if was_protected || matches!(operation, ChatOperation::Open | ChatOperation::Unprotect)
            {
                check_chat_attempt(extra)?;
                anyhow::ensure!(
                    lock.try_unlock_chat(&id, &Zeroizing::new(secret))?,
                    crate::core::i18n::tr(
                        config.language,
                        "Credencial incorreta.",
                        "Incorrect credential.",
                    )
                );
                lock.relock_chat(Some(&id));
            }
            if matches!(operation, ChatOperation::Open) {
                extra.allowed_chat = Some(id.clone());
                *pending = Some(format!("{HOME}direct/t/{id}/"));
            } else {
                let mut next = config.clone();
                next.hidden_chats.retain(|chat| chat != &id);
                next.locked_chats.retain(|chat| chat != &id);
                match operation {
                    ChatOperation::Hide => next.hidden_chats.push(id.clone()),
                    ChatOperation::Lock => next.locked_chats.push(id.clone()),
                    ChatOperation::Open | ChatOperation::Unprotect => (),
                }
                store.save(&next)?;
                *config = next;
                extra.allowed_chat = None;
                *pending = Some(format!("{HOME}direct/inbox/"));
            }
            browser.take();
            extra.selected_chat = None;
            *settings = false;
        }
        Action::Lock => {
            if extra.allowed_chat.take().is_some() {
                browser.take();
            }
            if !lock.lock_now() {
                *settings = true;
            }
        }
        Action::Unlock { .. } => (),
        Action::SaveLock {
            method,
            current,
            secret,
            confirm,
            minutes,
        } => {
            let current = zeroize::Zeroizing::new(current);
            let secret = zeroize::Zeroizing::new(secret);
            let confirm = zeroize::Zeroizing::new(confirm);
            let mut next_lock = lock.clone();
            let mut next = config.clone();
            if next_lock.is_enabled() {
                next_lock.change_lock(&mut next, &current, method, &secret, &confirm, minutes)?;
            } else {
                next_lock.setup_lock(&mut next, method, &secret, &confirm, minutes)?;
            }
            store.save(&next)?;
            *config = next;
            *lock = next_lock;
        }
        Action::DisableLock { current } => {
            anyhow::ensure!(
                lock.chat_lock_verifier().is_some()
                    || (config.locked_chats.is_empty() && config.hidden_chats.is_empty()),
                crate::core::i18n::tr(
                    config.language,
                    "Defina uma credencial por conversa ou remova a proteção das conversas antes de desativar o App Lock.",
                    "Set a per-chat credential or remove chat protection before disabling App Lock.",
                )
            );
            let mut next_lock = lock.clone();
            let mut next = config.clone();
            next_lock.disable_lock(&mut next, &zeroize::Zeroizing::new(current))?;
            store.save(&next)?;
            *config = next;
            *lock = next_lock;
        }
        Action::SwitchAccount { id } if id != config.active_account_id => {
            let mut next = config.clone();
            switch_account(&mut next, &id)?;
            store.save(&next)?;
            *config = next;
            extra.allowed_chat = None;
            browser.take();
            *settings = false;
        }
        Action::SwitchAccount { .. } => *settings = false,
        Action::AddAccount { name } => {
            let mut next = config.clone();
            let account = add_account(&mut next, name, Default::default())?;
            switch_account(&mut next, &account.id)?;
            store.save(&next)?;
            *config = next;
            extra.allowed_chat = None;
            browser.take();
            *settings = false;
        }
        Action::RemoveAccount { id } => {
            let mut next = config.clone();
            remove_account(&mut next, &id)?;
            store.save(&next)?;
            *config = next;
            extra.allowed_chat = None;
            browser.take();
            *settings = false;
        }
        Action::Logout
        | Action::ToggleTheme
        | Action::ToggleGhost
        | Action::OpenFile { .. }
        | Action::OpenFolder { .. }
        | Action::SyncFollowers
        | Action::CancelFollowersSync
        | Action::SyncTargetFollowers { .. }
        | Action::CancelTargetFollowersSync
        | Action::RemoveTrackedTarget { .. }
        | Action::StartUnfollow { .. }
        | Action::PauseUnfollow
        | Action::ResumeUnfollow
        | Action::StopUnfollow
        | Action::CheckBlockStatus { .. }
        | Action::SearchProfiles { .. } => (),
        Action::TraySettings {
            close_to_tray,
            start_minimized_to_tray,
        } => {
            let mut next = config.clone();
            next.close_to_tray = close_to_tray;
            next.start_minimized_to_tray = start_minimized_to_tray;
            store.save(&next)?;
            *config = next;
        }
    }
    Ok(())
}

fn build_shell(
    window: &Window,
    directory: &std::path::Path,
    proxy: EventLoopProxy<DesktopEvent>,
) -> wry::Result<WebView> {
    let mut context = wry::WebContext::new(Some(directory.to_path_buf()));
    let ready = proxy.clone();
    WebViewBuilder::new_with_web_context(&mut context)
        .with_url(SHELL_URL)
        .with_incognito(true)
        .with_devtools(false)
        .with_navigation_handler(|url| url == SHELL_URL)
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_custom_protocol("ifplus".into(), |_, _| {
            html_response(include_str!("desktop.html"), "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'")
        })
        .with_on_page_load_handler(move |event, url| {
            if matches!(event, wry::PageLoadEvent::Finished) && url == SHELL_URL {
                let _ = ready.send_event(DesktopEvent::Ready);
            }
        })
        .with_ipc_handler(move |request| {
            if request.uri().to_string() == SHELL_URL
                && request.body().len() <= 4096
                && let Ok(action) = serde_json::from_str(request.body())
            {
                let _ = proxy.send_event(DesktopEvent::Action(action));
            }
        })
        .with_bounds(view_bounds(window, true).0)
        .build_as_child(window)
}

fn build_browser(
    window: &Window,
    options: &LaunchOptions,
    proxy: EventLoopProxy<DesktopEvent>,
    initial: Option<&str>,
    allowed_chat: Option<&str>,
    _receipt: Option<&features::ReceiptGrant>,
    session_nonce: &str,
) -> anyhow::Result<WebView> {
    let (_, bounds) = view_bounds(window, false);
    let config = &options.config;
    let nonce = session_nonce.to_owned();
    let compiled = (!options.safe_mode).then(|| compile_all(config, &nonce));
    let mods_css_and_end = compiled.as_ref().map(|c| {
        let css_json = serde_json::to_string(&c.web_css).unwrap_or_else(|_| "\"\"".to_owned());
        format!(
            r#"(() => {{
  const injectCss = () => {{
    if (!document.head && !document.documentElement) return;
    let st = document.getElementById('instafast-theme-css');
    if (!st) {{
      st = document.createElement('style');
      st.id = 'instafast-theme-css';
      (document.head || document.documentElement).appendChild(st);
    }}
    st.textContent = {css_json};
  }};
  const runEnd = () => {{
    injectCss();
    {js_end}
  }};
  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', runEnd, {{ once: true }});
  }} else {{
    runEnd();
  }}
}})();"#,
            css_json = css_json,
            js_end = c.js_end
        )
    });

    if options.is_demo {
        let html = build_demo_html(config);
        #[cfg(windows)]
        let demo_url = "http://instafast.localhost/";
        #[cfg(target_os = "macos")]
        let demo_url = "instafast://localhost/";
        let directory = options.paths.state.join("demo-webview");
        let mut context = wry::WebContext::new(Some(directory));
        let demo_nonce = nonce.clone();
        let demo_proxy = proxy.clone();
        let mut demo_builder = WebViewBuilder::new_with_web_context(&mut context)
            .with_url(demo_url)
            .with_incognito(true)
            .with_navigation_handler(move |url| url == demo_url)
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_ipc_handler(move |message| {
                if let Some(raw) = message.body().strip_prefix("ifjs:")
                    && let Ok(env) = serde_json::from_str::<JsEnvelope>(raw)
                    && env.nonce == demo_nonce
                {
                    let _ = demo_proxy.send_event(DesktopEvent::Js(env.event));
                }
            })
            .with_custom_protocol("instafast".into(), move |_, _| {
                html_response(html.as_str(), "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; media-src data: blob:; form-action 'none'; base-uri 'none'")
            })
            .with_bounds(bounds);
        if let Some(c) = &compiled {
            demo_builder = demo_builder.with_initialization_script(c.js_start.clone());
        }
        if let Some(end_script) = mods_css_and_end {
            demo_builder = demo_builder.with_initialization_script(end_script);
        }
        return Ok(demo_builder.build_as_child(window)?);
    }

    let account = config.active_account().context(crate::core::i18n::tr(
        options.config.language,
        "Nenhum perfil de conta.",
        "No account profile.",
    ))?;
    let mut context = wry::WebContext::new(Some(native_profile_dir(&options.paths, &account.id)));
    let script = format!(
        r#"(() => {{
          const send = window.ipc.postMessage.bind(window.ipc);
          let last = 0;
          addEventListener('keydown', event => {{
            if (event.isTrusted && (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {{
              event.preventDefault();
              send('{nonce}:palette');
            }}
          }}, true);
          for (const name of ['pointerdown', 'keydown', 'wheel', 'pointermove']) {{
            addEventListener(name, event => {{
              if (event.isTrusted && Date.now() - last >= 1000) {{
                last = Date.now();
                send('{nonce}');
              }}
            }}, {{capture: true, passive: true}});
          }}
        }})();"#
    );
    let clean_links = config.clean_outbound_urls;
    let open_links = config.open_links_external;
    let renew = proxy.clone();
    let policy_events = proxy.clone();
    let allowed = allowed_chat.map(str::to_owned);
    let protected = config
        .hidden_chats
        .iter()
        .chain(&config.locked_chats)
        .cloned()
        .collect::<std::collections::HashSet<_>>();
    let chat_prefix = format!("{nonce}:chat:");
    let palette_request = format!("{nonce}:palette");
    let download_dir = config.download_dir.clone();
    let notifications = config.notifications_enabled;
    let notifier = options.vault.notifier().clone();
    let mut builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(initial.unwrap_or(HOME))
        .with_initialization_script(script)
        .with_ipc_handler(move |message| {
            if !instagram_url(&message.uri().to_string()) {
                return;
            }
            let body = message.body();
            if let Some(raw) = body.strip_prefix("ifjs:") {
                if let Ok(env) = serde_json::from_str::<JsEnvelope>(raw)
                    && env.nonce == nonce
                {
                    let _ = renew.send_event(DesktopEvent::Js(env.event));
                }
            } else if body == &nonce {
                let _ = renew.send_event(DesktopEvent::Activity);
            } else if body == &palette_request {
                let _ = renew.send_event(DesktopEvent::Action(Action::OpenPanel {
                    panel: AuxPanel::Palette,
                }));
            } else if let Some(id) = body.strip_prefix(&chat_prefix)
                && features::valid_chat(id)
            {
                let _ = renew.send_event(DesktopEvent::ProtectedChat(id.to_owned()));
            }
        })
        .with_navigation_handler(move |url| {
            if let Some(id) = features::thread_id(&url)
                && protected.contains(&id)
                && allowed.as_deref() != Some(id.as_str())
            {
                let _ = policy_events.send_event(DesktopEvent::ProtectedChat(id));
                return false;
            }
            if instagram_url(&url)
                || (url.starts_with("https://") && is_embedded_auth_or_challenge_url(&url))
                || url == "about:blank"
            {
                return true;
            }
            if open_links {
                open_external(&url, clean_links);
            }
            false
        })
        .with_new_window_req_handler(move |url, _| {
            if instagram_url(&url) {
                let _ = proxy.send_event(DesktopEvent::Instance(InstanceCommand::Open(url)));
            }
            NewWindowResponse::Deny
        })
        .with_download_started_handler(move |url, path| {
            if !instagram_url(&url) && !url.strip_prefix("blob:").is_some_and(instagram_url) {
                return false;
            }
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("download");
            let mut dialog = rfd::FileDialog::new().set_file_name(name);
            if std::fs::create_dir_all(&download_dir).is_ok() {
                dialog = dialog.set_directory(&download_dir);
            }
            let Some(destination) = dialog.save_file() else {
                return false;
            };
            if !destination.is_absolute() || destination.exists() {
                return false;
            }
            *path = destination;
            true
        })
        .with_download_completed_handler(move |_, _, succeeded| {
            if succeeded && notifications {
                notifier.notify_simple(
                    NotificationKind::DownloadComplete,
                    "InstaFast Plus",
                    "Download concluído",
                );
            }
        })
        .with_bounds(bounds);
    if let Some(c) = &compiled {
        builder = builder.with_initialization_script(c.js_start.clone());
    }
    if let Some(end_script) = mods_css_and_end {
        builder = builder.with_initialization_script(end_script);
    }
    if account.proxy.kind != ProxyKind::System
        && !account.proxy.host.trim().is_empty()
        && account.proxy.port > 0
    {
        let ep = wry::ProxyEndpoint {
            host: account.proxy.host.trim().to_owned(),
            port: account.proxy.port.to_string(),
        };
        let pcfg = match account.proxy.kind {
            ProxyKind::Socks5 => wry::ProxyConfig::Socks5(ep),
            _ => wry::ProxyConfig::Http(ep),
        };
        builder = builder.with_proxy_config(pcfg);
    }
    if let Some(ua) = &account.user_agent_override {
        builder = builder.with_user_agent(ua);
    }
    #[cfg(target_os = "macos")]
    {
        use wry::WebViewBuilderExtDarwin;
        let digest = ring::digest::digest(
            &ring::digest::SHA256,
            native_profile_dir(&options.paths, &account.id)
                .as_os_str()
                .as_encoded_bytes(),
        );
        let mut id = [0; 16];
        id.copy_from_slice(&digest.as_ref()[..16]);
        builder = builder.with_data_store_identifier(id);
    }

    builder
        .build_as_child(window)
        .context(crate::core::i18n::tr(
            options.config.language,
            "Não foi possível abrir o Instagram na WebView nativa.",
            "Could not open Instagram in the native WebView.",
        ))
}

fn grant_read_receipt(
    options: &LaunchOptions,
    browser: &mut Option<WebView>,
    extra: &mut DesktopFeatures,
    pending: &mut Option<String>,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        !options.safe_mode
            && !options.is_demo
            && options.config.ghost_direct
            && options.config.manual_mark_read,
        crate::core::i18n::tr(
            options.config.language,
            "Ative a confirmação manual de leitura no Modo Fantasma do Direct.",
            "Enable manual read confirmation in Direct Ghost Mode.",
        )
    );
    let page = browser
        .as_ref()
        .context(crate::core::i18n::tr(
            options.config.language,
            "Abra uma conversa no Direct.",
            "Open a Direct conversation.",
        ))?
        .url()?;
    let thread = features::thread_id(&page).context(crate::core::i18n::tr(
        options.config.language,
        "Abra uma conversa no Direct.",
        "Open a Direct conversation.",
    ))?;
    anyhow::ensure!(
        !(options.config.is_chat_locked(&thread) || options.config.is_chat_hidden(&thread))
            || extra.allowed_chat.as_deref() == Some(thread.as_str()),
        crate::core::i18n::tr(
            options.config.language,
            "Desbloqueie a conversa primeiro.",
            "Unlock the chat first.",
        )
    );
    extra.receipt = Some(features::ReceiptGrant {
        thread: thread.clone(),
        expires_ms: u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis())?
            .saturating_add(12_000),
    });
    *pending = Some(format!("{HOME}direct/t/{thread}/"));
    browser.take();
    Ok(())
}

fn import_followers(options: &LaunchOptions) -> anyhow::Result<()> {
    let Some(followers_files) = rfd::FileDialog::new()
        .set_title(crate::core::i18n::tr(
            options.config.language,
            "Selecionar todos os arquivos de seguidores",
            "Select all follower files",
        ))
        .add_filter("JSON", &["json"])
        .pick_files()
    else {
        return Ok(());
    };
    let Some(following_file) = rfd::FileDialog::new()
        .set_title(crate::core::i18n::tr(
            options.config.language,
            "Selecionar arquivo de contas seguidas",
            "Select following file",
        ))
        .add_filter("JSON", &["json"])
        .pick_file()
    else {
        return Ok(());
    };
    anyhow::ensure!(
        !followers_files.is_empty() && followers_files.len() <= 20,
        crate::core::i18n::tr(
            options.config.language,
            "Selecione de 1 a 20 arquivos.",
            "Select from 1 to 20 files.",
        )
    );
    let mut followers = Vec::new();
    for file in followers_files {
        followers.extend(features::read_followers_file(
            &file,
            false,
            options.config.language,
        )?);
        anyhow::ensure!(followers.len() <= 200_000, "A lista excede 200 mil contas.");
    }
    let following = features::read_followers_file(&following_file, true, options.config.language)?;
    anyhow::ensure!(following.len() <= 200_000, "A lista excede 200 mil contas.");
    options.vault.sync_follower_usernames(
        &options.config.active_account_id,
        &followers,
        &following,
    )?;
    Ok(())
}

fn export_preferences(config: &AppConfig, secret: &str, confirm: &str) -> anyhow::Result<()> {
    use crate::core::backup::{self, BackupExportOptions};

    anyhow::ensure!(
        secret.chars().count() >= 8 && secret == confirm,
        crate::core::i18n::tr(
            config.language,
            "Use uma senha de backup com pelo menos 8 caracteres e confirme-a.",
            "Use a backup password of at least 8 characters and confirm it.",
        )
    );
    let Some(path) = rfd::FileDialog::new()
        .add_filter("InstaFast Backup", &["ifbackup"])
        .set_file_name("instafast-preferencias.ifbackup")
        .save_file()
    else {
        return Ok(());
    };
    anyhow::ensure!(
        !path.exists(),
        crate::core::i18n::tr(
            config.language,
            "Escolha um novo arquivo de backup.",
            "Choose a new backup file.",
        )
    );
    let temp = tempfile::tempdir_in(path.parent().context(crate::core::i18n::tr(
        config.language,
        "Diretório de backup inválido.",
        "Invalid backup directory.",
    ))?)?;
    let mut export_options = BackupExportOptions::new(secret, false, None);
    let mut filtered = AppConfig::default();
    apply_imported_preferences(&mut filtered, config);
    let generated = temp.path().join("preferences.ifbackup");
    let result = backup::export_backup(&generated, &filtered, "{}", &export_options);
    zeroize::Zeroize::zeroize(&mut export_options.passphrase);
    result?;
    tempfile::TempPath::try_from_path(generated)?.persist_noclobber(path)?;
    Ok(())
}

fn import_preferences(
    config: &mut AppConfig,
    store: &ConfigStore,
    secret: &str,
) -> anyhow::Result<bool> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("InstaFast Backup", &["ifbackup"])
        .pick_file()
    else {
        return Ok(false);
    };
    let imports = crate::core::backup::import_backup(&path, secret, None)?;
    let mut next = config.clone();
    apply_imported_preferences(&mut next, &imports.config);
    store.save(&next)?;
    *config = next;
    Ok(true)
}

fn apply_imported_preferences(config: &mut AppConfig, source: &AppConfig) {
    let flags = features::privacy_options(source)
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
    features::apply_privacy(config, &flags);
    config.language = source.language;
    config.notifications_enabled = source.notifications_enabled;
    config.clean_outbound_urls = source.clean_outbound_urls;
    config.open_links_external = source.open_links_external;
    config.close_to_tray = source.close_to_tray;
    config.start_minimized_to_tray = source.start_minimized_to_tray;
}

fn check_chat_attempt(extra: &mut DesktopFeatures) -> anyhow::Result<()> {
    anyhow::ensure!(
        !extra
            .last_chat_attempt
            .is_some_and(|instant| instant.elapsed() < Duration::from_secs(2)),
        "Aguarde antes de tentar novamente."
    );
    extra.last_chat_attempt = Some(Instant::now());
    Ok(())
}

fn cancel_media(options: &LaunchOptions, id: i64) -> anyhow::Result<()> {
    let job = options
        .vault
        .downloads()
        .get_download(id)?
        .context(crate::core::i18n::tr(
            options.config.language,
            "Download não encontrado.",
            "Download not found.",
        ))?;
    anyhow::ensure!(
        job.account_id == options.config.active_account_id,
        crate::core::i18n::tr(
            options.config.language,
            "Download não encontrado.",
            "Download not found.",
        )
    );
    options.vault.cancel_download(id);
    Ok(())
}

fn queue_media_probe(
    options: &LaunchOptions,
    browser: Option<&WebView>,
    proxy: EventLoopProxy<DesktopEvent>,
) -> anyhow::Result<()> {
    let view = browser.context(crate::core::i18n::tr(
        options.config.language,
        "Abra um post, Reel ou Story para salvar a mídia exibida.",
        "Open a post, Reel or Story to save the displayed media.",
    ))?;
    let page = view.url()?;
    anyhow::ensure!(
        !options.is_demo && features::is_post_route(&page),
        crate::core::i18n::tr(
            options.config.language,
            "Abra um post, Reel ou Story para salvar a mídia exibida.",
            "Open a post, Reel or Story to save the displayed media.",
        )
    );
    let account = options.config.active_account_id.clone();
    view.evaluate_script_with_callback(features::MEDIA_SCRIPT, move |data| {
        if data.len() <= 85_000 {
            let _ = proxy.send_event(DesktopEvent::MediaFound {
                account: account.clone(),
                page: page.clone(),
                data,
            });
        }
    })?;
    Ok(())
}

fn queue_displayed_media(options: &LaunchOptions, page: &str, data: &str) -> anyhow::Result<()> {
    let mut items: Vec<features::DisplayedMedia> = serde_json::from_str(data)?;
    items.truncate(10);
    items.retain(|item| crate::vault::downloads::is_displayed_media_url(&item.url));
    anyhow::ensure!(
        !items.is_empty(),
        crate::core::i18n::tr(
            options.config.language,
            "Nenhuma mídia disponível neste conteúdo.",
            "No media available in this content.",
        )
    );
    let confirm = rfd::MessageDialog::new()
        .set_title("InstaFast Plus")
        .set_description(crate::core::i18n::tr(
            options.config.language,
            &format!("Salvar {} item(ns) da mídia exibida?", items.len()),
            &format!("Save {} displayed media item(s)?", items.len()),
        ))
        .set_buttons(rfd::MessageButtons::OkCancel)
        .show();
    if confirm == rfd::MessageDialogResult::Ok {
        for item in items {
            let story = features::is_story_route(page);
            let audio = item.audio_url.as_deref().filter(|url| {
                story
                    && item.video
                    && options.config.download_stories_with_music
                    && crate::vault::downloads::is_displayed_media_url(url)
            });
            let kind = if audio.is_some() {
                DownloadMediaType::StoryMusic
            } else if story {
                DownloadMediaType::Story
            } else if item.video {
                DownloadMediaType::FeedVideo
            } else {
                DownloadMediaType::FeedPhoto
            };
            options.vault.downloads().enqueue_displayed_media(
                &options.config.active_account_id,
                kind,
                &item.url,
                audio,
            )?;
        }
    }
    Ok(())
}

fn process_local_media(
    options: &LaunchOptions,
    mux: bool,
    proxy: EventLoopProxy<DesktopEvent>,
) -> anyhow::Result<()> {
    use crate::vault::ffmpeg::{self, AudioFormat};

    let ffmpeg_bin =
        ffmpeg::resolve_ffmpeg(Some(&options.paths.state)).context(crate::core::i18n::tr(
            options.config.language,
            "Instale o FFmpeg ou defina INSTAFAST_FFMPEG para processar mídia.",
            "Install FFmpeg or set INSTAFAST_FFMPEG to process media.",
        ))?;
    let Some(input) = rfd::FileDialog::new()
        .set_title(if mux {
            crate::core::i18n::tr(options.config.language, "Escolher vídeo", "Choose video")
        } else {
            crate::core::i18n::tr(options.config.language, "Escolher mídia", "Choose media")
        })
        .add_filter(
            crate::core::i18n::tr(options.config.language, "Mídia", "Media"),
            &["mp4", "mov", "webm", "mkv", "mp3", "m4a", "wav", "ogg"],
        )
        .pick_file()
    else {
        return Ok(());
    };
    let audio = if mux {
        let Some(audio) = rfd::FileDialog::new()
            .set_title(crate::core::i18n::tr(
                options.config.language,
                "Escolher áudio",
                "Choose audio",
            ))
            .add_filter(
                crate::core::i18n::tr(options.config.language, "Áudio", "Audio"),
                &["mp3", "m4a", "wav", "ogg", "aac", "opus"],
            )
            .pick_file()
        else {
            return Ok(());
        };
        Some(audio)
    } else {
        None
    };
    let extension = if mux { "mp4" } else { "mp3" };
    let Some(output) = rfd::FileDialog::new()
        .set_title(crate::core::i18n::tr(
            options.config.language,
            "Salvar mídia",
            "Save media",
        ))
        .add_filter(
            crate::core::i18n::tr(options.config.language, "Arquivo de mídia", "Media file"),
            &[extension],
        )
        .set_file_name(format!("instafast.{extension}"))
        .save_file()
    else {
        return Ok(());
    };
    anyhow::ensure!(
        output.is_absolute() && !output.exists(),
        crate::core::i18n::tr(
            options.config.language,
            "Escolha um novo arquivo de saída.",
            "Choose a new output file.",
        )
    );
    // `Language` is `Copy`; hoist it out of `options` so the spawned future owns
    // everything it touches (`Runtime::spawn` requires `F: Send + 'static`, so
    // the `&LaunchOptions` borrow cannot escape into the async block).
    let lang = options.config.language;
    options.tokio_rt.spawn(async move {
        let result = async {
            let parent = output.parent().context(crate::core::i18n::tr(
                lang,
                "Diretório de saída inválido.",
                "Invalid output directory.",
            ))?;
            let temp = tempfile::tempdir_in(parent)?;
            let generated = temp.path().join(format!("media.{extension}"));
            if let Some(audio) = audio {
                ffmpeg::mux_story_video_audio(&ffmpeg_bin, &input, &audio, &generated).await?;
            } else {
                ffmpeg::convert_audio(&ffmpeg_bin, &input, &generated, AudioFormat::Mp3).await?;
            }
            tempfile::TempPath::try_from_path(generated)?.persist_noclobber(output)?;
            Ok::<(), anyhow::Error>(())
        }
        .await;
        let _ = proxy.send_event(DesktopEvent::MediaProcessed(
            result.map_err(|err| err.to_string()),
        ));
    });
    Ok(())
}

fn native_profile_dir(paths: &AppPaths, account_id: &str) -> std::path::PathBuf {
    paths.account_state_root(account_id).join("desktop-webview")
}

fn html_response(html: &str, csp: &'static str) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .header(header::CONTENT_SECURITY_POLICY, csp)
        .body(Cow::Owned(html.as_bytes().to_vec()))
        .expect("static response headers")
}

fn instagram_url(raw: &str) -> bool {
    url::Url::parse(raw).is_ok_and(|url| {
        url.scheme() == "https"
            && url.port().is_none()
            && url.username().is_empty()
            && url.password().is_none()
            && is_instagram_internal_url(raw)
    })
}

fn open_external(url: &str, clean_links: bool) {
    let url = if clean_links {
        clean_url(url)
    } else {
        url.to_owned()
    };
    if is_safe_external_url(&url)
        && let Err(err) = open::that_detached(url)
    {
        log::warn!("external link: {err}");
    }
}

fn build_tray(proxy: EventLoopProxy<DesktopEvent>) -> anyhow::Result<TrayIcon> {
    let menu = Menu::new();
    let show = MenuItem::new("InstaFast Plus", true, None);
    let lock = MenuItem::new("Ocultar / Hide", true, None);
    let quit = MenuItem::new("Sair / Quit", true, None);
    menu.append_items(&[&show, &lock, &quit])?;
    let show = show.id().clone();
    let lock = lock.id().clone();
    let quit = quit.id().clone();
    TrayIcon::builder()
        .with_menu(Box::new(menu))
        .with_tooltip("InstaFast Plus")
        .with_icon({
            let image = image::load_from_memory(include_bytes!("../../assets/icon-512.png"))?
                .thumbnail(32, 32)
                .into_rgba8();
            let (width, height) = image.dimensions();
            tray_icon::Icon::from_rgba(image.into_raw(), width, height)?
        })
        .build()
        .map(|tray| {
            MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
                let command = if event.id == show {
                    InstanceCommand::Show
                } else if event.id == lock {
                    InstanceCommand::Panic
                } else if event.id == quit {
                    InstanceCommand::Quit
                } else {
                    return;
                };
                let _ = proxy.send_event(DesktopEvent::Instance(command));
            })));
            tray
        })
        .map_err(Into::into)
}

fn view_bounds(window: &Window, _panel: bool) -> (Rect, Rect) {
    let size = window.inner_size().to_logical::<f64>(window.scale_factor());
    (
        Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(size.width.max(1.0), size.height.max(1.0)).into(),
        },
        Rect {
            position: LogicalPosition::new(RAIL_WIDTH, TOOLBAR_HEIGHT).into(),
            size: LogicalSize::new(
                (size.width - RAIL_WIDTH).max(1.0),
                (size.height - TOOLBAR_HEIGHT).max(1.0),
            )
            .into(),
        },
    )
}

fn dispatch_to_browser(browser: Option<&WebView>, nonce: &str, cmd: &RustCommand) {
    let Some(view) = browser else { return };
    if nonce.is_empty() {
        return;
    }
    let Ok(cmd_json) = serde_json::to_string(cmd) else {
        return;
    };
    let Ok(nonce_json) = serde_json::to_string(nonce) else {
        return;
    };
    let js = format!(
        "if (typeof window.__instafastDispatch === 'function') {{ window.__instafastDispatch({nonce_json}, {cmd_json}); }}"
    );
    report(view.evaluate_script(&js));
}

fn dispatch_browser_config(browser: Option<&WebView>, nonce: &str, config: &AppConfig) {
    dispatch_to_browser(
        browser,
        nonce,
        &RustCommand::UpdateConfig {
            config: Box::new(config.clone()),
        },
    );
    if let Some(view) = browser {
        let css = crate::mods::themes::web_css(config);
        if let Ok(css_json) = serde_json::to_string(&css) {
            let js = format!(
                "(() => {{ let st = document.getElementById('instafast-theme-css'); if (st) st.textContent = {css_json}; }})();"
            );
            report(view.evaluate_script(&js));
        }
    }
}

fn hydrate_anti_delete_to_browser(
    vault: &crate::vault::VaultService,
    browser: Option<&WebView>,
    nonce: &str,
    account_id: &str,
) {
    let filter = AntiDeleteFilter {
        account_id: Some(account_id.to_owned()),
        thread_id: None,
        search: None,
        limit: 200,
        offset: 0,
    };
    if let Ok(rows) = vault.list_deleted_messages(&filter) {
        let items: Vec<serde_json::Value> = rows
            .into_iter()
            .map(|m| {
                let (clean_url, media_type) = match m.media_url {
                    Some(raw) => {
                        let lower = raw.to_ascii_lowercase();
                        let is_vid = lower.contains("#if-video")
                            || lower.contains(".mp4")
                            || lower.contains(".webm")
                            || lower.contains(".mov")
                            || lower.contains("/o1/v/")
                            || lower.contains("/v/t50")
                            || lower.contains("/v/t42")
                            || lower.contains("video_mp4");
                        let stripped = raw.strip_suffix("#if-video").unwrap_or(&raw).to_owned();
                        (Some(stripped), Some(if is_vid { "video" } else { "image" }))
                    }
                    None => (None, None),
                };
                serde_json::json!({
                    "thread_id": m.thread_id,
                    "message_id": m.message_id,
                    "sender": m.sender,
                    "text": m.content,
                    "media_url": clean_url,
                    "media_type": media_type,
                    "sent_at": m.original_timestamp,
                    "deleted_at": m.deleted_at,
                })
            })
            .collect();
        dispatch_to_browser(browser, nonce, &RustCommand::HydrateAntiDelete { items });
    }
}

fn handle_desktop_js_event(
    event: JsEvent,
    options: &LaunchOptions,
    browser: Option<&WebView>,
    extra: &mut DesktopFeatures,
    settings: &mut bool,
    proxy: EventLoopProxy<DesktopEvent>,
) {
    let account_id = options.config.active_account_id.clone();
    let active_proxy = options
        .config
        .active_account()
        .map(|a| a.proxy.clone())
        .filter(|p| p.kind != ProxyKind::System);

    match event {
        JsEvent::DownloadMedia {
            url,
            media_type,
            filename_hint,
            audio_url,
            username,
            max_resolution,
        } => {
            let req = DownloadRequest {
                account_id,
                media_type: DownloadMediaType::from_str_lossy(&media_type),
                source_url: url,
                audio_url,
                username,
                filename_hint,
                max_resolution: max_resolution || options.config.download_max_resolution,
                custom_dir: Some(options.config.download_dir.clone()),
                proxy: active_proxy,
                ..Default::default()
            };
            if let Err(err) = options.vault.enqueue_download(req) {
                extra.toast = format!(
                    "{}: {err}",
                    crate::core::i18n::tr(
                        options.config.language,
                        "Erro ao baixar mídia",
                        "Failed to download media"
                    )
                );
            } else {
                extra.toast = crate::core::i18n::tr(
                    options.config.language,
                    "Download iniciado...",
                    "Download started...",
                )
                .to_owned();
            }
        }
        JsEvent::AntiDeleteCapture {
            thread_id,
            message_id,
            sender,
            text,
            media_url,
            media_type,
            deleted_at,
        } => {
            let stored_url = media_url.map(|u| {
                if media_type.as_deref() == Some("video") && !u.contains("#if-video") {
                    format!("{u}#if-video")
                } else {
                    u
                }
            });
            let now_ts = chrono::Utc::now().timestamp();
            if deleted_at > 0 {
                let marked = options
                    .vault
                    .mark_message_deleted(&account_id, &message_id, Some(&thread_id), deleted_at)
                    .ok()
                    .flatten();
                if marked.is_none() {
                    let _ = options
                        .vault
                        .record_deleted_message(&RecordDeletedMessageInput {
                            account_id: account_id.clone(),
                            thread_id,
                            message_id,
                            sender,
                            content: text,
                            media_url: stored_url,
                            deleted_at,
                        });
                }
                hydrate_anti_delete_to_browser(
                    &options.vault,
                    browser,
                    &extra.browser_nonce,
                    &account_id,
                );
            } else {
                let _ = options
                    .vault
                    .record_direct_message(&RecordDirectMessageInput {
                        account_id,
                        thread_id,
                        message_id,
                        sender,
                        content: text.unwrap_or_default(),
                        media_url: stored_url,
                        timestamp: now_ts,
                    });
            }
        }
        JsEvent::AntiViewOnceCapture {
            thread_id,
            message_id,
            sender,
            media_url,
            media_type,
            view_mode,
            thread_aliases,
            ..
        } => {
            let input = RecordViewOnceInput {
                account_id,
                capture_id: message_id,
                thread_id,
                sender,
                media_type,
                source_url: media_url,
                local_path: String::new(),
                caption: String::new(),
                captured_at: chrono::Utc::now().timestamp(),
            };
            let _ = options.vault.record_view_once_capture_ext(
                &input,
                view_mode.as_deref(),
                &thread_aliases,
            );
        }
        JsEvent::TranslateRequest {
            request_id,
            context,
            text,
            target_lang,
        } => {
            let vault = options.vault.clone();
            let lang = if target_lang.trim().is_empty() {
                options.config.translate_target_lang.clone()
            } else {
                target_lang
            };
            let req = TranslationRequest {
                request_id: request_id.clone(),
                text,
                source_lang: None,
                target_lang: lang,
                context: TranslationContext::from_str_lossy(&context),
            };
            let p = proxy.clone();
            options.tokio_rt.spawn(async move {
                let res = vault.translate(&req).await;
                let cmd = RustCommand::TranslationResult {
                    request_id,
                    translated_text: res.translated_text,
                    detected_lang: None,
                    error: res.error,
                };
                let _ = p.send_event(DesktopEvent::DispatchBrowser(cmd));
            });
        }
        JsEvent::OpenExternalUrl { url } => {
            open_external(&url, options.config.clean_outbound_urls);
        }
        JsEvent::CopyText { text, .. } => {
            let _ = copy_text_to_clipboard(&text);
            extra.toast = crate::core::i18n::tr(
                options.config.language,
                "Copiado para a área de transferência.",
                "Copied to clipboard.",
            )
            .to_owned();
        }
        JsEvent::RequestChatUnlock { thread_id, .. } => {
            extra.selected_chat = Some(thread_id);
            extra.downloads = false;
            extra.panel = None;
            *settings = true;
        }
        JsEvent::FollowersSync {
            followers,
            following,
            follower_entries,
            following_entries,
            complete,
            ..
        } => {
            if !complete {
                extra.followers_sync_status = "Sincronização incompleta.".to_owned();
                return;
            }
            let f_entries: Vec<SyncUserEntry> = if !follower_entries.is_empty() {
                follower_entries
            } else {
                followers
                    .into_iter()
                    .map(|u| SyncUserEntry {
                        username: u,
                        user_id: None,
                    })
                    .collect()
            };
            let g_entries: Vec<SyncUserEntry> = if !following_entries.is_empty() {
                following_entries
            } else {
                following
                    .into_iter()
                    .map(|u| SyncUserEntry {
                        username: u,
                        user_id: None,
                    })
                    .collect()
            };
            if let Ok(res) =
                options
                    .vault
                    .record_snapshot_with_ids(&account_id, &f_entries, &g_entries)
            {
                extra.followers_sync_status = format!(
                    "Sincronizado: {} seguidores · {} seguindo · {} novos unfollows",
                    f_entries.len(),
                    g_entries.len(),
                    res.unfollowed_me.len()
                );
            }
        }
        JsEvent::FollowersSyncProgress { message, .. } => {
            extra.followers_sync_status = message;
        }
        JsEvent::TargetFollowersSync {
            target_username,
            target_user_id,
            followers,
            following,
        } => {
            let f_len = followers.len();
            let g_len = following.len();
            match options.vault.record_target_snapshot(
                &account_id,
                &target_username,
                target_user_id.as_deref(),
                &followers,
                &following,
            ) {
                Ok(diff) => {
                    extra.target_sync_status = if diff.is_baseline {
                        format!(
                            "@{target_username}: {} ({f_len} / {g_len})",
                            crate::core::i18n::tr(
                                options.config.language,
                                "Baseline salva",
                                "Baseline saved",
                            )
                        )
                    } else {
                        format!(
                            "@{target_username}: {f_len}/{g_len} · -{} / +{} / -{}",
                            diff.unfollowed_target.len(),
                            diff.new_followers.len(),
                            diff.target_unfollowed.len()
                        )
                    };
                }
                Err(err) => {
                    extra.target_sync_status = format!("@{target_username}: {err}");
                }
            }
        }
        JsEvent::TargetFollowersSyncProgress {
            target_username,
            message,
            ..
        } => {
            extra.target_sync_status = if target_username.is_empty() {
                message
            } else {
                format!("@{target_username}: {message}")
            };
        }
        JsEvent::UnfollowResult {
            username,
            user_id,
            outcome,
            error,
            ..
        } => {
            let eff = if outcome.trim().is_empty() {
                "error"
            } else {
                outcome.trim()
            };
            let _ = options.vault.record_unfollow_outcome(
                &account_id,
                &username,
                user_id.as_deref(),
                eff,
                error.as_deref(),
            );
        }
        JsEvent::UnfollowProgress {
            message, running, ..
        } => {
            extra.unfollow_running = running;
            extra.unfollow_status = message;
        }
        JsEvent::ViewerProfileUpdate { .. } => {
            hydrate_anti_delete_to_browser(
                &options.vault,
                browser,
                &extra.browser_nonce,
                &account_id,
            );
        }
        JsEvent::IgProfileSearchResult {
            profiles, error, ..
        } => {
            extra.profile_search_results = profiles;
            extra.profile_search_error = error;
        }
        JsEvent::BlockStatusCheckResult {
            username,
            auth_found,
            auth_status,
            has_blocked_viewer,
            blocked_by_viewer,
            is_private,
            full_name,
            followers_count,
            posts_count,
            auth_error,
            ..
        } => {
            let auth_probe = AuthProfileProbe {
                username: username.clone(),
                found: auth_found,
                status: auth_status,
                has_blocked_viewer,
                blocked_by_viewer,
                is_private,
                full_name,
                followers_count,
                posts_count,
                error: auth_error,
            };
            let lang = options.config.language;
            if auth_probe.found {
                let (title, detail, is_alert) =
                    evaluate_block_verdict(&auth_probe, &PublicProfileProbe::Skipped, lang);
                extra.block_verdict = Some((title, detail, is_alert));
            } else {
                let p = proxy.clone();
                options.tokio_rt.spawn(async move {
                    let pub_probe =
                        check_public_instagram_profile(&username, active_proxy.as_ref(), lang)
                            .await;
                    let (title, detail, is_alert) =
                        evaluate_block_verdict(&auth_probe, &pub_probe, lang);
                    let _ = p.send_event(DesktopEvent::BlockVerdict {
                        title,
                        detail,
                        is_alert,
                    });
                });
            }
        }
        JsEvent::Toast { message, .. } => {
            extra.toast = message;
        }
        JsEvent::ManualMarkRead { .. }
        | JsEvent::ForwardMessage { .. }
        | JsEvent::StatsIncrement { .. }
        | JsEvent::NavBadgesUpdate { .. }
        | JsEvent::ViewOnceOpenRequest { .. }
        | JsEvent::ViewOnceResolveRequest { .. } => {}
    }
}

fn render_shell(
    shell: &WebView,
    options: &LaunchOptions,
    lock: &AppLockState,
    panel: bool,
    extra: &DesktopFeatures,
    error: &str,
) {
    let config = &options.config;
    let downloads = if extra.downloads && panel && !lock.is_locked() {
        options.vault.list_downloads(Some(&config.active_account_id), 25).unwrap_or_default()
            .into_iter().map(|record| serde_json::json!({
                "status": record.status.as_str(),
                "id": record.id, "done": record.bytes_done, "total": record.bytes_total,
                "path": record.local_path,
                "message": record.error_message.as_deref().map(|msg| {
                    if msg.contains("FFmpeg") { "FFmpeg" } else { "" }
                }),
                "file": std::path::Path::new(&record.local_path).file_name().and_then(|name| name.to_str()),
                "kind": record.media_type.as_str()
            })).collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let (vault, followers) = if panel && !lock.is_locked() {
        match extra.panel {
            Some(AuxPanel::Vault) => {
                let acc = &config.active_account_id;
                let deleted = options
                    .vault
                    .list_deleted_messages(&AntiDeleteFilter {
                        account_id: Some(acc.clone()),
                        thread_id: None,
                        search: None,
                        limit: 40,
                        offset: 0,
                    })
                    .unwrap_or_default()
                    .into_iter()
                    .map(|m| {
                        serde_json::json!({
                            "sender": m.sender,
                            "text": m.content,
                            "thread_id": m.thread_id,
                            "media_url": m.media_url,
                        })
                    })
                    .collect::<Vec<_>>();
                let view_once = options
                    .vault
                    .list_view_once_captures(Some(acc), 25)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|v| {
                        serde_json::json!({
                            "sender": v.sender,
                            "media_type": v.media_type,
                            "local_path": v.local_path,
                        })
                    })
                    .collect::<Vec<_>>();
                (
                    serde_json::json!({
                        "cipher": options.vault.cipher_version().ok(),
                        "records": options.vault.count_deleted_messages(Some(acc)).ok(),
                        "deleted": deleted,
                        "viewOnce": view_once,
                    }),
                    serde_json::Value::Null,
                )
            }
            Some(AuxPanel::Followers) => {
                let account = &config.active_account_id;
                let non_reciprocal = options
                    .vault
                    .non_reciprocal_targets(account, &config.unfollow_whitelist)
                    .unwrap_or_default()
                    .into_iter()
                    .take(50)
                    .map(|t| t.username)
                    .collect::<Vec<_>>();
                (
                    serde_json::Value::Null,
                    serde_json::json!({
                        "overview": options.vault.followers_overview(account).ok(),
                        "events": options.vault.list_unfollow_events(account, None, 50).unwrap_or_default()
                            .into_iter().map(|row| row.username).collect::<Vec<_>>(),
                        "nonReciprocal": non_reciprocal,
                        "syncStatus": extra.followers_sync_status,
                        "targetSyncStatus": extra.target_sync_status,
                        "trackedTargets": options.vault.list_tracked_targets(account).unwrap_or_default(),
                        "trackedTargetEvents": options.vault.list_tracked_target_events(account, None, None, 100).unwrap_or_default(),
                        "unfollowStatus": extra.unfollow_status,
                        "unfollowRunning": extra.unfollow_running,
                        "blockVerdict": extra.block_verdict.as_ref().map(|(t, d, a)| serde_json::json!({
                            "title": t, "detail": d, "alert": a
                        })),
                    }),
                )
            }
            _ => (serde_json::Value::Null, serde_json::Value::Null),
        }
    } else {
        (serde_json::Value::Null, serde_json::Value::Null)
    };
    let accounts: Vec<_> = config
        .accounts
        .iter()
        .map(|account| serde_json::json!({ "id": account.id, "name": account.display_name }))
        .collect();
    let recent_dl = extra.recent_download.as_ref().map(|(_, p)| {
        let name = std::path::Path::new(p)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(p);
        serde_json::json!({ "path": p, "name": name })
    });
    let active_label = config
        .active_account()
        .map(|a| {
            if a.username_hint.trim().is_empty() {
                if config.language == Language::En && a.display_name == "Principal" {
                    "Primary".to_owned()
                } else {
                    a.display_name.clone()
                }
            } else {
                format!("@{}", a.username_hint)
            }
        })
        .unwrap_or_else(|| {
            if config.language == Language::En {
                "Primary".to_owned()
            } else {
                "Principal".to_owned()
            }
        });
    let state = serde_json::json!({
        "panel": panel, "locked": lock.is_locked(), "lockEnabled": lock.is_enabled(),
        "method": lock.method(), "minutes": lock.auto_lock_minutes(), "demo": options.is_demo,
        "privacy": features::privacy_options(config), "safeMode": options.safe_mode,
        "selectedChat": extra.selected_chat, "downloadsOpen": extra.downloads, "downloads": downloads,
        "accounts": accounts, "active": config.active_account_id, "activeLabel": active_label, "error": error,
        "auxPanel": extra.panel, "vault": vault, "followers": followers,
        "manualRead": config.ghost_direct && config.manual_mark_read && !options.safe_mode && !options.is_demo,
        "ghostActive": config.ghost_story || config.ghost_direct || config.ghost_live,
        "darkTheme": config.theme_id != "instagram_light",
        "recentDownload": recent_dl,
        "toast": extra.toast,
        "profileSearch": extra.profile_search_results,
        "profileSearchError": extra.profile_search_error,
        "updateModal": extra.update_info.as_ref().map(|u| serde_json::json!({
            "current": u.current_version,
            "latest": u.latest_version,
            "notes": u.release_notes,
            "installing": extra.update_installing,
            "error": extra.update_error,
        })),
        "closeToTray": config.close_to_tray, "startInTray": config.start_minimized_to_tray,
        "lang": if config.language == Language::En { "en" } else { "pt-BR" }
    });
    report(shell.evaluate_script(&format!("render({state})")));
}

fn save_geometry(window: &Window, config: &mut AppConfig, store: &ConfigStore) {
    config.window_maximized = window.is_maximized();
    if !config.window_maximized && !window.is_minimized() {
        let size = window.inner_size().to_logical::<i32>(window.scale_factor());
        config.window_width = size.width;
        config.window_height = size.height;
    }
    if let Err(err) = store.save(config) {
        log::warn!("window state: {err}");
    }
}

fn report(result: wry::Result<()>) {
    if let Err(err) = result {
        log::warn!("webview: {err}");
    }
}
