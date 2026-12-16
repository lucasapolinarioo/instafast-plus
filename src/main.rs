//! CLI, single-instance handoff, vault initialization, and platform UI startup.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use clap::{Arg, Command};
#[cfg(target_os = "linux")]
use gtk4::prelude::*;
use instafast_plus::core::accounts::switch_account;
use instafast_plus::core::config::{AppConfig, ConfigStore, Language};
use instafast_plus::core::crypto::load_or_create_vault_key;
use instafast_plus::core::i18n::{detect_system_language, t};
use instafast_plus::core::instance::{self, AcquireOutcome, InstanceCommand};
use instafast_plus::core::paths::AppPaths;
use instafast_plus::ui::LaunchOptions;
#[cfg(target_os = "linux")]
use instafast_plus::ui::window::build_window;
use instafast_plus::vault::{DownloadProgress, VaultConfig, VaultService};
#[cfg(target_os = "linux")]
use std::cell::RefCell;
#[cfg(target_os = "linux")]
use std::path::Path;
use std::sync::Arc;

struct Cli {
    demo: bool,
    account: Option<String>,
    reset_lock: bool,
    safe_mode: bool,
    #[cfg(target_os = "linux")]
    disable_dmabuf: bool,
    quit: bool,
    url: Option<String>,
}

/// Builds the localized CLI so `--help` follows the interface language saved
/// by the Settings language switcher (falls back to the detected system
/// language on first run).
fn build_cli_command(lang: Language) -> Command {
    let mut cmd = Command::new("instafast-plus")
        .version(env!("CARGO_PKG_VERSION"))
        .about(t(lang, "cli.about"))
        .arg(
            Arg::new("demo")
                .long("demo")
                .num_args(0)
                .help(t(lang, "cli.demo")),
        )
        .arg(
            Arg::new("account")
                .long("account")
                .value_name(t(lang, "cli.value_account_id"))
                .help(t(lang, "cli.account")),
        )
        .arg(
            Arg::new("reset_lock")
                .long("reset-lock")
                .num_args(0)
                .help(t(lang, "cli.reset_lock")),
        )
        .arg(
            Arg::new("safe_mode")
                .long("safe-mode")
                .num_args(0)
                .help(t(lang, "cli.safe_mode")),
        )
        .arg(
            Arg::new("quit")
                .long("quit")
                .num_args(0)
                .help(t(lang, "cli.quit")),
        )
        .arg(
            Arg::new("url")
                .value_name(t(lang, "cli.value_url"))
                .help(t(lang, "cli.url")),
        );

    #[cfg(target_os = "linux")]
    {
        cmd = cmd.arg(
            Arg::new("disable_dmabuf")
                .long("disable-dmabuf")
                .num_args(0)
                .help(t(lang, "cli.disable_dmabuf")),
        );
    }

    cmd
}

/// Parses CLI args with the localized command definition.
fn parse_cli(lang: Language) -> Cli {
    let matches = build_cli_command(lang).get_matches();
    Cli {
        demo: matches.get_flag("demo"),
        account: matches.get_one::<String>("account").cloned(),
        reset_lock: matches.get_flag("reset_lock"),
        safe_mode: matches.get_flag("safe_mode"),
        #[cfg(target_os = "linux")]
        disable_dmabuf: matches.get_flag("disable_dmabuf"),
        quit: matches.get_flag("quit"),
        url: matches.get_one::<String>("url").cloned(),
    }
}

fn main() -> anyhow::Result<()> {
    let result = launch();
    #[cfg(any(windows, target_os = "macos"))]
    if let Err(err) = &result {
        rfd::MessageDialog::new()
            .set_title("InstaFast Plus")
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("{err:#}"))
            .show();
    }
    result
}

