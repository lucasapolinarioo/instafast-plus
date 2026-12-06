//! Full `pt-BR` (default) and `en` localization tables for InstaFast Plus.
//!
//! Covers GTK4 UI labels, navigation tabs, drawers, App Lock & biometric prompts,
//! all 8 feature groups, and injected WebView UI strings.

use std::collections::BTreeMap;

use crate::core::config::Language;

/// Picks the localized text for `lang` (`pt` for PT-BR, `en` for English).
///
/// This is a lightweight helper for UI strings that are rendered at widget
/// construction time and do not need a table lookup.
pub fn tr<'a>(lang: Language, pt: &'a str, en: &'a str) -> &'a str {
    match lang {
        Language::PtBr => pt,
        Language::En => en,
    }
}

/// Detects the preferred interface language from environment variables
/// (`INSTAFAST_LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`), defaulting to `pt-BR`.
pub fn detect_system_language() -> Language {
    if let Ok(value) = std::env::var("INSTAFAST_LANGUAGE") {
        return detect_language_from_tag(&value);
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var)
            && !val.trim().is_empty()
        {
            return detect_language_from_tag(&val);
        }
    }
    Language::PtBr
}

/// Maps a POSIX or BCP-47 locale tag (e.g. `"pt_BR.UTF-8"`, `"en-US"`) to a
/// supported [`Language`], defaulting to `pt-BR`.
pub fn detect_language_from_tag(tag: &str) -> Language {
    let lower = tag.trim().to_ascii_lowercase();
    if lower.starts_with("en") {
        Language::En
    } else {
        Language::PtBr
    }
}

/// Looks up `key` in `lang`, falling back to English if missing, or returning `""`
/// for unknown keys.
pub fn t(lang: Language, key: &str) -> &'static str {
    t_opt(lang, key)
        .or_else(|| t_opt(Language::En, key))
        .unwrap_or("")
}

/// Returns `Some(text)` when `key` has an explicit localized string in `lang`.
pub fn t_opt(lang: Language, key: &str) -> Option<&'static str> {
    let (pt, en) = entry(key)?;
    Some(match lang {
        Language::PtBr => pt,
        Language::En => en,
    })
}

/// Exports the localized string bundle injected into WebView scripts.
pub fn export_js_strings(lang: Language) -> BTreeMap<String, String> {
    const JS_KEYS: &[(&str, &str)] = &[
        ("download", "js.download"),
        ("download_all", "js.download_all"),
        ("download_audio", "js.download_audio"),
        ("download_story_music", "js.download_story_music"),
        ("save_view_once", "js.save_view_once"),
        ("view_once_open", "js.view_once_open"),
        ("view_once_header_pill", "js.view_once_header_pill"),
        ("zoom_avatar", "js.zoom_avatar"),
        ("copy_bio", "js.copy_bio"),
        ("copy_username", "js.copy_username"),
        ("copy_caption", "js.copy_caption"),
        ("copy_comment", "js.copy_comment"),
        ("copied", "js.copied"),
        ("translate", "js.translate"),
        ("translating", "js.translating"),
        ("translation_error", "js.translation_error"),
        ("mark_as_read", "js.mark_as_read"),
        ("deleted_badge", "js.deleted_badge"),
        ("follows_you", "js.follows_you"),
        ("does_not_follow_back", "js.does_not_follow_back"),
        ("forward", "js.forward"),
        ("chat_locked", "js.chat_locked"),
        ("unlock_chat", "js.unlock_chat"),
    ];

    let mut out = BTreeMap::new();
    for (js_key, i18n_key) in JS_KEYS {
        out.insert((*js_key).to_owned(), t(lang, i18n_key).to_owned());
    }
    out
}