fn launch() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // The interface language is stored in the config file written by the
    // Settings language switcher; use it for the whole CLI surface, falling
    // back to the detected system language on first run.
    let cli_lang = if AppPaths::discover().config_path().is_file() {
        ConfigStore::from_paths(&AppPaths::discover())
            .load()
            .language
    } else {
        detect_system_language()
    };

    let cli = parse_cli(cli_lang);

    if cli.quit {
        let paths = AppPaths::discover();
        match instance::send_command(&paths, &InstanceCommand::Quit) {
            Ok(()) => log::info!("{}", t(cli_lang, "cli.quit_sent")),
            Err(err) => log::warn!(
                "{}",
                t(cli_lang, "cli.quit_no_instance").replace("{e}", &err.to_string())
            ),
        }
        return Ok(());
    }

    #[cfg(target_os = "linux")]
    if cli.disable_dmabuf && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // SAFETY: called a single time in `main` before creating Tokio threads or initializing GTK.
        unsafe {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
        log::info!("{}", t(cli_lang, "cli.dmabuf_enabled"));
    }

    #[cfg(target_os = "linux")]
    apply_linux_graphics_guards(cli_lang);

    // Isolated temporary directory for `--demo`, or the platform directories.
    let _demo_tempdir = if cli.demo {
        Some(
            tempfile::Builder::new()
                .prefix("instafast-demo-")
                .tempdir()?,
        )
    } else {
        None
    };

    let paths = match &_demo_tempdir {
        Some(tmp) => AppPaths::under(tmp.path()),
        None => AppPaths::discover(),
    };
    paths.ensure()?;

    // Single-instance lock (disabled in `--demo` mode)
    let instance_guard = if cli.demo {
        None
    } else {
        let initial_cmd = cli
            .url
            .as_ref()
            .map(|u| InstanceCommand::Open(u.clone()))
            .unwrap_or(InstanceCommand::Show);
        match instance::acquire(&paths, &initial_cmd) {
            AcquireOutcome::Primary(guard) => Some(guard),
            AcquireOutcome::Delegated => {
                log::info!("{}", t(cli_lang, "cli.delegated"));
                return Ok(());
            }
            AcquireOutcome::Failed(err) => {
                anyhow::bail!(
                    "{}",
                    t(cli_lang, "cli.instance_failed").replace("{e}", &err.to_string())
                );
            }
        }
    };

    let config_store = ConfigStore::from_paths(&paths);
    let config_existed = paths.config_path().is_file();
    let mut config = if config_existed {
        config_store.load()
    } else {
        AppConfig {
            language: detect_system_language(),
            download_dir: paths.default_download_dir(),
            ..Default::default()
        }
    };

    if cli.reset_lock {
        config.app_lock_enabled = false;
        config.app_lock_verifier = None;
        config.chat_lock_verifier = None;
        config.locked_chats.clear();
        config_store.save(&config)?;
        log::info!("{}", t(cli_lang, "cli.reset_lock_done"));
    }

    if let Some(ref account_id) = cli.account
        && let Err(err) = switch_account(&mut config, account_id)
    {
        log::warn!(
            "{}",
            t(cli_lang, "cli.account_not_found")
                .replace("{id}", &format!("{account_id:?}"))
                .replace("{e}", &err.to_string())
        );
    }

    if !config_existed {
        let _ = config_store.save(&config);
    }

    // Runtime shared by the vault and the interface.
    let tokio_rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("instafast-tokio")
            .build()?,
    );

    let vault_key = load_or_create_vault_key(&paths)?;
    let (progress_tx, progress_rx) = async_channel::unbounded::<DownloadProgress>();
    let vault_cfg = VaultConfig::from_app(
        &paths,
        &config,
        *vault_key,
        cli.demo,
        Some(progress_tx),
        Some(tokio_rt.handle().clone()),
    );
    let vault = VaultService::open(vault_cfg)?;
    vault.set_notification_language(config.language);

    run(LaunchOptions {
        paths,
        config,
        vault,
        tokio_rt,
        instance_guard,
        download_progress_rx: progress_rx,
        initial_url: cli.url,
        is_demo: cli.demo,
        safe_mode: cli.safe_mode,
    })
}

#[cfg(any(windows, target_os = "macos"))]
fn run(options: LaunchOptions) -> anyhow::Result<()> {
    instafast_plus::ui::desktop::run(options)
}

#[cfg(target_os = "linux")]
fn run(options: LaunchOptions) -> anyhow::Result<()> {
    let app = gtk4::Application::builder()
        .application_id("rocks.instafast.InstaFastPlus")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();

    let launch_slot = RefCell::new(Some(options));

    app.connect_activate(move |gtk_app| {
        if let Some(opts) = launch_slot.borrow_mut().take() {
            let _win = build_window(gtk_app, opts);
        } else if let Some(win) = gtk_app.active_window() {
            win.present();
        }
    });

    app.run_with_args::<&str>(&[]);
    Ok(())
}