fn entry(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        // ── App & Navigation ────────────────────────────────────────────────
        "app.name" => ("InstaFast Plus", "InstaFast Plus"),
        "app.subtitle" => (
            "Cliente nativo de Instagram com privacidade, downloads e personalização",
            "Native Instagram client with privacy, downloads, and customization",
        ),
        "nav.feed" => ("Feed", "Feed"),
        "nav.stories" => ("Stories", "Stories"),
        "nav.reels" => ("Reels", "Reels"),
        "nav.direct" => ("Direct", "Direct"),
        "nav.profile" => ("Perfil", "Profile"),
        "nav.downloads" => ("Downloads", "Downloads"),
        "nav.followers" => ("Seguidores", "Followers"),
        "nav.anti_delete" => ("Anti-Delete", "Anti-Delete"),
        "nav.settings" => ("Configurações", "Settings"),
        "nav.accounts" => ("Contas", "Accounts"),
        "nav.lock_now" => ("Bloquear agora", "Lock now"),

        // ── Category Titles (8 feature groups) ──────────────────────────────
        "cat.privacy" => ("Privacidade e Modo Fantasma", "Privacy & Ghost Mode"),
        "cat.downloads" => ("Download de Mídias", "Media Downloads"),
        "cat.profiles" => ("Perfis e Seguidores", "Profiles & Followers"),
        "cat.ads" => ("Bloqueio de Anúncios", "Ad Blocking"),
        "cat.quality" => ("Qualidade de Mídia", "Media Quality"),
        "cat.ui" => ("Personalização da Interface", "UI Customization"),
        "cat.playback" => ("Reprodução de Mídias", "Media Playback"),
        "cat.text" => ("Textos e Comunicação", "Text & Communication"),

        // ── 1) Privacy & Ghost Mode ─────────────────────────────────────────
        "opt.ghost_story" => ("Modo fantasma em Stories", "Ghost mode for Stories"),
        "opt.ghost_live" => ("Modo fantasma em Lives", "Ghost mode for Lives"),
        "opt.ghost_direct" => (
            "Ocultar visualização no Direct",
            "Hide read receipts in Direct",
        ),
        "opt.anti_typing" => ("Ocultar status 'digitando'", "Hide typing indicator"),
        "opt.hide_online_status" => ("Ocultar status online", "Hide online status"),
        "opt.hide_last_activity" => ("Ocultar última atividade", "Hide last activity"),
        "opt.manual_mark_read" => ("Marcar como lido manualmente", "Manual mark as read"),
        "opt.anti_delete" => ("Anti-delete de mensagens", "Anti-delete messages"),
        "opt.hidden_chats" => ("Conversas ocultas", "Hidden chats"),
        "opt.locked_chats" => ("Conversas bloqueadas", "Locked chats"),
        "opt.app_lock" => ("Bloqueio do aplicativo", "App Lock"),
        "opt.biometric_unlock" => ("Desbloqueio por biometria", "Biometric unlock"),
        "opt.auto_lock_minutes" => ("Bloqueio automático (minutos)", "Auto-lock (minutes)"),

        // ── 2) Media Downloads ──────────────────────────────────────────────
        "opt.download_feed_photos" => ("Baixar fotos do feed", "Download feed photos"),
        "opt.download_feed_videos" => ("Baixar vídeos do feed", "Download feed videos"),
        "opt.download_reels" => ("Baixar Reels", "Download Reels"),
        "opt.download_stories" => ("Baixar Stories", "Download Stories"),
        "opt.download_highlights" => ("Baixar Destaques", "Download Highlights"),
        "opt.download_igtv" => ("Baixar IGTV", "Download IGTV"),
        "opt.download_profile_pics" => ("Baixar fotos de perfil", "Download profile pictures"),
        "opt.download_carousels" => ("Baixar carrosséis completos", "Download full carousels"),
        "opt.download_direct_media" => ("Baixar mídias do Direct", "Download Direct media"),
        "opt.download_audio_messages" => ("Baixar mensagens de áudio", "Download audio messages"),
        "opt.download_stories_with_music" => {
            ("Baixar Stories com música", "Download Stories with music")
        }
        "opt.anti_view_once_download" => (
            "Salvar mídias de visualização única",
            "Save view-once media",
        ),
        "opt.view_once_mobile_fallback" => (
            "Fallback via API móvel para View Once (sob demanda)",
            "Mobile API fallback for View Once (on demand)",
        ),
        "opt.view_once_mobile_fallback_desc" => (
            "Executa somente ao clicar manualmente quando a captura web passiva não obtém a mídia, com intervalo mínimo e proteção contra checkpoint.",
            "Runs only on manual click when passive web capture cannot retrieve the media, with cooldown and anti-checkpoint protection.",
        ),
        "opt.triple_tap_download" => ("Toque triplo para baixar", "Triple-tap to download"),
        "opt.download_max_resolution" => {
            ("Baixar em resolução máxima", "Download at max resolution")
        }
        "opt.download_dir" => ("Pasta de downloads", "Download folder"),

        // ── 3) Profiles & Followers ─────────────────────────────────────────
        "opt.unfollow_tracker" => ("Rastreador de unfollows", "Unfollow tracker"),
        "opt.follows_you" => ("Indicador 'Segue você'", "'Follows you' indicator"),
        "opt.non_reciprocal" => ("Quem não te segue de volta", "Non-reciprocal followers"),
        "opt.zoom_profile_pics" => ("Ampliar fotos de perfil", "Zoom profile pictures"),
        "opt.max_res_profile_pics" => (
            "Foto de perfil em resolução máxima",
            "Max-resolution profile pictures",
        ),
        "opt.copy_bio" => ("Copiar biografia", "Copy bio"),
        "opt.copy_username" => ("Copiar nome de usuário", "Copy username"),

        // ── 4) Ad Blocking ──────────────────────────────────────────────────
        "opt.block_feed_ads" => ("Bloquear anúncios no Feed", "Block Feed ads"),
        "opt.block_story_ads" => ("Bloquear anúncios nos Stories", "Block Story ads"),
        "opt.block_reels_ads" => ("Bloquear anúncios nos Reels", "Block Reels ads"),
        "opt.block_shopping_ads" => ("Bloquear anúncios de Compras", "Block Shopping ads"),
        "opt.hide_sponsored_posts" => ("Ocultar posts patrocinados", "Hide sponsored posts"),

        // ── 5) Media Quality ────────────────────────────────────────────────
        "opt.hq_photo_upload" => (
            "Upload de fotos em alta qualidade",
            "High-quality photo upload",
        ),
        "opt.hq_story_upload" => (
            "Upload de Stories em alta qualidade",
            "High-quality Story upload",
        ),
        "opt.hq_reels_upload" => (
            "Upload de Reels em alta qualidade",
            "High-quality Reels upload",
        ),
        "opt.enhanced_camera_quality" => {
            ("Qualidade aprimorada da câmera", "Enhanced camera quality")
        }
        "opt.disable_auto_crop" => ("Desativar corte automático", "Disable auto-crop"),
        "opt.fullscreen_stories" => ("Stories em tela cheia", "Fullscreen Stories"),
        "opt.extend_story_duration" => ("Estender duração dos Stories", "Extend Story duration"),

        // ── 6) UI Customization ─────────────────────────────────────────────
        "opt.theme" => ("Tema da interface", "Interface theme"),
        "opt.custom_font" => ("Fonte personalizada", "Custom font"),
        "opt.custom_icon_pack" => ("Pacote de ícones", "Icon pack"),
        "opt.direct_wallpaper" => ("Papel de parede do Direct", "Direct wallpaper"),
        "opt.customize_top_bar" => ("Personalizar barra superior", "Customize top bar"),
        "opt.customize_nav_bar" => (
            "Personalizar barra de navegação",
            "Customize navigation bar",
        ),
        "opt.hide_theme_button" => ("Ocultar botão de tema", "Hide theme button"),
        "opt.disable_double_tap_like" => (
            "Desativar curtida com toque duplo",
            "Disable double-tap to like",
        ),
        "opt.disable_camera_swipe" => ("Desativar gesto para câmera", "Disable camera swipe"),
        "opt.disable_direct_swipe" => ("Desativar gesto para Direct", "Disable Direct swipe"),
        "opt.long_press_zoom" => (
            "Pressionar longo para ampliar imagens",
            "Long-press to zoom images",
        ),

        // ── 7) Media Playback ───────────────────────────────────────────────
        "opt.video_progress_bar" => ("Barra de progresso em vídeos", "Video progress bar"),
        "opt.video_manual_seek" => ("Avanço manual em vídeos", "Manual video seek"),
        "opt.reels_start_with_audio" => ("Reels iniciam com áudio", "Start Reels with audio"),
        "opt.stories_autoplay" => ("Reprodução automática nos Stories", "Stories autoplay"),
        "opt.disable_stories_auto_advance" => (
            "Desativar avanço automático dos Stories",
            "Disable Stories auto-advance",
        ),
        "opt.media_preview" => ("Pré-visualização de mídias", "Media preview"),

        // ── 8) Text & Communication ─────────────────────────────────────────
        "opt.copy_comments" => ("Copiar comentários", "Copy comments"),
        "opt.copy_captions" => ("Copiar legendas", "Copy captions"),
        "opt.selectable_bio" => ("Biografia selecionável", "Selectable bio"),
        "opt.translate_comments" => ("Traduzir comentários", "Translate comments"),
        "opt.translate_posts" => ("Traduzir publicações", "Translate posts"),
        "opt.translate_direct" => ("Traduzir mensagens do Direct", "Translate Direct messages"),
        "opt.translate_target_lang" => (
            "Idioma de destino da tradução",
            "Target translation language",
        ),
        "opt.clickable_comment_links" => {
            ("Links clicáveis nos comentários", "Clickable comment links")
        }
        "opt.open_links_external" => (
            "Abrir links no navegador externo",
            "Open links in external browser",
        ),
        "opt.forward_messages" => ("Encaminhar mensagens", "Forward messages"),
        "opt.multi_account" => ("Múltiplas contas simultâneas", "Multi-account support"),

        // ── Lock Screen & Biometrics ────────────────────────────────────────
        "lock.title" => ("InstaFast Plus bloqueado", "InstaFast Plus is locked"),
        "lock.prompt_pin" => (
            "Digite seu PIN para desbloquear",
            "Enter your PIN to unlock",
        ),
        "lock.prompt_password" => (
            "Digite sua senha para desbloquear",
            "Enter your password to unlock",
        ),
        "lock.prompt_pattern" => (
            "Desenhe seu padrão para desbloquear",
            "Draw your pattern to unlock",
        ),
        "lock.unlock" => ("Desbloquear", "Unlock"),
        "lock.use_biometric" => ("Usar biometria", "Use biometrics"),
        "lock.biometric_unavailable" => (
            "Biometria indisponível neste sistema; use seu PIN ou senha",
            "Biometrics unavailable on this system; use your PIN or password",
        ),
        "lock.wrong_secret" => ("Credencial incorreta", "Incorrect credential"),
        "lock.locked_out" => (
            "Muitas tentativas. Aguarde para tentar novamente.",
            "Too many attempts. Please wait before retrying.",
        ),

        // ── Accounts & Backup ───────────────────────────────────────────────
        "accounts.title" => ("Gerenciar contas", "Manage accounts"),
        "accounts.add" => ("Adicionar conta", "Add account"),
        "accounts.remove" => ("Remover conta", "Remove account"),
        "accounts.switch" => ("Trocar conta", "Switch account"),
        "backup.export" => ("Exportar backup (.ifbackup)", "Export backup (.ifbackup)"),
        "backup.import" => ("Importar backup (.ifbackup)", "Import backup (.ifbackup)"),

        // ── Injected WebView JS strings ─────────────────────────────────────
        "js.download" => ("Baixar", "Download"),
        "js.download_all" => ("Baixar carrossel", "Download carousel"),
        "js.download_audio" => ("Baixar áudio", "Download audio"),
        "js.download_story_music" => ("Baixar Story com música", "Download Story with music"),
        "js.save_view_once" => ("Salvar visualização única", "Save view-once"),
        "js.view_once_open" => ("Abrir mídia", "Open media"),
        "js.view_once_header_pill" => ("Ver View-Once", "View Once"),
        "js.zoom_avatar" => ("Ampliar foto de perfil", "Zoom profile picture"),
        "js.copy_bio" => ("Copiar bio", "Copy bio"),
        "js.copy_username" => ("Copiar @usuário", "Copy @username"),
        "js.copy_caption" => ("Copiar legenda", "Copy caption"),
        "js.copy_comment" => ("Copiar comentário", "Copy comment"),
        "js.copied" => ("Copiado!", "Copied!"),
        "js.translate" => ("Traduzir", "Translate"),
        "js.translating" => ("Traduzindo...", "Translating..."),
        "js.translation_error" => ("Falha ao traduzir", "Translation failed"),
        "js.mark_as_read" => ("Marcar como lido", "Mark as read"),
        "js.deleted_badge" => (
            "Mensagem apagada (preservada)",
            "Deleted message (preserved)",
        ),
        "js.follows_you" => ("Segue você", "Follows you"),
        "js.does_not_follow_back" => ("Não te segue", "Doesn't follow back"),
        "js.forward" => ("Encaminhar", "Forward"),
        "js.chat_locked" => ("Conversa bloqueada", "Locked chat"),
        "js.unlock_chat" => ("Desbloquear conversa", "Unlock chat"),

        // ── View Once Viewer & Mobile Fallback Notices ──────────────────────
        "vo.title" => ("Mídia de Visualização Única", "View Once Media"),
        "vo.badge_photo" => ("View Once · Foto", "View Once · Photo"),
        "vo.badge_video" => ("View Once · Vídeo", "View Once · Video"),
        "vo.mode_once" => ("Ver uma vez", "View once"),
        "vo.mode_replayable" => ("Permitir replay", "Allow replay"),
        "vo.mode_permanent" => ("Manter no chat", "Keep in chat"),
        "vo.btn_view" => ("Visualizar", "View"),
        "vo.btn_open_media" => ("Abrir mídia", "Open media"),
        "vo.btn_fetch_mobile" => ("Buscar via API móvel", "Fetch via mobile API"),
        "vo.btn_prev" => ("Anterior", "Previous"),
        "vo.btn_next" => ("Próxima", "Next"),
        "vo.btn_open_folder" => ("Abrir pasta", "Open folder"),
        "vo.btn_open_external" => ("Abrir externo", "Open external"),
        "vo.btn_open_system_player" => ("Abrir no player do sistema", "Open in system player"),
        "vo.btn_close" => ("Fechar", "Close"),
        "vo.loading" => (
            "Carregando mídia temporária...",
            "Loading disappearing media...",
        ),
        "vo.loading_mobile" => (
            "Consultando API móvel (sob demanda)...",
            "Querying mobile API (on demand)...",
        ),
        "vo.withheld_web" => (
            "O Instagram Web ocultou a URL desta mídia nesta sessão. Você pode tentar buscar sob demanda via API móvel.",
            "Instagram Web withheld this media URL in this session. You can try fetching it on demand via the mobile API.",
        ),
        "vo.expired_or_self" => (
            "Esta mídia temporária já expirou, já foi visualizada ou foi enviada por você (os servidores do Instagram não mantêm mais a URL).",
            "This disappearing media has expired, was already viewed, or was sent by you (Instagram servers no longer retain the URL).",
        ),
        "vo.cooldown" => (
            "Aguarde alguns segundos antes de consultar a API móvel novamente.",
            "Please wait a few seconds before querying the mobile API again.",
        ),
        "vo.circuit_breaker" => (
            "Fallback via API móvel pausado automaticamente para proteger sua conta (limite ou verificação detectada pelo Instagram).",
            "Mobile API fallback paused automatically to protect your account (Instagram rate limit or verification challenge detected).",
        ),
        "vo.missing_session" => (
            "Sessão do Instagram incompleta nos cookies do WebView. Faça login novamente para usar o fallback móvel.",
            "Instagram session cookies are incomplete in the WebView. Sign in again to use the mobile fallback.",
        ),
        "vo.playback_error" => (
            "Não foi possível reproduzir este vídeo no player integrado. Use o player do sistema.",
            "Could not play this video in the built-in player. Use the system player instead.",
        ),

        // ── Followers & Auto-Unfollow Drawer ────────────────────────────────
        "uf.drawer_title" => (
            "Seguidores & Unfollow Tracker",
            "Followers & Unfollow Tracker",
        ),
        "uf.sync_btn" => ("Sincronizar com Instagram", "Sync with Instagram"),
        "uf.sync_tooltip" => (
            "Sincronizar seguidores com o Instagram",
            "Sync followers with Instagram",
        ),
        "uf.sync_cancel" => ("Cancelar sync", "Cancel sync"),
        "uf.sync_in_progress" => (
            "Sincronizando seguidores com o Instagram...",
            "Syncing followers with Instagram...",
        ),
        "uf.sync_cancelled" => ("Sincronização cancelada.", "Sync cancelled."),
        "uf.sync_incomplete_warn" => (
            "Sincronização incompleta; snapshot anterior mantido para evitar falsos unfollows.",
            "Sync incomplete; previous snapshot preserved to avoid false unfollows.",
        ),
        "uf.tab_unfollows" => ("Quem deixou de seguir", "Unfollowers"),
        "uf.tab_nonrec" => ("Não recíprocos", "Non-reciprocal"),
        "uf.auto_title" => (
            "Auto-Unfollow de Não Recíprocos",
            "Non-Reciprocal Auto-Unfollow",
        ),
        "uf.profile_safe" => (
            "Seguro (10-20s · 25/h · 100/dia)",
            "Safe (10-20s · 25/hr · 100/day)",
        ),
        "uf.profile_balanced" => (
            "Equilibrado (3-7s · 45/h · 150/dia)",
            "Balanced (3-7s · 45/hr · 150/day)",
        ),
        "uf.profile_turbo" => (
            "Rápido / Turbo (1,5-3,5s · maior risco)",
            "Fast / Turbo (1.5-3.5s · higher risk)",
        ),
        "uf.profile_risky" => (
            "Risky (sem pausas · até bloqueio/429)",
            "Risky (no pauses · until block/429)",
        ),
        "uf.limit_all" => ("Todos os não recíprocos", "All non-reciprocal"),
        "uf.limit_50" => ("50 por lote", "50 per batch"),
        "uf.limit_100" => ("100 por lote", "100 per batch"),
        "uf.limit_150" => ("150 por lote", "150 per batch"),
        "uf.limit_200" => ("200 por lote", "200 per batch"),
        "uf.rate_limit_guidance" => (
            "Limites do servidor do Instagram: ~30-50/hora e ~150-200/dia em contas maduras. Limpezas grandes (1.000+) são retomadas automaticamente entre sessões sem perder a fila; contas protegidas são ignoradas.",
            "Instagram server limits: ~30-50/hour and ~150-200/day on mature accounts. Large cleanups (1,000+) resume automatically across sessions without losing the queue; protected accounts are skipped.",
        ),
        "uf.btn_start" => ("Iniciar Auto-Unfollow", "Start Auto-Unfollow"),
        "uf.btn_resume_queue" => ("Retomar fila", "Resume queue"),
        "uf.btn_pause" => ("Pausar", "Pause"),
        "uf.btn_continue" => ("Continuar", "Resume"),
        "uf.btn_stop" => ("Parar", "Stop"),
        "uf.btn_stopping" => ("Parando...", "Stopping..."),
        "uf.btn_retry_failed" => ("Tentar falhas", "Retry failed"),
        "uf.btn_clear_queue" => ("Limpar fila", "Clear queue"),
        "uf.btn_load_more" => ("Carregar mais", "Load more"),
        "uf.btn_unfollow" => ("Deixar de seguir", "Unfollow"),
        "uf.btn_protect" => ("Proteger", "Protect"),
        "uf.btn_protected" => ("Protegido", "Protected"),
        "uf.stat_removed" => ("Removidos", "Removed"),
        "uf.stat_skipped" => ("Pulados", "Skipped"),
        "uf.stat_failed" => ("Falhas", "Failed"),
        "uf.stat_remaining" => ("Restantes", "Remaining"),
        "uf.stat_last_hour" => ("1h", "1h"),
        "uf.stat_last_24h" => ("24h", "24h"),
        "uf.stat_speed" => ("Velocidade", "Speed"),
        "uf.stat_eta" => ("ETA", "ETA"),
        "uf.stat_pending" => ("pendentes", "pending"),
        "uf.state_running" => ("Em andamento", "Running"),
        "uf.state_paused" => ("Pausado", "Paused"),
        "uf.state_cooldown" => (
            "Aguardando cooldown do Instagram",
            "Waiting on Instagram cooldown",
        ),
        "uf.state_stopped" => ("Interrompido", "Stopped"),
        "uf.state_completed" => ("Concluído", "Completed"),
        "uf.state_halted_limit" => (
            "Interrompido por limite do Instagram",
            "Halted by Instagram limit",
        ),
        "uf.state_halted_auth" => (
            "Sessão ou verificação exigida pelo Instagram",
            "Instagram login or verification required",
        ),
        "uf.state_halted_error" => (
            "Interrompido após falhas consecutivas",
            "Halted after consecutive errors",
        ),
        "uf.cooldown_banner" => (
            "Limite temporário (429) detectado. Retomando automaticamente após o cooldown.",
            "Temporary rate limit (429) detected. Resuming automatically after cooldown.",
        ),
        "uf.halt_hard_block" => (
            "O Instagram bloqueou temporariamente esta ação (feedback_required/spam). Lote interrompido para proteger sua conta; aguarde 24-48h antes de tentar novamente.",
            "Instagram temporarily blocked this action (feedback_required/spam). Batch halted to protect your account; wait 24-48h before retrying.",
        ),
        "uf.halt_checkpoint" => (
            "O Instagram solicitou verificação de segurança (checkpoint/challenge). Resolva no Instagram antes de retomar.",
            "Instagram requested a security verification (checkpoint/challenge). Complete verification in Instagram before resuming.",
        ),
        "uf.halt_auth" => (
            "Sessão do Instagram expirada ou inválida. Faça login novamente antes de retomar.",
            "Instagram session expired or invalid. Sign in again before resuming.",
        ),
        "uf.batch_busy" => (
            "Já existe um lote de unfollow ativo. Pause ou pare o lote antes de executar outra ação.",
            "An unfollow batch is already active. Pause or stop the batch before running another action.",
        ),
        "uf.queue_cleared" => ("Fila de unfollow limpa.", "Unfollow queue cleared."),
        "uf.queue_retried" => (
            "Contas com falha recolocadas na fila.",
            "Failed accounts re-queued.",
        ),
        "uf.no_eligible" => (
            "Nenhum não recíproco elegível para deixar de seguir.",
            "No eligible non-reciprocal accounts to unfollow.",
        ),
        "uf.log_title" => (
            "Log de erros e eventos recentes",
            "Recent errors and events log",
        ),
        "uf.log_empty" => (
            "Nenhum erro registrado nesta sessão.",
            "No errors recorded in this session.",
        ),
        "uf.log_clear" => ("Limpar log", "Clear log"),
        "uf.filter_placeholder" => ("Filtrar @usuario...", "Filter @username..."),
        "uf.check_placeholder" => (
            "Verificar @usuario (Segue você?)",
            "Check @username (Follows you?)",
        ),
        "uf.check_btn" => ("Verificar", "Check"),
        "uf.empty_unfollows" => (
            "Nenhum unfollow detectado até o momento.\nClique em \"Sincronizar com Instagram\" para atualizar seus snapshots.",
            "No unfollows detected yet.\nClick \"Sync with Instagram\" to refresh your snapshots.",
        ),
        "uf.empty_nonrec" => (
            "Nenhum perfil não recíproco encontrado no snapshot atual.",
            "No non-reciprocal accounts found in the current snapshot.",
        ),
        "uf.empty_nonrec_filter" => (
            "Nenhum perfil não recíproco corresponde ao filtro.",
            "No non-reciprocal accounts match the filter.",
        ),
        "uf.row_protected" => (
            "Protegido (ignorado no Auto-Unfollow)",
            "Protected (skipped by Auto-Unfollow)",
        ),
        "uf.row_nonrec" => (
            "Você segue · Não te segue de volta",
            "You follow · Doesn't follow you back",
        ),

        // ── CLI (console command line) ──────────────────────────────────────
        "cli.about" => (
            "Cliente desktop nativo em Rust para Instagram com recursos GB Instagram / InstaPro",
            "Native Rust desktop client for Instagram with GB Instagram / InstaPro features",
        ),
        "cli.demo" => (
            "Inicia o sandbox offline interativo do Instagram em diretório temporário",
            "Starts the interactive offline Instagram sandbox in a temporary directory",
        ),
        "cli.account" => (
            "Ativa um perfil de conta isolado específico ao iniciar",
            "Activates a specific isolated account profile on launch",
        ),
        "cli.reset_lock" => (
            "Remove/desativa o bloqueio do aplicativo (App Lock) e senhas de conversas",
            "Removes/disables the App Lock and chat passwords",
        ),
        "cli.safe_mode" => (
            "Desativa injeção de CSS/JS/Content Filters customizados",
            "Disables custom CSS/JS/Content Filter injection",
        ),
        "cli.disable_dmabuf" => (
            "Define WEBKIT_DISABLE_DMABUF_RENDERER=1 antes de iniciar GTK/WebKit",
            "Sets WEBKIT_DISABLE_DMABUF_RENDERER=1 before starting GTK/WebKit",
        ),
        "cli.quit" => (
            "Solicita o encerramento de uma instância já em execução",
            "Asks a running instance to quit",
        ),
        "cli.url" => (
            "URL opcional do Instagram para abrir",
            "Optional Instagram URL to open",
        ),
        "cli.value_account_id" => ("ID", "ID"),
        "cli.value_url" => ("URL", "URL"),
        "cli.quit_sent" => (
            "comando --quit enviado para a instância em execução",
            "--quit command sent to the running instance",
        ),
        "cli.quit_no_instance" => (
            "nenhuma instância ativa respondeu a --quit: {e}",
            "no active instance answered --quit: {e}",
        ),
        "cli.delegated" => (
            "ativação delegada para a instância já aberta do InstaFast Plus",
            "activation delegated to the already-open InstaFast Plus instance",
        ),
        "cli.instance_failed" => (
            "não foi possível garantir instância única: {e}",
            "could not acquire single instance lock: {e}",
        ),
        "cli.reset_lock_done" => (
            "App Lock e senhas de conversas redefinidos via --reset-lock",
            "App Lock and chat passwords reset via --reset-lock",
        ),
        "cli.account_not_found" => (
            "--account {id} não encontrada: {e}",
            "--account {id} not found: {e}",
        ),
        "cli.dmabuf_enabled" => (
            "WEBKIT_DISABLE_DMABUF_RENDERER=1 ativado",
            "WEBKIT_DISABLE_DMABUF_RENDERER=1 enabled",
        ),
        "cli.guards_applied" => (
            "Guards de vídeo/gráficos aplicados: {v}",
            "Video/graphics guards applied: {v}",
        ),

        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unfollow_i18n_keys_exist_in_pt_br_and_en() {
        const KEYS: &[&str] = &[
            "uf.drawer_title",
            "uf.sync_btn",
            "uf.sync_tooltip",
            "uf.sync_cancel",
            "uf.sync_in_progress",
            "uf.sync_cancelled",
            "uf.sync_incomplete_warn",
            "uf.tab_unfollows",
            "uf.tab_nonrec",
            "uf.auto_title",
            "uf.profile_safe",
            "uf.profile_balanced",
            "uf.profile_turbo",
            "uf.profile_risky",
            "uf.limit_all",
            "uf.limit_50",
            "uf.limit_100",
            "uf.limit_150",
            "uf.limit_200",
            "uf.rate_limit_guidance",
            "uf.btn_start",
            "uf.btn_resume_queue",
            "uf.btn_pause",
            "uf.btn_continue",
            "uf.btn_stop",
            "uf.btn_stopping",
            "uf.btn_retry_failed",
            "uf.btn_clear_queue",
            "uf.btn_load_more",
            "uf.btn_unfollow",
            "uf.btn_protect",
            "uf.btn_protected",
            "uf.stat_removed",
            "uf.stat_skipped",
            "uf.stat_failed",
            "uf.stat_remaining",
            "uf.stat_last_hour",
            "uf.stat_last_24h",
            "uf.stat_speed",
            "uf.stat_eta",
            "uf.stat_pending",
            "uf.state_running",
            "uf.state_paused",
            "uf.state_cooldown",
            "uf.state_stopped",
            "uf.state_completed",
            "uf.state_halted_limit",
            "uf.state_halted_auth",
            "uf.state_halted_error",
            "uf.cooldown_banner",
            "uf.halt_hard_block",
            "uf.halt_checkpoint",
            "uf.halt_auth",
            "uf.batch_busy",
            "uf.queue_cleared",
            "uf.queue_retried",
            "uf.no_eligible",
            "uf.log_title",
            "uf.log_empty",
            "uf.log_clear",
            "uf.filter_placeholder",
            "uf.check_placeholder",
            "uf.check_btn",
            "uf.empty_unfollows",
            "uf.empty_nonrec",
            "uf.empty_nonrec_filter",
            "uf.row_protected",
            "uf.row_nonrec",
        ];

        for key in KEYS {
            let pt = t_opt(Language::PtBr, key).unwrap_or_else(|| panic!("missing pt-BR: {key}"));
            let en = t_opt(Language::En, key).unwrap_or_else(|| panic!("missing en: {key}"));
            assert!(!pt.trim().is_empty(), "empty pt-BR for {key}");
            assert!(!en.trim().is_empty(), "empty en for {key}");
        }
    }

    /// The CLI strings (console command line) must follow the language switcher.
    #[test]
    fn cli_keys_exist_in_pt_br_and_en() {
        for key in [
            "cli.about",
            "cli.demo",
            "cli.account",
            "cli.reset_lock",
            "cli.safe_mode",
            "cli.disable_dmabuf",
            "cli.quit",
            "cli.url",
            "cli.value_account_id",
            "cli.value_url",
            "cli.quit_sent",
            "cli.quit_no_instance",
            "cli.delegated",
            "cli.instance_failed",
            "cli.reset_lock_done",
            "cli.account_not_found",
            "cli.dmabuf_enabled",
            "cli.guards_applied",
        ] {
            let pt = t_opt(Language::PtBr, key).unwrap_or_else(|| panic!("missing pt-BR: {key}"));
            let en = t_opt(Language::En, key).unwrap_or_else(|| panic!("missing en: {key}"));
            assert!(!pt.trim().is_empty(), "empty pt-BR for {key}");
            assert!(!en.trim().is_empty(), "empty en for {key}");
        }
    }
}