/// Applies Linux graphics guards before Tokio/GTK/WebKit initialization:
/// - NVIDIA + Wayland: `GSK_RENDERER=gl` avoids GTK4 Vulkan + DMABUF explicit-sync stalls.
///   `WEBKIT_GST_DMABUF_SINK_DISABLED=1` and `WEBKIT_GST_DISABLE_GL_SINK=1` prevent solid-green
///   YUV video frames in Stories/Reels while keeping GPU-accelerated WebKit scrolling active.
///   `WEBKIT_SKIA_GPU_PAINTING_THREADS=4` enables multi-threaded GPU Skia painting.
/// - Intel + X11: `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1` keeps WebKitGTK's GPU rendering and
///   accelerated compositing while forcing the shared-memory buffer transport, avoiding a
///   WebKitWebProcess freeze on full navigation seen with WebKitGTK 2.54.0. Existing WebKit
///   renderer environment variables are left untouched.
#[cfg(target_os = "linux")]
fn apply_linux_graphics_guards(lang: Language) {
    let mut applied = Vec::new();
    // Prioritize FFmpeg multi-threaded H.264/VP9/H.265 over Baseline-only OpenH264, while keeping
    // `av1dec` available at MARGINAL rank so AV1-only Instagram videos still play instead of erroring.
    if std::env::var_os("GST_PLUGIN_FEATURE_RANK").is_none() {
        // SAFETY: called once at process startup before any threads or GTK/WebKit init.
        unsafe {
            std::env::set_var(
                "GST_PLUGIN_FEATURE_RANK",
                "av1dec:MARGINAL,openh264dec:NONE,avdec_h264:MAX,avdec_vp9:PRIMARY,avdec_h265:PRIMARY",
            );
        }
        applied.push("GST_PLUGIN_FEATURE_RANK=av1dec:MARGINAL,openh264dec:NONE,avdec_h264:MAX,avdec_vp9:PRIMARY,avdec_h265:PRIMARY".to_owned());
    }

    let is_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let is_nvidia = Path::new("/proc/driver/nvidia/version").exists()
        || Path::new("/sys/module/nvidia").exists();
    if is_wayland && is_nvidia {
        if std::env::var_os("GSK_RENDERER").is_none() {
            // SAFETY: called once at process startup before any threads or GTK/WebKit init.
            unsafe {
                std::env::set_var("GSK_RENDERER", "gl");
            }
            applied.push("GSK_RENDERER=gl".to_owned());
        }
        if std::env::var_os("WEBKIT_GST_DMABUF_SINK_DISABLED").is_none() {
            // SAFETY: called once at process startup before any threads or GTK/WebKit init.
            unsafe {
                std::env::set_var("WEBKIT_GST_DMABUF_SINK_DISABLED", "1");
            }
            applied.push("WEBKIT_GST_DMABUF_SINK_DISABLED=1".to_owned());
        }
        if std::env::var_os("WEBKIT_GST_DISABLE_GL_SINK").is_none() {
            // SAFETY: called once at process startup before any threads or GTK/WebKit init.
            unsafe {
                std::env::set_var("WEBKIT_GST_DISABLE_GL_SINK", "1");
            }
            applied.push("WEBKIT_GST_DISABLE_GL_SINK=1".to_owned());
        }
        if std::env::var_os("WEBKIT_SKIA_GPU_PAINTING_THREADS").is_none() {
            // SAFETY: called once at process startup before any threads or GTK/WebKit init.
            unsafe {
                std::env::set_var("WEBKIT_SKIA_GPU_PAINTING_THREADS", "4");
            }
            applied.push("WEBKIT_SKIA_GPU_PAINTING_THREADS=4".to_owned());
        }
    }

    let is_x11 = std::env::var_os("WAYLAND_DISPLAY").is_none()
        && std::env::var_os("DISPLAY").is_some();
    let has_disable_dmabuf_env =
        std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_some();
    let has_force_shm_env = std::env::var_os("WEBKIT_DMABUF_RENDERER_FORCE_SHM").is_some();
    if should_force_shm_transport(
        is_x11,
        has_intel_gpu(),
        has_disable_dmabuf_env,
        has_force_shm_env,
    ) {
        // SAFETY: called once at process startup before any threads or GTK/WebKit init.
        unsafe {
            std::env::set_var("WEBKIT_DMABUF_RENDERER_FORCE_SHM", "1");
        }
        applied.push("WEBKIT_DMABUF_RENDERER_FORCE_SHM=1".to_owned());
    }

    if !applied.is_empty() {
        log::info!(
            "{}",
            t(lang, "cli.guards_applied").replace("{v}", &applied.join(", "))
        );
    }
}

#[cfg(target_os = "linux")]
fn should_force_shm_transport(
    is_x11: bool,
    is_intel_gpu: bool,
    has_disable_dmabuf_env: bool,
    has_force_shm_env: bool,
) -> bool {
    is_x11 && is_intel_gpu && !has_disable_dmabuf_env && !has_force_shm_env
}

#[cfg(target_os = "linux")]
fn has_intel_gpu() -> bool {
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name();
        if !name.to_string_lossy().starts_with("card") {
            return false;
        }
        std::fs::read_to_string(entry.path().join("device/vendor"))
            .map(|vendor| vendor.trim().eq_ignore_ascii_case("0x8086"))
            .unwrap_or(false)
    })
}

#[cfg(all(test, target_os = "linux"))]
mod linux_graphics_guard_tests {
    use super::should_force_shm_transport;

    #[test]
    fn forces_shm_for_x11_intel_without_user_overrides() {
        assert!(should_force_shm_transport(true, true, false, false));
    }

    #[test]
    fn leaves_wayland_and_non_intel_hosts_untouched() {
        assert!(!should_force_shm_transport(false, true, false, false));
        assert!(!should_force_shm_transport(true, false, false, false));
    }

    #[test]
    fn respects_existing_webkit_renderer_env() {
        assert!(!should_force_shm_transport(true, true, true, false));
        assert!(!should_force_shm_transport(true, true, false, true));
    }
}
