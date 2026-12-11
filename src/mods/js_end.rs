//! DocumentEnd JavaScript engine (`UserScriptInjectionTime::End`).
//!
//! Injects download buttons & triple-tap download gesture for all Instagram
//! media types, Profile & Followers helpers (Follows You badge, max-res avatar
//! zoom lightbox, Copy Bio/Username, Unfollow Tracker sync), UI & Gesture
//! guards (disable double-tap like, disable camera/direct swipe, long-press
//! zoom, hidden/locked chat masking), Media Playback controls (progress bar,
//! -5s/+5s seek, Reels audio unmuted, Stories autoplay/no-auto-advance, hover
//! media preview), and Text & Communication tools (copy comments/captions,
//! inline translate, clickable comment links, external link IPC, forward
//! message helper).

use crate::core::config::AppConfig;

pub(crate) const SPONSORED_DETECTION: &str = include_str!("sponsored.js");

fn escape_json_for_js(raw: String) -> String {
    raw.replace("</", "<\\/")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

/// Builds the DocumentEnd ES2022 script for `config` and `session_nonce`.
pub fn build_js_end(config: &AppConfig, session_nonce: &str) -> String {
    let fallback_cfg =
        escape_json_for_js(serde_json::to_string(config).unwrap_or_else(|_| "{}".to_owned()));
    let nonce_json = escape_json_for_js(
        serde_json::to_string(session_nonce).unwrap_or_else(|_| "\"\"".to_owned()),
    );

    format!(
        r###"// InstaFast Plus DocumentEnd Engine
(function () {{
  "use strict";
  if (window.__instafastEndLoaded) return;
  Object.defineProperty(window, "__instafastEndLoaded", {{
    value: true,
    enumerable: false,
    configurable: false
  }});

  const FALLBACK_CONFIG = {fallback_cfg};
  const FALLBACK_NONCE = {nonce_json};
  const IS_DEMO_SANDBOX = location.protocol === "instafast:";

  const bridge = window.__instafastBridge || {{
    getConfig: function () {{ return FALLBACK_CONFIG; }},
    send: function (event) {{
      try {{
        const h = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.instafast;
        if (h && typeof h.postMessage === "function") {{
          h.postMessage(JSON.stringify({{ nonce: FALLBACK_NONCE, event }}));
        }}
      }} catch (_) {{}}
    }},
    bumpStat: function () {{}},
    markRead: function (tid) {{
      if (typeof window.__instafastMarkRead === "function") window.__instafastMarkRead(tid);
    }},
    captureViewOnce: function () {{}},
    hasRustHandler: function () {{
      return Boolean(
        window.webkit &&
        window.webkit.messageHandlers &&
        window.webkit.messageHandlers.instafast &&
        typeof window.webkit.messageHandlers.instafast.postMessage === "function"
      );
    }},
    nativeFetch: function () {{
      return window.fetch.apply(window, arguments);
    }},
    getPolarisSessionMeta: function () {{
      return {{
        fbDtsg: "",
        lsd: "",
        rolloutHash: "",
        wwwClaim: "",
        asbdId: "359341",
        csrfToken: "",
        navChain: "",
        webSessionId: "",
        unfollowDocId: "",
        unfollowFriendlyName: "",
        unfollowBaseParams: null
      }};
    }},
    updateWwwClaim: function () {{}},
    getViewOnceForThread: function () {{ return []; }},
    getViewOnceByMessageId: function () {{ return null; }},
    getViewOnceStatusForThread: function () {{ return null; }},
    recordViewOnceItem: function () {{}},
    getThreadAliases: function (tid) {{ return tid ? [String(tid)] : []; }},
    scanSjsScripts: function () {{ return 0; }},
    inspectHtmlForSjsScripts: function () {{ return 0; }},
    inspectPayloadForMessages: function () {{}},
    replayLiveThreadQuery: function () {{ return Promise.resolve({{ ok: false, reason: "no_bridge" }}); }},
    requestViewOnceOpen: function () {{ return false; }},
    requestViewOnceResolve: function () {{
      return Promise.resolve({{ request_id: "", thread_id: "", items: [], source: "unavailable", mobile_fallback_available: false, error: null }});
    }},
    hasRecentUnimplementedDelta: function () {{ return false; }},
    isChatUnlocked: function () {{ return false; }},
    onConfig: function () {{}},
    onTranslation: function () {{}},
    onChatUnlocked: function () {{}},
    onDownloadStatus: function () {{}},
    onSyncFollowers: function () {{}},
    onCancelFollowersSync: function () {{}},
    onSyncTargetFollowers: function () {{}},
    onCancelTargetFollowersSync: function () {{}},
    onUnfollowUsers: function () {{}},
    onPauseAutoUnfollow: function () {{}},
    onResumeAutoUnfollow: function () {{}},
    onStopAutoUnfollow: function () {{}},
    onViewOnceStatus: function () {{}},
    onViewOnceUpdate: function () {{}}
  }};

  const pendingTranslations = new Map();
  let toastTimer = null;
  let previewEl = null;

  // Crisp 2px-stroke Instagram-style inline SVG icons
  const IG_ICONS = {{
    download: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12"/><path d="M7 10l5 5 5-5"/><path d="M5 20h14"/></svg>',
    download_lg: '<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 4v11"/><path d="M7.5 10.5 12 15l4.5-4.5"/><path d="M5 19.5h14"/></svg>',
    download_md: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3v12"/><path d="M7 10l5 5 5-5"/><path d="M5 20h14"/></svg>',
    download_music: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 17V6l10-2v9"/><circle cx="6.5" cy="17.5" r="2.5"/><path d="M17 15v6"/><path d="M14.5 18.5 17 21l2.5-2.5"/></svg>',
    copy: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="11" height="11" rx="2.5"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>',
    translate: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/><path d="M12 3a13 13 0 0 1 0 18M12 3a13 13 0 0 0 0 18"/></svg>',
    forward: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 4.5 10.6 14.9"/><path d="M21 4.5 14.3 20.5 10.6 14.9 3.5 11.2 21 4.5Z"/></svg>',
    lock: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="10" rx="2.5"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>',
    check: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12.5 9.5 18 20 6.5"/></svg>',
    check_double: '<svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 13l4.5 4.5L16 8"/><path d="M11.5 15l2 2L22 8.5"/></svg>',
    check_double_sm: '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 13l4.5 4.5L16 8"/><path d="M11.5 15l2 2L22 8.5"/></svg>',
    eye: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/></svg>'
  }};

  function setButtonIconLabel(btn, iconKey, label) {{
    btn.innerHTML = IG_ICONS[iconKey] || "";
    btn.appendChild(document.createTextNode(label));
  }}

  function cfg() {{
    return bridge.getConfig() || FALLBACK_CONFIG;
  }}

  function tr(en, pt) {{
    const c = cfg();
    return c && (c.language === "pt_br" || c.language === "pt-BR") ? pt : en;
  }}

  function showToast(message) {{
    let el = document.getElementById("if-toast-banner");
    if (!el) {{
      el = document.createElement("div");
      el.id = "if-toast-banner";
      el.className = "if-toast-banner";
      document.body.appendChild(el);
    }}
    el.textContent = String(message || "");
    el.style.display = "block";
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(function () {{
      el.style.display = "none";
    }}, 2600);
  }}

  function copyToClipboard(kind, text) {{
    const value = String(text || "").trim();
    if (!value) return;
    if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {{
      navigator.clipboard.writeText(value).catch(function () {{}});
    }}
    bridge.send({{ type: "copy_text", kind: kind, text: value }});
    showToast("Copiado (" + kind + ")");
  }}

  // ── Max-resolution media extraction ─────────────────────────────────────
  function resolveBestMediaUrl(el) {{
    if (!el) return "";
    const maxAttr = el.getAttribute("data-max-src") || el.getAttribute("data-hd-src");
    if (cfg().download_max_resolution && maxAttr) return maxAttr;

    if (el.tagName === "IMG") {{
      if (cfg().download_max_resolution && el.srcset) {{
        const candidates = el.srcset.split(",").map(function (part) {{
          const segs = part.trim().split(/\s+/);
          const url = segs[0] || "";
          const w = parseInt((segs[1] || "0").replace(/[^0-9]/g, ""), 10) || 0;
          return {{ url, w }};
        }}).sort(function (a, b) {{ return b.w - a.w; }});
        if (candidates[0] && candidates[0].url) return candidates[0].url;
      }}
      return el.currentSrc || el.src || "";
    }}
    if (el.tagName === "VIDEO" || el.tagName === "AUDIO") {{
      const source = el.querySelector("source");
      return el.currentSrc || el.src || (source && source.src) || "";
    }}
    return el.getAttribute("href") || "";
  }}

  function isDownloadEnabledForType(mediaType) {{
    const c = cfg();
    switch (mediaType) {{
      case "feed_photo": return !!c.download_feed_photos;
      case "feed_video": return !!c.download_feed_videos;
      case "reel": return !!c.download_reels;
      case "story": return !!c.download_stories;
      case "story_music": return !!c.download_stories_with_music;
      case "highlight": return !!c.download_highlights;
      case "igtv": return !!c.download_igtv;
      case "profile_pic": return !!c.download_profile_pics;
      case "carousel": return !!c.download_carousels;
      case "direct_media": return !!c.download_direct_media;
      case "audio_message": return !!c.download_audio_messages;
      case "view_once": return !!c.anti_view_once_download;
      default: return true;
    }}
  }}

  function triggerDownload(opts) {{
    if (!opts || !opts.url) return;
    if (!isDownloadEnabledForType(opts.mediaType)) return;
    bridge.send({{
      type: "download_media",
      url: String(opts.url),
      media_type: String(opts.mediaType || "feed_photo"),
      filename_hint: opts.filenameHint || null,
      audio_url: opts.audioUrl || null,
      username: opts.username || null,
      max_resolution: !!cfg().download_max_resolution
    }});
    showToast("Download started (" + opts.mediaType + (opts.source ? " \u00b7 " + opts.source : "") + ")");
  }}

  // ── Lightbox for Photos, Videos, Profile Pic Zoom & Disappearing Media ──
  function isLikelyVideoMedia(url, mediaType) {{
    if (mediaType === "video" || mediaType === "feed_video" || mediaType === "reel" || mediaType === "igtv") {{
      return true;
    }}
    return /\.(mp4|webm|m4v)(\?|$)/i.test(String(url || ""));
  }}

  function openMediaLightbox(url, caption, allowDownload, mediaType, forceVideo) {{
    if (!url) return;
    const existing = document.getElementById("if-lightbox");
    if (existing) {{
      if (typeof existing.__ifClose === "function") existing.__ifClose();
      else existing.remove();
    }}

    const box = document.createElement("div");
    box.id = "if-lightbox";
    box.className = "if-lightbox";
    box.setAttribute("data-if-injected", "lightbox");

    function closeLightbox() {{
      document.removeEventListener("keydown", onKeyDown, true);
      if (box.parentNode) box.remove();
    }}
    function onKeyDown(e) {{
      if (e.key === "Escape") {{
        e.preventDefault();
        e.stopPropagation();
        closeLightbox();
      }}
    }}
    box.__ifClose = closeLightbox;
    document.addEventListener("keydown", onKeyDown, true);
    box.addEventListener("click", function (e) {{
      if (e.target === box) closeLightbox();
    }});

    let currentMediaUrl = url;
    let mediaNode = null;
    const renderAsVideo = Boolean(forceVideo) || isLikelyVideoMedia(url, mediaType);
    if (renderAsVideo) {{
      const vid = document.createElement("video");
      vid.src = url;
      vid.controls = true;
      vid.autoplay = true;
      vid.playsInline = true;
      vid.style.maxWidth = "90vw";
      vid.style.maxHeight = "82vh";
      vid.style.borderRadius = "12px";
      vid.style.background = "#000000";
      vid.style.boxShadow = "0 20px 60px rgba(0, 0, 0, 0.75)";
      mediaNode = vid;
      box.appendChild(vid);
    }} else {{
      const img = document.createElement("img");
      img.src = url;
      img.alt = caption || "Zoom";
      mediaNode = img;
      box.appendChild(img);
    }}
    box.__ifSetMediaUrl = function (nextUrl) {{
      if (!nextUrl || nextUrl === currentMediaUrl) return;
      currentMediaUrl = nextUrl;
      if (mediaNode) mediaNode.src = nextUrl;
    }};

    const bar = document.createElement("div");
    bar.style.display = "flex";
    bar.style.gap = "10px";

    if (allowDownload) {{
      const dl = document.createElement("button");
      dl.type = "button";
      dl.className = "if-dl-btn if-dl-btn-primary";
      setButtonIconLabel(dl, "download", tr("Download max resolution", "Baixar em resolução máxima"));
      dl.addEventListener("click", function () {{
        const dlMediaType =
          mediaType === "view_once"
            ? "view_once"
            : (mediaType || (renderAsVideo ? "feed_video" : "profile_pic"));
        triggerDownload({{ url: currentMediaUrl, mediaType: dlMediaType, filenameHint: caption }});
      }});
      bar.appendChild(dl);
    }}

    const closeBtn = document.createElement("button");
    closeBtn.type = "button";
    closeBtn.className = "if-dl-btn";
    closeBtn.textContent = "Fechar";
    closeBtn.addEventListener("click", closeLightbox);
    bar.appendChild(closeBtn);

    box.appendChild(bar);
    document.body.appendChild(box);
    return box;
  }}

  function openImageLightbox(url, caption, allowDownload, mediaType) {{
    return openMediaLightbox(url, caption, allowDownload, mediaType, false);
  }}

  // ── Live Instagram media resolution & Polaris API helpers ───────────────
  const IG_APP_ID = "936619743392459";
  const DEFAULT_ASBD_ID = "359341";
  let cachedWwwClaim = "";

  function getCookie(name) {{
    const m = (document.cookie || "").match(new RegExp("(?:^|;\\s*)" + name + "=([^;]*)"));
    return m ? decodeURIComponent(m[1]) : "";
  }}

  function getPolarisMeta() {{
    try {{
      if (typeof bridge.getPolarisSessionMeta === "function") {{
        return bridge.getPolarisSessionMeta() || {{}};
      }}
    }} catch (_) {{}}
    return {{}};
  }}

  function getCsrfToken(meta) {{
    const fromCookie = getCookie("csrftoken");
    if (fromCookie) return fromCookie;
    return meta && meta.csrfToken ? String(meta.csrfToken) : "";
  }}

  function getWwwClaim(meta) {{
    if (cachedWwwClaim && cachedWwwClaim !== "0") return cachedWwwClaim;
    if (meta && meta.wwwClaim && meta.wwwClaim !== "0") return String(meta.wwwClaim);
    try {{
      if (typeof sessionStorage !== "undefined" && sessionStorage && typeof sessionStorage.getItem === "function") {{
        const sc = sessionStorage.getItem("www-claim-v2");
        if (sc) return String(sc);
      }}
    }} catch (_) {{}}
    try {{
      if (typeof localStorage !== "undefined" && localStorage && typeof localStorage.getItem === "function") {{
        const lc = localStorage.getItem("www-claim-v2");
        if (lc) return String(lc);
      }}
    }} catch (_) {{}}
    return "0";
  }}

  function syncWwwClaimFromResponse(resp) {{
    try {{
      if (resp && resp.headers && typeof resp.headers.get === "function") {{
        const claim = resp.headers.get("x-ig-set-www-claim");
        if (claim && String(claim).trim()) {{
          cachedWwwClaim = String(claim).trim();
          if (typeof bridge.updateWwwClaim === "function") {{
            bridge.updateWwwClaim(cachedWwwClaim);
          }}
          try {{
            if (typeof sessionStorage !== "undefined" && sessionStorage && typeof sessionStorage.setItem === "function") {{
              sessionStorage.setItem("www-claim-v2", cachedWwwClaim);
            }}
          }} catch (_) {{}}
        }}
      }}
    }} catch (_) {{}}
  }}

  function apiFetch(url, init) {{
    const fn = typeof bridge.nativeFetch === "function" ? bridge.nativeFetch : window.fetch.bind(window);
    return fn(url, init);
  }}

  function igApiHeaders(extra) {{
    const meta = getPolarisMeta();
    const csrf = getCsrfToken(meta);
    const ajax = meta && meta.rolloutHash ? String(meta.rolloutHash) : "1";
    const asbd = meta && meta.asbdId ? String(meta.asbdId) : DEFAULT_ASBD_ID;
    const claim = getWwwClaim(meta);
    const touchPoints =
      typeof navigator !== "undefined" && navigator && typeof navigator.maxTouchPoints === "number"
        ? String(navigator.maxTouchPoints)
        : "0";
    const h = {{
      "Accept": "*/*",
      "X-IG-App-ID": IG_APP_ID,
      "X-ASBD-ID": asbd,
      "X-Instagram-AJAX": ajax,
      "X-IG-WWW-Claim": claim,
      "X-Requested-With": "XMLHttpRequest",
      "X-IG-Max-Touch-Points": touchPoints
    }};
    if (csrf) h["X-CSRFToken"] = csrf;
    if (meta && meta.webSessionId) h["X-Web-Session-ID"] = String(meta.webSessionId);
    if (extra && typeof extra === "object") {{
      Object.assign(h, extra);
    }}
    return h;
  }}

  function computeJazoest(token) {{
    const s = String(token || "");
    if (!s) return "";
    let sum = 0;
    for (let i = 0; i < s.length; i++) {{
      sum += s.charCodeAt(i);
    }}
    return "2" + String(sum);
  }}

  function buildPolarisDestroyBody(pk, meta) {{
    const m = meta || getPolarisMeta();
    const params = new URLSearchParams();
    params.set("user_id", String(pk));
    params.set("container_module", "profile");
    const csrf = getCsrfToken(m);
    if (m && m.fbDtsg) {{
      params.set("fb_dtsg", String(m.fbDtsg));
    }}
    const jazoestSeed = m && m.fbDtsg ? String(m.fbDtsg) : csrf;
    const jazoest = computeJazoest(jazoestSeed);
    if (jazoest) {{
      params.set("jazoest", jazoest);
    }}
    if (m && m.navChain) {{
      params.set("nav_chain", String(m.navChain));
    }}
    return params.toString();
  }}

  async function parseIgJsonResponse(resp) {{
    syncWwwClaimFromResponse(resp);
    if (!resp) {{
      return {{
        ok: false,
        status: 0,
        redirect: false,
        authRequired: false,
        isHtml: false,
        retryAfterSecs: null,
        payload: null,
        rawText: ""
      }};
    }}

    const status = Number(resp.status) || 0;
    if (resp.type === "opaqueredirect" || (status >= 300 && status < 400)) {{
      return {{
        ok: false,
        status: status || 302,
        redirect: true,
        authRequired: true,
        isHtml: false,
        retryAfterSecs: null,
        payload: null,
        rawText: ""
      }};
    }}

    let retryAfterSecs = null;
    try {{
      const ra = resp.headers && typeof resp.headers.get === "function" ? resp.headers.get("retry-after") : null;
      if (ra && /^\d+$/.test(String(ra).trim())) {{
        retryAfterSecs = parseInt(String(ra).trim(), 10);
      }}
    }} catch (_) {{}}

    let ct = "";
    try {{
      ct = (resp.headers && typeof resp.headers.get === "function" ? resp.headers.get("content-type") : "") || "";
    }} catch (_) {{}}
    const lowerCt = String(ct).toLowerCase();

    let rawText = "";
    try {{
      rawText = await resp.text();
    }} catch (_) {{
      rawText = "";
    }}
    const cleaned = String(rawText || "").replace(/^\s*for\s*\(\s*;\s*;\s*\)\s*;\s*/, "").trim();
    const isHtml =
      lowerCt.indexOf("text/html") !== -1 ||
      cleaned.indexOf("<!DOCTYPE") === 0 ||
      cleaned.indexOf("<!doctype") === 0 ||
      cleaned.indexOf("<html") === 0 ||
      cleaned.indexOf("<HTML") === 0;

    if (isHtml) {{
      const explicitLoginHtml = /accounts\/login|login_required/i.test(cleaned);
      const hasSessionCookie = Boolean(getCookie("ds_user_id"));
      const authHtml =
        status === 401 ||
        explicitLoginHtml ||
        (status === 200 && !hasSessionCookie) ||
        (status === 403 && !hasSessionCookie);
      return {{
        ok: false,
        status: status,
        redirect: false,
        authRequired: status !== 404 && authHtml,
        isHtml: true,
        retryAfterSecs: retryAfterSecs,
        payload: null,
        rawText: cleaned
      }};
    }}

    let payload = null;
    const jsonLikeCt =
      !lowerCt ||
      lowerCt.indexOf("json") !== -1 ||
      lowerCt.indexOf("javascript") !== -1 ||
      lowerCt.indexOf("text/plain") !== -1;
    if (jsonLikeCt && cleaned && (cleaned[0] === "{{" || cleaned[0] === "[")) {{
      try {{
        payload = JSON.parse(cleaned);
      }} catch (_) {{
        payload = null;
      }}
    }}

    return {{
      ok: Boolean(resp.ok),
      status: status,
      redirect: false,
      authRequired: false,
      isHtml: false,
      retryAfterSecs: retryAfterSecs,
      payload: payload,
      rawText: cleaned
    }};
  }}

  function extractIgErrorDetail(parsed, fallbackMsg) {{
    const p = parsed && parsed.payload;
    if (p && typeof p === "object") {{
      const parts = [];
      if (typeof p.feedback_title === "string" && p.feedback_title.trim()) {{
        parts.push(p.feedback_title.trim());
      }}
      if (typeof p.feedback_message === "string" && p.feedback_message.trim()) {{
        parts.push(p.feedback_message.trim());
      }}
      if (parts.length > 0) return parts.join(": ");
      if (typeof p.message === "string" && p.message.trim()) {{
        return p.message.trim();
      }}
      if (Array.isArray(p.errors) && p.errors[0] && p.errors[0].message) {{
        return String(p.errors[0].message);
      }}
      if (typeof p.error_type === "string" && p.error_type.trim()) {{
        return p.error_type.trim();
      }}
    }}
    return fallbackMsg || ("HTTP " + (parsed ? parsed.status : 0));
  }}

  function classifyIgFailure(parsed, fallbackMsg) {{
    const status = parsed ? parsed.status : 0;
    const p = parsed && parsed.payload && typeof parsed.payload === "object" ? parsed.payload : null;
    const rawMsg =
      (p && typeof p.message === "string" && p.message) ||
      (p && Array.isArray(p.errors) && p.errors[0] && typeof p.errors[0].message === "string"
        ? p.errors[0].message
        : "") ||
      "";
    const lowerMsg = rawMsg.toLowerCase();
    const feedbackMsg = p && typeof p.feedback_message === "string" ? p.feedback_message : "";
    const lowerFeedback = feedbackMsg.toLowerCase();
    const errorType = p && typeof p.error_type === "string" ? p.error_type.toLowerCase() : "";
    const detail = extractIgErrorDetail(
      parsed,
      fallbackMsg || tr("HTTP failure " + status, "Falha HTTP " + status)
    );

    const hasSessionCookie = Boolean(getCookie("ds_user_id"));

    if (
      lowerMsg === "checkpoint_required" ||
      lowerMsg === "challenge_required" ||
      lowerMsg.indexOf("checkpoint_required") !== -1 ||
      lowerMsg.indexOf("challenge_required") !== -1 ||
      errorType.indexOf("checkpoint") !== -1 ||
      errorType.indexOf("challenge") !== -1 ||
      (p && (Boolean(p.checkpoint_url) || p.challenge != null || p.lock === true))
    ) {{
      return {{
        outcome: "checkpoint",
        error: detail || tr("Security verification requested by Instagram.", "Verificação de segurança solicitada pelo Instagram."),
        retryAfterSecs: null
      }};
    }}

    if (
      lowerMsg === "feedback_required" ||
      lowerMsg.indexOf("feedback_required") !== -1 ||
      (p && (p.feedback_required === true || p.spam === true || Boolean(p.feedback_title) || Boolean(p.feedback_message)))
    ) {{
      return {{
        outcome: "hard_block",
        error: detail || tr("Instagram action block (feedback_required).", "Bloqueio de ação do Instagram (feedback_required)."),
        retryAfterSecs: null
      }};
    }}

    if (
      status === 429 ||
      lowerMsg.indexOf("please wait") !== -1 ||
      lowerMsg.indexOf("try again later") !== -1 ||
      lowerMsg.indexOf("too many requests") !== -1 ||
      lowerMsg.indexOf("rate limit") !== -1 ||
      lowerFeedback.indexOf("please wait") !== -1
    ) {{
      return {{
        outcome: "soft_rate_limit",
        error: detail || tr("Instagram temporary rate limit (HTTP 429).", "Limite temporário do Instagram (HTTP 429)."),
        retryAfterSecs: parsed ? parsed.retryAfterSecs : null
      }};
    }}

    const explicitLoginMsg =
      lowerMsg === "login_required" ||
      lowerMsg.indexOf("login_required") !== -1 ||
      lowerMsg.indexOf("user_has_logged_out") !== -1 ||
      (p && (p.require_login === true || p.login_required === true));

    if (
      explicitLoginMsg ||
      status === 401 ||
      (parsed && (parsed.redirect || parsed.authRequired)) ||
      (status === 403 && !hasSessionCookie)
    ) {{
      return {{
        outcome: "auth_required",
        error: detail || tr("Session expired or Instagram login required.", "Sessão expirada ou login necessário no Instagram."),
        retryAfterSecs: null
      }};
    }}

    if (status === 403) {{
      return {{
        outcome: "error",
        error: detail || tr("Rejected by Instagram (HTTP 403).", "Recusado pelo Instagram (HTTP 403)."),
        retryAfterSecs: null
      }};
    }}

    if (
      lowerMsg.indexOf("previous_following_error") !== -1 ||
      errorType.indexOf("previous_following") !== -1
    ) {{
      return {{
        outcome: "already_unfollowed",
        error: detail || tr("Account was already unfollowed.", "Conta já não era seguida."),
        retryAfterSecs: null
      }};
    }}

    if (
      status === 404 ||
      lowerMsg.indexOf("user not found") !== -1 ||
      lowerMsg.indexOf("not found") !== -1
    ) {{
      return {{
        outcome: "not_found",
        error: detail || tr("Account not found or deactivated.", "Conta não encontrada ou desativada."),
        retryAfterSecs: null
      }};
    }}

    return {{
      outcome: "error",
      error: detail || tr("HTTP failure " + status, "Falha HTTP " + status),
      retryAfterSecs: null
    }};
  }}

  function pickLargestVisibleImage(root) {{
    const imgs = Array.from((root || document).querySelectorAll("img"));
    const vh = window.innerHeight || 800;
    const vw = window.innerWidth || 1200;
    let best = null;
    let bestScore = -1;
    for (let i = 0; i < imgs.length; i++) {{
      const img = imgs[i];
      const r = img.getBoundingClientRect();
      if (r.width < 120 || r.height < 120) continue;
      if (r.bottom < 0 || r.top > vh || r.right < 0 || r.left > vw) continue;
      const src = img.currentSrc || img.src || "";
      if (!src) continue;
      const cx = Math.abs((r.left + r.right) / 2 - vw / 2);
      const cy = Math.abs((r.top + r.bottom) / 2 - vh / 2);
      const area = r.width * r.height;
      const score = area - (cx + cy) * 150;
      if (score > bestScore) {{
        bestScore = score;
        best = img;
      }}
    }}
    return best;
  }}

  function extractShortcodeFromElement(el) {{
    if (el) {{
      const links = el.querySelectorAll('a[href*="/p/"], a[href*="/reel/"], a[href*="/reels/"], a[href*="/tv/"]');
      for (let i = 0; i < links.length; i++) {{
        const href = links[i].getAttribute("href") || "";
        const m = /\/(?:p|reel|reels|tv)\/([A-Za-z0-9_-]+)/.exec(href);
        if (m && m[1]) return m[1];
      }}
    }}
    const pm = /\/(?:p|reel|reels|tv)\/([A-Za-z0-9_-]+)/.exec(location.pathname);
    return pm && pm[1] ? pm[1] : null;
  }}

  function lookupHydrationVideo(shortcode) {{
    if (!shortcode) return null;
    const scripts = document.querySelectorAll('script[type="application/json"]');
    for (let i = 0; i < scripts.length; i++) {{
      const txt = scripts[i].textContent || "";
      if (txt.indexOf(shortcode) === -1 || txt.indexOf("video_versions") === -1) continue;
      const m = /"video_versions"\s*:\s*\[\s*\{{[^}}]*?"url"\s*:\s*"([^"]+)"/.exec(txt);
      if (m && m[1]) {{
        try {{ return JSON.parse('"' + m[1] + '"'); }} catch (_) {{ return m[1].replace(/\\\//g, "/"); }}
      }}
    }}
    return null;
  }}

  function extractCarouselItemsFromNode(item) {{
    const out = [];
    if (!item) return out;
    if (Array.isArray(item.carousel_media)) {{
      for (let i = 0; i < item.carousel_media.length; i++) {{
        const slide = item.carousel_media[i];
        if (!slide) continue;
        const vUrl = (slide.video_versions && slide.video_versions[0] && slide.video_versions[0].url) || slide.video_url || null;
        const iUrl = (slide.image_versions2 && slide.image_versions2.candidates && slide.image_versions2.candidates[0] && slide.image_versions2.candidates[0].url) || slide.display_url || null;
        if (vUrl || iUrl) {{
          out.push({{ url: vUrl || iUrl, isVideo: Boolean(vUrl) }});
        }}
      }}
    }} else if (item.edge_sidecar_to_children && Array.isArray(item.edge_sidecar_to_children.edges)) {{
      const edges = item.edge_sidecar_to_children.edges;
      for (let i = 0; i < edges.length; i++) {{
        const node = edges[i] && edges[i].node;
        if (!node) continue;
        const vUrl = node.video_url || null;
        const iUrl = node.display_url || null;
        if (vUrl || iUrl) {{
          out.push({{ url: vUrl || iUrl, isVideo: Boolean(node.is_video || vUrl) }});
        }}
      }}
    }}
    return out;
  }}

  async function resolveShortcodeMedia(shortcode, requireCarousel) {{
    if (!shortcode) return null;
    const reg = window.__instafastMediaRegistry;
    if (reg && reg.has(shortcode)) {{
      const cached = reg.get(shortcode);
      if (!requireCarousel || (cached && Array.isArray(cached.carouselItems) && cached.carouselItems.length > 0)) {{
        return cached;
      }}
    }}
    if (!requireCarousel) {{
      const hydUrl = lookupHydrationVideo(shortcode);
      if (hydUrl) {{
        return {{ videoUrl: hydUrl, imageUrl: null, audioUrl: null, username: null, carouselItems: [] }};
      }}
    }}
    try {{
      const resp = await fetch("/p/" + encodeURIComponent(shortcode) + "/?__a=1&__d=dis", {{
        credentials: "include",
        headers: igApiHeaders()
      }});
      if (!resp.ok) return null;
      const data = await resp.json();
      const item =
        (data && data.items && data.items[0]) ||
        (data && data.graphql && data.graphql.shortcode_media) ||
        null;
      if (!item) return null;
      const videoUrl =
        (item.video_versions && item.video_versions[0] && item.video_versions[0].url) ||
        item.video_url ||
        null;
      const imageUrl =
        (item.image_versions2 && item.image_versions2.candidates && item.image_versions2.candidates[0] && item.image_versions2.candidates[0].url) ||
        item.display_url ||
        null;
      const username = (item.user && item.user.username) || (item.owner && item.owner.username) || null;
      const carouselItems = extractCarouselItemsFromNode(item);
      return {{
        videoUrl: videoUrl,
        imageUrl: imageUrl,
        audioUrl: null,
        username: username,
        carouselItems: carouselItems
      }};
    }} catch (_) {{
      return null;
    }}
  }}

  // Story pks exceed 2^53, so JSON-number pks lose precision in JSON.parse and
  // string equality against the URL pk can silently fail. Leading digits stay
  // intact after rounding, so fall back to a 14-digit prefix comparison.
  function storyPkMatches(pk, rawId, storyPk) {{
    if (!storyPk) return false;
    const p = String(pk === undefined || pk === null ? "" : pk);
    const idPk = String(rawId === undefined || rawId === null ? "" : rawId).split("_")[0];
    if (p === storyPk || idPk === storyPk) return true;
    return p.length >= 14 && storyPk.length >= 14 && p.slice(0, 14) === storyPk.slice(0, 14);
  }}

  // The story viewer opens a user's reel on the oldest item newer than the
  // reel's last seen timestamp (its oldest item when everything was already
  // seen). Resolves that story from registry entries alone, which keeps pk-less
  // viewer URLs (the reel's opening segment) downloadable.
  function resolveRegistryStoryOpen(reg, username) {{
    if (!reg || !username) return null;
    const lower = username.toLowerCase();
    const seenKey = lower + ":reel_seen";
    const seenAt = reg.has(seenKey) ? (Number(reg.get(seenKey)) || 0) : 0;
    let oldestUnseen = null;
    let oldestUnseenTaken = 0;
    let oldestAny = null;
    let oldestAnyTaken = 0;
    for (const value of reg.values()) {{
      if (!value || typeof value !== "object") continue;
      if (value.mediaType !== "story" && value.mediaType !== "story_music") continue;
      if (!value.username || value.username.toLowerCase() !== lower) continue;
      if (!(value.videoUrl || value.imageUrl)) continue;
      const taken = Number(value.takenAt) || 0;
      if (taken <= 0) continue;
      if (!oldestAny || taken < oldestAnyTaken) {{
        oldestAny = value;
        oldestAnyTaken = taken;
      }}
      if (taken > seenAt && (!oldestUnseen || taken < oldestUnseenTaken)) {{
        oldestUnseen = value;
        oldestUnseenTaken = taken;
      }}
    }}
    return oldestUnseen || oldestAny;
  }}

  async function resolveActiveStoryMedia(wantMusic) {{
    const pathParts = location.pathname.split("/").filter(Boolean);
    const isUserStory = pathParts[0] === "stories" && pathParts[1] && pathParts[1] !== "highlights";
    const username = isUserStory ? pathParts[1] : null;
    // Story viewer URLs carry the current media id (/stories/user/<pk>/), which
    // lets us resolve the exact story on screen instead of the newest one.
    const storyPk = isUserStory && pathParts[2] && /^\d{{5,}}$/.test(pathParts[2]) ? pathParts[2] : null;

    const videos = Array.from(document.querySelectorAll("video")).filter(function (v) {{
      const r = v.getBoundingClientRect();
      return r.width > 120 && r.height > 120;
    }});
    const hasVideo = videos.length > 0;

    if (!hasVideo && !wantMusic) {{
      const img = pickLargestVisibleImage(document);
      if (img) {{
        const url = resolveBestMediaUrl(img);
        if (url && url.indexOf("blob:") !== 0) {{
          return {{ url: url, mediaType: "story", audioUrl: null, username: username, source: "dom_image" }};
        }}
      }}
    }}

    const reg = window.__instafastMediaRegistry;
    if (storyPk && reg) {{
      let exact = null;
      if (reg.has(storyPk)) exact = reg.get(storyPk);
      else if (reg.has("story:" + storyPk)) exact = reg.get("story:" + storyPk);
      if (!exact) {{
        // Registry keys may hold JSON-number pks rounded above 2^53; compare
        // leading digits within the same user's story entries as a fallback.
        for (const value of reg.values()) {{
          if (
            value && (value.mediaType === "story" || value.mediaType === "story_music") &&
            value.username && username &&
            value.username.toLowerCase() === username.toLowerCase() &&
            storyPkMatches(value.pk, value.idPk, storyPk)
          ) {{
            exact = value;
            break;
          }}
        }}
      }}
      if (exact) {{
        const url = exact.videoUrl || exact.imageUrl;
        if (url) {{
          return {{
            url: url,
            mediaType: wantMusic && exact.audioUrl ? "story_music" : "story",
            audioUrl: wantMusic ? exact.audioUrl : null,
            username: exact.username || username,
            source: "registry_pk"
          }};
        }}
      }}
    }}

    // Pk-less viewer URLs show the reel's opening segment: resolve it from
    // registry entries (oldest unseen, or oldest when everything was seen).
    if (username && !storyPk) {{
      const opening = resolveRegistryStoryOpen(reg, username);
      if (opening) {{
        const url = opening.videoUrl || opening.imageUrl;
        if (url) {{
          return {{
            url: url,
            mediaType: wantMusic && opening.audioUrl ? "story_music" : "story",
            audioUrl: wantMusic ? opening.audioUrl : null,
            username: opening.username || username,
            source: "registry_open"
          }};
        }}
      }}
    }}

    if (username) {{
      try {{
        const profResp = await fetch("/api/v1/users/web_profile_info/?username=" + encodeURIComponent(username), {{
          credentials: "include",
          headers: igApiHeaders()
        }});
        if (profResp.ok) {{
          const prof = await profResp.json();
          const uid = prof && prof.data && prof.data.user && prof.data.user.id;
          if (uid) {{
            const reelResp = await fetch("/api/v1/feed/reels_media/?reel_ids=" + encodeURIComponent(uid), {{
              credentials: "include",
              headers: igApiHeaders()
            }});
            if (reelResp.ok) {{
              const reelData = await reelResp.json();
              const reel = (reelData && reelData.reels && reelData.reels[uid]) ||
                (reelData && reelData.reels_media && reelData.reels_media[0]);
              const items = reel && Array.isArray(reel.items) ? reel.items : [];
              let item = null;
              for (let i = 0; i < items.length && !item; i++) {{
                const candidate = items[i];
                if (candidate && storyPkMatches(candidate.pk, candidate.id, storyPk)) item = candidate;
              }}
              if (!item) {{
                // No pk match: pick the story the viewer opens on, i.e. the
                // oldest item newer than the reel's last seen timestamp. Using
                // taken_at keeps this independent of the items array order.
                const seenAt = Number(reel && reel.seen) || 0;
                for (let i = 0; i < items.length; i++) {{
                  const candidate = items[i];
                  const taken = Number(candidate && candidate.taken_at) || 0;
                  if (taken > seenAt && (!item || taken < (Number(item.taken_at) || 0))) item = candidate;
                }}
                if (!item) {{
                  // Everything already seen: the viewer reopens the reel at its
                  // oldest item, so fall back to that instead of failing.
                  for (let i = 0; i < items.length; i++) {{
                    const candidate = items[i];
                    const taken = Number(candidate && candidate.taken_at) || 0;
                    if (taken > 0 && (!item || taken < (Number(item.taken_at) || 0))) item = candidate;
                  }}
                }}
              }}
              if (item) {{
                const vUrl = item.video_versions && item.video_versions[0] && item.video_versions[0].url;
                const iUrl = item.image_versions2 && item.image_versions2.candidates && item.image_versions2.candidates[0] && item.image_versions2.candidates[0].url;
                const mInfo = item.story_music_stickers && item.story_music_stickers[0] && item.story_music_stickers[0].music_asset_info;
                const aUrl = mInfo ? (mInfo.progressive_download_url || mInfo.fast_start_progressive_download_url || null) : null;
                if (vUrl || iUrl) {{
                  return {{
                    url: vUrl || iUrl,
                    mediaType: wantMusic && aUrl ? "story_music" : "story",
                    audioUrl: wantMusic ? aUrl : null,
                    username: username,
                    source: "api"
                  }};
                }}
              }}
            }}
          }}
        }}
      }} catch (_) {{}}
    }}

    // Last resort for pk-less URLs: the username-keyed registry entry is
    // overwritten by every story item seen in tray/reels_media responses, so it
    // holds the user's LAST story — better than failing, but never preferred.
    if (username && !storyPk && reg && reg.has(username.toLowerCase() + ":story")) {{
      const entry = reg.get(username.toLowerCase() + ":story");
      const url = entry.videoUrl || entry.imageUrl;
      if (url) {{
        return {{
          url: url,
          mediaType: wantMusic && entry.audioUrl ? "story_music" : "story",
          audioUrl: wantMusic ? entry.audioUrl : null,
          username: username,
          source: "registry_user"
        }};
      }}
    }}

    const fallbackImg = pickLargestVisibleImage(document);
    if (fallbackImg) {{
      const u = resolveBestMediaUrl(fallbackImg);
      if (u && u.indexOf("blob:") !== 0) {{
        return {{ url: u, mediaType: "story", audioUrl: null, username: username, source: "dom_fallback" }};
      }}
    }}
    return null;
  }}

  function isArticleCarousel(article) {{
    if (!article) return false;
    if (article.getAttribute("data-if-media-type") === "carousel") return true;
    if (article.querySelector('button[aria-label*="Next"], button[aria-label*="Avançar"], button[aria-label*="Go back"], button[aria-label*="Voltar"]')) {{
      return true;
    }}
    return article.querySelectorAll("ul > li img, ul > li video").length > 1;
  }}

  function collectDomCarouselMedia(article) {{
    const seen = new Set();
    const out = [];
    const nodes = article.querySelectorAll("ul > li video, ul > li img");
    nodes.forEach(function (node) {{
      const u = resolveBestMediaUrl(node);
      if (u && u.indexOf("blob:") !== 0 && !seen.has(u)) {{
        seen.add(u);
        out.push({{ url: u, isVideo: node.tagName === "VIDEO" }});
      }}
    }});
    return out;
  }}

  function closeDownloadPopover() {{
    const existing = document.getElementById("if-dl-popover");
    if (existing) {{
      if (typeof existing.__ifCleanup === "function") existing.__ifCleanup();
      existing.remove();
    }}
  }}

  function openCarouselDownloadMenu(anchorBtn, onCurrent, onAll) {{
    closeDownloadPopover();
    const pop = document.createElement("div");
    pop.id = "if-dl-popover";
    pop.className = "if-dl-popover";
    pop.setAttribute("data-if-injected", "dl-popover");

    const curBtn = document.createElement("button");
    curBtn.type = "button";
    curBtn.className = "if-dl-popover-item";
    setButtonIconLabel(curBtn, "download", tr("Download current media", "Baixar mídia atual"));
    curBtn.addEventListener("click", function (ev) {{
      ev.preventDefault();
      ev.stopPropagation();
      closeDownloadPopover();
      onCurrent();
    }});
    pop.appendChild(curBtn);

    const allBtn = document.createElement("button");
    allBtn.type = "button";
    allBtn.className = "if-dl-popover-item";
    setButtonIconLabel(allBtn, "download", tr("Download all in carousel", "Baixar todas do carrossel"));
    allBtn.addEventListener("click", function (ev) {{
      ev.preventDefault();
      ev.stopPropagation();
      closeDownloadPopover();
      onAll();
    }});
    pop.appendChild(allBtn);

    document.body.appendChild(pop);
    const rect = anchorBtn.getBoundingClientRect();
    const popRect = pop.getBoundingClientRect();
    let left = rect.right - popRect.width;
    if (left < 8) left = 8;
    if (left + popRect.width > window.innerWidth - 8) left = window.innerWidth - popRect.width - 8;
    let top = rect.top - popRect.height - 6;
    if (top < 8) top = rect.bottom + 6;
    pop.style.left = Math.round(left) + "px";
    pop.style.top = Math.round(top) + "px";

    function onOutside(e) {{
      if (!pop.contains(e.target) && e.target !== anchorBtn && !anchorBtn.contains(e.target)) {{
        closeDownloadPopover();
      }}
    }}
    function onKey(e) {{
      if (e.key === "Escape") closeDownloadPopover();
    }}
    pop.__ifCleanup = function () {{
      document.removeEventListener("pointerdown", onOutside, true);
      document.removeEventListener("keydown", onKey, true);
    }};
    setTimeout(function () {{
      document.addEventListener("pointerdown", onOutside, true);
      document.addEventListener("keydown", onKey, true);
    }}, 0);
  }}

  async function downloadCurrentSlideFromArticle(article, shortcode, username) {{
    const videos = Array.from(article.querySelectorAll("video")).filter(function (v) {{
      const r = v.getBoundingClientRect();
      return r.width > 80 && r.height > 80;
    }});
    const img = pickLargestVisibleImage(article) || article.querySelector("img");
    if (videos.length > 0 && (!img || videos[0].getBoundingClientRect().width >= img.getBoundingClientRect().width * 0.7)) {{
      const directSrc = resolveBestMediaUrl(videos[0]);
      if (directSrc && directSrc.indexOf("blob:") !== 0) {{
        triggerDownload({{ url: directSrc, mediaType: "feed_video", username: username }});
        return;
      }}
      showToast(tr("Resolving high-resolution video...", "Resolvendo vídeo em alta resolução..."));
      const resolved = await resolveShortcodeMedia(shortcode, false);
      if (resolved && resolved.videoUrl) {{
        triggerDownload({{
          url: resolved.videoUrl,
          mediaType: "feed_video",
          username: resolved.username || username,
          filenameHint: shortcode ? (shortcode + ".mp4") : null
        }});
        return;
      }}
    }}
    const imgUrl = resolveBestMediaUrl(img);
    if (imgUrl && imgUrl.indexOf("blob:") !== 0) {{
      triggerDownload({{
        url: imgUrl,
        mediaType: "carousel",
        username: username,
        filenameHint: shortcode ? (shortcode + ".jpg") : null
      }});
      return;
    }}
    if (shortcode) {{
      const resolved = await resolveShortcodeMedia(shortcode, false);
      if (resolved && (resolved.videoUrl || resolved.imageUrl)) {{
        triggerDownload({{
          url: resolved.videoUrl || resolved.imageUrl,
          mediaType: resolved.videoUrl ? "feed_video" : "carousel",
          username: resolved.username || username
        }});
      }}
    }}
  }}

  async function downloadAllCarouselFromArticle(article, shortcode, username) {{
    showToast(tr("Fetching all carousel media...", "Buscando todas as mídias do carrossel..."));
    let items = [];
    let resolvedUser = username;
    if (shortcode) {{
      const resolved = await resolveShortcodeMedia(shortcode, true);
      if (resolved) {{
        resolvedUser = resolved.username || username;
        if (Array.isArray(resolved.carouselItems) && resolved.carouselItems.length > 0) {{
          items = resolved.carouselItems;
        }}
      }}
    }}
    if (items.length === 0) {{
      items = collectDomCarouselMedia(article);
    }}
    if (items.length === 0) {{
      showToast(tr("Could not fetch carousel media", "Não foi possível obter as mídias do carrossel"));
      return;
    }}
    for (let i = 0; i < items.length; i++) {{
      const item = items[i];
      const ext = item.isVideo ? ".mp4" : ".jpg";
      const idx = String(i + 1).padStart(2, "0");
      triggerDownload({{
        url: item.url,
        mediaType: item.isVideo ? "feed_video" : "carousel",
        username: resolvedUser,
        filenameHint: (shortcode || "carousel") + "_" + idx + ext
      }});
    }}
    showToast(tr("Downloading " + items.length + " carousel item(s)", "Baixando " + items.length + " mídia(s) do carrossel"));
  }}

  async function handleLiveArticleDownload(article, anchorBtn) {{
    const shortcode = extractShortcodeFromElement(article);
    const authorLink = article.querySelector("header a[href^='/']");
    const username = authorLink ? authorLink.textContent.trim().replace(/^@/, "") : null;

    if (isArticleCarousel(article) && cfg().download_carousels && anchorBtn) {{
      openCarouselDownloadMenu(
        anchorBtn,
        function () {{ downloadCurrentSlideFromArticle(article, shortcode, username); }},
        function () {{ downloadAllCarouselFromArticle(article, shortcode, username); }}
      );
      return;
    }}

    const hasVideo = Boolean(article.querySelector("video"));
    if (hasVideo) {{
      showToast(tr("Resolving high-resolution video...", "Resolvendo vídeo em alta resolução..."));
      const resolved = await resolveShortcodeMedia(shortcode, false);
      if (resolved && resolved.videoUrl) {{
        triggerDownload({{
          url: resolved.videoUrl,
          mediaType: shortcode && location.pathname.indexOf("/reel") === 0 ? "reel" : "feed_video",
          username: resolved.username || username,
          filenameHint: shortcode ? (shortcode + ".mp4") : null
        }});
        return;
      }}
      const vid = article.querySelector("video");
      const directSrc = resolveBestMediaUrl(vid);
      if (directSrc && directSrc.indexOf("blob:") !== 0) {{
        triggerDownload({{ url: directSrc, mediaType: "feed_video", username: username }});
        return;
      }}
      showToast(tr("Could not resolve video URL", "Não foi possível resolver a URL do vídeo"));
      return;
    }}

    const img = pickLargestVisibleImage(article) || article.querySelector("img");
    const imgUrl = resolveBestMediaUrl(img);
    if (imgUrl && imgUrl.indexOf("blob:") !== 0) {{
      const isCarousel = isArticleCarousel(article);
      triggerDownload({{
        url: imgUrl,
        mediaType: isCarousel ? "carousel" : "feed_photo",
        username: username,
        filenameHint: shortcode ? (shortcode + ".jpg") : null
      }});
    }} else if (shortcode) {{
      const resolved = await resolveShortcodeMedia(shortcode, false);
      if (resolved && (resolved.imageUrl || resolved.videoUrl)) {{
        triggerDownload({{
          url: resolved.videoUrl || resolved.imageUrl,
          mediaType: resolved.videoUrl ? "feed_video" : "feed_photo",
          username: resolved.username || username
        }});
      }}
    }}
  }}

  function insertArticleDownloadButton(article, btn) {{
    const explicit = article.querySelector("[data-if-actions]");
    if (explicit) {{
      explicit.appendChild(btn);
      return;
    }}
    const sections = article.querySelectorAll("section");
    let actionSection = null;
    for (let i = 0; i < sections.length; i++) {{
      if (sections[i].querySelector("svg")) {{
        actionSection = sections[i];
        break;
      }}
    }}
    if (!actionSection) {{
      const fallbackHost = article.querySelector("header") || article;
      fallbackHost.appendChild(btn);
      return;
    }}

    // Try to place inline right before Instagram's native Save/Bookmark button on the right side
    const saveSvg = actionSection.querySelector(
      'svg[aria-label*="Salvar"], svg[aria-label*="Save"], svg[aria-label*="Remover"], svg[aria-label*="Remove"]'
    );
    const saveBtn = saveSvg ? saveSvg.closest('button, [role="button"]') : null;
    if (saveBtn && saveBtn.parentElement && actionSection.contains(saveBtn.parentElement)) {{
      const saveParent = saveBtn.parentElement;
      if (getComputedStyle(saveParent).display.indexOf("flex") === -1) {{
        saveParent.style.display = "inline-flex";
        saveParent.style.alignItems = "center";
      }}
      saveParent.insertBefore(btn, saveBtn);
      return;
    }}

    // Fallback: insert inline inside the horizontal flex action row (next to Like/Comment/Share)
    const buttons = actionSection.querySelectorAll('button, [role="button"]');
    if (buttons.length > 0) {{
      const lastBtn = buttons[buttons.length - 1];
      const row = lastBtn.parentElement;
      if (row && actionSection.contains(row)) {{
        if (getComputedStyle(row).display.indexOf("flex") === -1) {{
          row.style.display = "inline-flex";
          row.style.alignItems = "center";
        }}
        row.appendChild(btn);
        return;
      }}
    }}

    actionSection.appendChild(btn);
  }}

  function enhanceDownloadableMedia() {{
    const containers = document.querySelectorAll(
      "[data-if-media-type], article, .if-story-viewer, .if-reel-card, .if-direct-media, .if-audio-msg"
    );
    containers.forEach(function (el) {{
      if (el.getAttribute("data-if-sponsored") === "true" || (el.closest && el.closest('[data-if-sponsored="true"]'))) return;
      if (el.querySelector('[data-if-injected="download"]')) return;
      const mediaType = el.getAttribute("data-if-media-type") || inferMediaType(el);
      if (!mediaType || mediaType === "view_once" || !isDownloadEnabledForType(mediaType)) return;

      const mediaEl = el.querySelector("video, img, audio");
      const explicitUrl = el.getAttribute("data-media-url");
      if (!explicitUrl && !mediaEl) return;

      const isCompact = el.classList.contains("if-direct-media") || el.classList.contains("if-audio-msg") ||
        mediaType === "direct_media" || mediaType === "audio_message";
      const label = mediaType === "story_music" ? tr("Download Story + Music", "Baixar Story + Música") : tr("Download", "Baixar");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = isCompact ? "if-ig-action-btn if-ig-action-btn-sm" : "if-ig-action-btn";
      btn.setAttribute("data-if-injected", "download");
      btn.setAttribute("aria-label", label);
      btn.title = label;
      btn.innerHTML = isCompact
        ? IG_ICONS.download_md
        : (mediaType === "story_music" ? IG_ICONS.download_music : IG_ICONS.download_lg);
      btn.addEventListener("click", function (ev) {{
        ev.preventDefault();
        ev.stopPropagation();
        if (el.tagName === "ARTICLE" && !explicitUrl && !IS_DEMO_SANDBOX) {{
          handleLiveArticleDownload(el, btn);
          return;
        }}
        if (mediaType === "carousel" && cfg().download_carousels) {{
          openCarouselDownloadMenu(
            btn,
            function () {{
              const freshUrl = el.getAttribute("data-media-url") || resolveBestMediaUrl(el.querySelector("video, img, audio"));
              triggerDownload({{
                url: freshUrl,
                mediaType: "carousel",
                username: el.getAttribute("data-username") || null,
                filenameHint: el.getAttribute("data-filename") || null
              }});
            }},
            function () {{
              downloadAllCarouselFromArticle(el, null, el.getAttribute("data-username") || null);
            }}
          );
          return;
        }}
        const freshUrl = el.getAttribute("data-media-url") || resolveBestMediaUrl(el.querySelector("video, img, audio"));
        triggerDownload({{
          url: freshUrl,
          mediaType: mediaType,
          audioUrl: el.getAttribute("data-audio-url") || null,
          username: el.getAttribute("data-username") || null,
          filenameHint: el.getAttribute("data-filename") || null
        }});
      }});
      if (el.tagName === "ARTICLE") {{
        insertArticleDownloadButton(el, btn);
      }} else {{
        const actionHost = el.querySelector("[data-if-actions]") || el;
        actionHost.appendChild(btn);
      }}
    }});
  }}

  // ── Live Stories & Reels floating download pills (SPA-aware) ────────────
  function syncFloatingMediaPills() {{
    if (IS_DEMO_SANDBOX || !document.body) return;
    const path = location.pathname || "";
    const isStories = path.indexOf("/stories/") === 0;
    const isReels = path.indexOf("/reel/") === 0 || path.indexOf("/reels/") === 0 || path === "/reels";

    let storyBar = document.getElementById("if-story-floating-bar");
    if (isStories && (cfg().download_stories || cfg().download_stories_with_music)) {{
      if (!storyBar) {{
        storyBar = document.createElement("div");
        storyBar.id = "if-story-floating-bar";
        storyBar.className = "if-floating-media-bar";
        storyBar.setAttribute("data-if-injected", "story-pill");
        if (cfg().download_stories) {{
          const b1 = document.createElement("button");
          b1.type = "button";
          b1.className = "if-floating-icon-btn";
          b1.title = tr("Download Story", "Baixar Story");
          b1.setAttribute("aria-label", tr("Download Story", "Baixar Story"));
          b1.innerHTML = IG_ICONS.download_md;
          b1.addEventListener("click", async function (ev) {{
            ev.stopPropagation();
            showToast("Resolvendo Story...");
            const res = await resolveActiveStoryMedia(false);
            if (res && res.url) {{
              triggerDownload({{ url: res.url, mediaType: res.mediaType, audioUrl: res.audioUrl, username: res.username, source: res.source }});
            }} else {{
              showToast(tr("Could not find this Story's media", "Não foi possível localizar a mídia deste Story"));
            }}
          }});
          storyBar.appendChild(b1);
        }}
        if (cfg().download_stories_with_music) {{
          const b2 = document.createElement("button");
          b2.type = "button";
          b2.className = "if-floating-icon-btn";
          b2.title = tr("Download Story + Music", "Baixar Story + Música");
          b2.setAttribute("aria-label", tr("Download Story + Music", "Baixar Story + Música"));
          b2.innerHTML = IG_ICONS.download_music;
          b2.addEventListener("click", async function (ev) {{
            ev.stopPropagation();
            showToast(tr("Resolving Story + Music...", "Resolvendo Story + Música..."));
            const res = await resolveActiveStoryMedia(true);
            if (res && res.url) {{
              triggerDownload({{ url: res.url, mediaType: res.mediaType, audioUrl: res.audioUrl, username: res.username, source: res.source }});
            }} else {{
              showToast(tr("Could not find this Story's audio", "Não foi possível localizar o áudio deste Story"));
            }}
          }});
          storyBar.appendChild(b2);
        }}
        document.body.appendChild(storyBar);
      }}
      storyBar.style.display = "flex";
    }} else if (storyBar) {{
      storyBar.style.display = "none";
    }}

    let reelBar = document.getElementById("if-reel-floating-bar");
    if (isReels && cfg().download_reels) {{
      if (!reelBar) {{
        reelBar = document.createElement("div");
        reelBar.id = "if-reel-floating-bar";
        reelBar.className = "if-floating-media-bar";
        reelBar.setAttribute("data-if-injected", "reel-pill");
        const rb = document.createElement("button");
        rb.type = "button";
        rb.className = "if-floating-icon-btn";
        rb.title = tr("Download Reel", "Baixar Reel");
        rb.setAttribute("aria-label", tr("Download Reel", "Baixar Reel"));
        rb.innerHTML = IG_ICONS.download_md;
        rb.addEventListener("click", async function (ev) {{
          ev.stopPropagation();
          showToast(tr("Resolving high-resolution Reel...", "Resolvendo Reel em alta resolução..."));
          const sc = extractShortcodeFromElement(document);
          const resolved = await resolveShortcodeMedia(sc);
          if (resolved && resolved.videoUrl) {{
            triggerDownload({{
              url: resolved.videoUrl,
              mediaType: "reel",
              username: resolved.username || null,
              filenameHint: sc ? (sc + ".mp4") : null
            }});
          }} else {{
            showToast(tr("Could not resolve this Reel's URL", "Não foi possível resolver a URL deste Reel"));
          }}
        }});
        reelBar.appendChild(rb);
        document.body.appendChild(reelBar);
      }}
      reelBar.style.display = "flex";
    }} else if (reelBar) {{
      reelBar.style.display = "none";
    }}

    syncDirectMarkReadButtons();
  }}

  function syncDirectMarkReadButtons() {{
    if (IS_DEMO_SANDBOX || !document.body) return;
    const enabled = Boolean(cfg().ghost_direct && cfg().manual_mark_read);
    if (!enabled) {{
      document.querySelectorAll('[data-if-injected="direct-mark-read"]').forEach(function (el) {{
        el.remove();
      }});
      return;
    }}

    const boxes = document.querySelectorAll('[role="textbox"][contenteditable="true"]');
    boxes.forEach(function (box) {{
      if (box.closest("article")) return;
      const aria = String(box.getAttribute("aria-label") || box.getAttribute("placeholder") || "").toLowerCase();
      if (aria && aria.indexOf("mensag") === -1 && aria.indexOf("message") === -1) return;

      // Walk up to the rounded composer bar containing both the textbox and action SVG buttons
      let row = box.parentElement;
      let composerRow = null;
      for (let depth = 0; depth < 5 && row && row !== document.body; depth++) {{
        const rect = row.getBoundingClientRect();
        if (rect.height > 88) break;
        const svgs = row.querySelectorAll("svg");
        if (svgs.length >= 2 && rect.width >= 200) {{
          composerRow = row;
          break;
        }}
        row = row.parentElement;
      }}
      if (!composerRow) return;
      if (composerRow.querySelector('[data-if-injected="direct-mark-read"]')) return;

      const isCompact = composerRow.getBoundingClientRect().width < 380;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = isCompact ? "if-ig-action-btn if-ig-action-btn-sm" : "if-ig-action-btn";
      btn.setAttribute("data-if-injected", "direct-mark-read");
      btn.setAttribute("data-if-mark-read", "1");
      btn.setAttribute("aria-label", tr("Mark as read", "Marcar como lida"));
      btn.title = tr("Mark as read", "Marcar como lida");
      btn.innerHTML = isCompact ? IG_ICONS.check_double_sm : IG_ICONS.check_double;
      btn.addEventListener("click", function (ev) {{
        ev.preventDefault();
        ev.stopPropagation();
        const m = /^\/direct\/t\/([^/?#]+)/i.exec(location.pathname || "");
        const tid = (m && m[1]) || "active";
        bridge.markRead(tid);
        try {{
          if (box && typeof box.focus === "function") box.focus();
        }} catch (_) {{}}
        showToast(tr("Conversation marked as read", "Conversa marcada como lida"));
        btn.style.setProperty("color", "var(--if-accent, #0095F6)", "important");
        setTimeout(function () {{
          btn.style.removeProperty("color");
        }}, 2200);
      }});

      // Place inline inside the horizontal flex row that holds Mic / Gallery / Sticker / Heart
      const actionButtons = Array.from(composerRow.querySelectorAll('button, [role="button"]')).filter(function (b) {{
        return b !== box && !b.contains(box) && Boolean(b.querySelector("svg"));
      }});
      if (actionButtons.length > 0) {{
        const lastBtn = actionButtons[actionButtons.length - 1];
        let child = lastBtn;
        let host = lastBtn.parentElement;
        while (host && host !== composerRow && composerRow.contains(host)) {{
          const cs = getComputedStyle(host);
          const isHorizFlex = cs.display.indexOf("flex") !== -1 && cs.flexDirection === "row";
          if (isHorizFlex && host.children.length >= 2) {{
            host.insertBefore(btn, child.nextSibling);
            return;
          }}
          child = host;
          host = host.parentElement;
        }}
        // Fallback: append directly to composerRow if it is a horizontal flex container
        if (getComputedStyle(composerRow).flexDirection === "row") {{
          composerRow.appendChild(btn);
          return;
        }}
      }}
      composerRow.appendChild(btn);
    }});
  }}

  // Hook SPA navigation for instant floating pill & Direct view-once updates
  (function hookSpaNav() {{
    const onNav = function () {{
      setTimeout(syncFloatingMediaPills, 60);
      if (IS_DEMO_SANDBOX || (location.pathname || "").indexOf("/direct") === 0) {{
        setTimeout(function () {{
          if (typeof bridge.scanSjsScripts === "function") bridge.scanSjsScripts();
          enhanceDirectViewOncePlaceholders();
        }}, 180);
        setTimeout(function () {{
          if (typeof bridge.scanSjsScripts === "function") bridge.scanSjsScripts();
          enhanceDirectViewOncePlaceholders();
        }}, 1100);
      }}
    }};
    const wrap = function (fnName) {{
      const orig = history[fnName];
      if (typeof orig !== "function") return;
      history[fnName] = function () {{
        const ret = orig.apply(this, arguments);
        onNav();
        return ret;
      }};
    }};
    wrap("pushState");
    wrap("replaceState");
    window.addEventListener("popstate", onNav);
  }})();

  function inferMediaType(el) {{
    if (el.classList.contains("if-story-viewer")) return "story";
    if (el.classList.contains("if-reel-card")) return "reel";
    if (el.classList.contains("if-direct-media")) return "direct_media";
    if (el.classList.contains("if-audio-msg")) return "audio_message";
    if (el.tagName === "ARTICLE") {{
      return el.querySelector("video") ? "feed_video" : "feed_photo";
    }}
    return "";
  }}

  // ── Triple-tap download gesture ─────────────────────────────────────────
  const tapTracker = {{ target: null, count: 0, lastAt: 0 }};
  document.addEventListener("click", function (ev) {{
    if (!cfg().triple_tap_download) return;
    const media = ev.target && ev.target.closest("img, video, [data-if-media-type]");
    if (!media) return;
    const now = Date.now();
    if (tapTracker.target === media && now - tapTracker.lastAt < 650) {{
      tapTracker.count += 1;
    }} else {{
      tapTracker.target = media;
      tapTracker.count = 1;
    }}
    tapTracker.lastAt = now;
    if (tapTracker.count === 3) {{
      tapTracker.count = 0;
      const host = media.closest("[data-if-media-type]") || media;
      const mediaType = host.getAttribute("data-if-media-type") || (media.tagName === "VIDEO" ? "feed_video" : "feed_photo");
      const url = host.getAttribute("data-media-url") || resolveBestMediaUrl(media);
      if (url) {{
        triggerDownload({{
          url: url,
          mediaType: mediaType,
          audioUrl: host.getAttribute("data-audio-url") || null,
          username: host.getAttribute("data-username") || null
        }});
      }}
    }}
  }}, true);

  // ── UI & Gestures Guards ────────────────────────────────────────────────
  document.addEventListener("dblclick", function (ev) {{
    if (!cfg().disable_double_tap_like) return;
    if (ev.target && ev.target.closest("article, .if-post-media, .if-reel-card")) {{
      ev.preventDefault();
      ev.stopImmediatePropagation();
    }}
  }}, true);

  // Conditional non-passive touchmove ONLY when swipe blocking is enabled
  let touchStartX = null;
  let swipeGuardAttached = false;
  function onTouchStartGuard(ev) {{
    if (ev.touches && ev.touches.length === 1) {{
      touchStartX = ev.touches[0].clientX;
    }}
  }}
  function onTouchMoveGuard(ev) {{
    if (touchStartX === null || !ev.touches || ev.touches.length !== 1) return;
    const dx = ev.touches[0].clientX - touchStartX;
    if (cfg().disable_camera_swipe && dx > 30) {{
      ev.preventDefault();
    }}
    if (cfg().disable_direct_swipe && dx < -30) {{
      ev.preventDefault();
    }}
  }}
  function syncSwipeGuards() {{
    const needGuard = !!(cfg().disable_camera_swipe || cfg().disable_direct_swipe);
    if (needGuard && !swipeGuardAttached) {{
      document.addEventListener("touchstart", onTouchStartGuard, {{ passive: true }});
      document.addEventListener("touchmove", onTouchMoveGuard, {{ passive: false }});
      swipeGuardAttached = true;
    }} else if (!needGuard && swipeGuardAttached) {{
      document.removeEventListener("touchstart", onTouchStartGuard);
      document.removeEventListener("touchmove", onTouchMoveGuard);
      swipeGuardAttached = false;
    }}
  }}
  syncSwipeGuards();

  // Long-press to zoom images (temporary per-press listeners only, zero idle scroll cost)
  document.addEventListener("pointerdown", function (ev) {{
    if (!cfg().long_press_zoom_images) return;
    const img = ev.target && ev.target.closest("img");
    if (!img) return;
    if (img.dataset.ifZoomBound === "1" || img.closest("main header") || img.closest("[data-if-profile]")) return;
    const startX = ev.clientX;
    const startY = ev.clientY;
    let timer = setTimeout(function () {{
      cleanup();
      const url = resolveBestMediaUrl(img);
      openImageLightbox(url, img.alt || "Imagem", true, "feed_photo");
    }}, 480);

    function cancel() {{
      if (timer) {{
        clearTimeout(timer);
        timer = null;
      }}
      cleanup();
    }}
    function onMove(mEv) {{
      if (Math.abs(mEv.clientX - startX) > 10 || Math.abs(mEv.clientY - startY) > 10) {{
        cancel();
      }}
    }}
    function cleanup() {{
      document.removeEventListener("pointerup", cancel);
      document.removeEventListener("pointercancel", cancel);
      document.removeEventListener("pointermove", onMove);
    }}
    document.addEventListener("pointerup", cancel, {{ once: true }});
    document.addEventListener("pointercancel", cancel, {{ once: true }});
    document.addEventListener("pointermove", onMove, {{ passive: true }});
  }}, {{ passive: true }});

  const hdAvatarCache = new Map();

  async function fetchHdProfilePicUrl(username) {{
    const clean = String(username || "").trim().replace(/^@/, "").toLowerCase();
    if (!clean || IS_DEMO_SANDBOX) return null;
    if (hdAvatarCache.has(clean)) return hdAvatarCache.get(clean);
    try {{
      const resp = await fetch("/api/v1/users/web_profile_info/?username=" + encodeURIComponent(clean), {{
        credentials: "include",
        headers: igApiHeaders()
      }});
      if (!resp.ok) return null;
      const json = await resp.json();
      const user = json && json.data && json.data.user;
      if (!user) return null;
      const hd = (user.hd_profile_pic_url_info && user.hd_profile_pic_url_info.url) ||
        user.profile_pic_url_hd ||
        user.profile_pic_url ||
        null;
      if (hd) {{
        hdAvatarCache.set(clean, hd);
        while (hdAvatarCache.size > 300) {{
          hdAvatarCache.delete(hdAvatarCache.keys().next().value);
        }}
      }}
      return hd;
    }} catch (_) {{
      return null;
    }}
  }}

  function bindProfileAvatarGestures(avatar, hitTarget, getUsername, getFallbackUrl) {{
    if (!avatar || !hitTarget || avatar.dataset.ifZoomBound === "1") return;
    avatar.dataset.ifZoomBound = "1";
    hitTarget.style.cursor = "pointer";
    if (!hitTarget.getAttribute("title")) {{
      hitTarget.setAttribute("title", tr("Quick click: Stories · Hold: Full-resolution photo", "Clique rápido: Stories · Segurar: Foto em alta qualidade"));
    }}

    let pressTimer = null;
    let longPressed = false;
    let suppressClickUntil = 0;
    let startX = 0;
    let startY = 0;

    function clearPress() {{
      if (pressTimer) {{
        clearTimeout(pressTimer);
        pressTimer = null;
      }}
      document.removeEventListener("pointerup", clearPress);
      document.removeEventListener("pointercancel", clearPress);
      document.removeEventListener("pointermove", onMove);
    }}

    function onMove(mEv) {{
      if (Math.abs(mEv.clientX - startX) > 10 || Math.abs(mEv.clientY - startY) > 10) {{
        clearPress();
      }}
    }}

    hitTarget.addEventListener("pointerdown", function (ev) {{
      if (ev.button !== undefined && ev.button !== 0) return;
      clearPress();
      longPressed = false;
      startX = ev.clientX;
      startY = ev.clientY;
      pressTimer = setTimeout(function () {{
        clearPress();
        longPressed = true;
        suppressClickUntil = Date.now() + 900;
        const username = getUsername() || "avatar";
        const fallbackUrl = getFallbackUrl();
        const box = openImageLightbox(fallbackUrl, username, true, "profile_pic");
        if (cfg().max_res_profile_pics) {{
          fetchHdProfilePicUrl(username).then(function (hdUrl) {{
            if (hdUrl && box && typeof box.__ifSetMediaUrl === "function") {{
              box.__ifSetMediaUrl(hdUrl);
            }}
          }});
        }}
      }}, 450);
      document.addEventListener("pointerup", clearPress, {{ once: true }});
      document.addEventListener("pointercancel", clearPress, {{ once: true }});
      document.addEventListener("pointermove", onMove, {{ passive: true }});
    }}, {{ passive: true }});

    // Quick click passes through untouched to open Stories; only block click right after a long-press.
    hitTarget.addEventListener("click", function (ev) {{
      if (longPressed || Date.now() < suppressClickUntil) {{
        longPressed = false;
        suppressClickUntil = 0;
        ev.preventDefault();
        ev.stopPropagation();
        if (typeof ev.stopImmediatePropagation === "function") {{
          ev.stopImmediatePropagation();
        }}
      }}
    }}, true);
  }}

  // ── Profile & Followers Enhancements (Demo + Live Instagram) ────────────
  function enhanceProfileSection() {{
    const demoProfile = document.querySelector("[data-if-profile]");
    if (demoProfile) {{
      enhanceDemoProfile(demoProfile);
      return;
    }}
    if (IS_DEMO_SANDBOX) return;
    enhanceLiveInstagramProfile();
  }}

  function enhanceDemoProfile(profileHeader) {{
    if (cfg().follows_you_indicator && !profileHeader.querySelector(".if-badge-follows")) {{
      const followsBack = profileHeader.getAttribute("data-follows-you") === "true";
      const nameEl = profileHeader.querySelector("[data-if-username]");
      if (nameEl) {{
        const badge = document.createElement("span");
        badge.className = "if-badge-follows";
        badge.setAttribute("data-if-injected", "follows-badge");
        badge.textContent = followsBack ? tr("Follows you", "Segue você") : tr("Doesn't follow back", "Não segue de volta");
        nameEl.insertAdjacentElement("afterend", badge);
      }}
    }}

    const avatar = profileHeader.querySelector("[data-if-profile-avatar]");
    if (avatar && cfg().zoom_profile_pics) {{
      bindProfileAvatarGestures(
        avatar,
        avatar,
        function () {{ return profileHeader.getAttribute("data-username") || "avatar"; }},
        function () {{
          return cfg().max_res_profile_pics
            ? (avatar.getAttribute("data-max-src") || resolveBestMediaUrl(avatar))
            : resolveBestMediaUrl(avatar);
        }}
      );
    }}

    const toolbar = profileHeader.querySelector("[data-if-profile-actions]") || profileHeader;
    if (cfg().copy_username && !toolbar.querySelector("[data-if-copy-username]")) {{
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "if-inline-btn";
      btn.setAttribute("data-if-copy-username", "1");
      btn.setAttribute("data-if-injected", "copy-user");
      setButtonIconLabel(btn, "copy", tr("Copy @username", "Copiar @usuario"));
      btn.addEventListener("click", function () {{
        const u = profileHeader.getAttribute("data-username") ||
          (profileHeader.querySelector("[data-if-username]") || {{}}).textContent || "";
        copyToClipboard("username", u);
      }});
      toolbar.appendChild(btn);
    }}

    if (cfg().copy_bio && !toolbar.querySelector("[data-if-copy-bio]")) {{
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "if-inline-btn";
      btn.setAttribute("data-if-copy-bio", "1");
      btn.setAttribute("data-if-injected", "copy-bio");
      setButtonIconLabel(btn, "copy", tr("Copy bio", "Copiar bio"));
      btn.addEventListener("click", function () {{
        const bioEl = profileHeader.querySelector("[data-if-bio]");
        copyToClipboard("bio", bioEl ? bioEl.textContent : "");
      }});
      toolbar.appendChild(btn);
    }}

    if (cfg().unfollow_tracker_enabled && !toolbar.querySelector("[data-if-sync-followers]")) {{
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "if-inline-btn";
      btn.setAttribute("data-if-sync-followers", "1");
      btn.setAttribute("data-if-injected", "sync-followers");
      btn.textContent = "Sincronizar seguidores";
      btn.addEventListener("click", runFollowersSync);
      toolbar.appendChild(btn);
    }}
  }}

  function enhanceLiveInstagramProfile() {{
    const header = document.querySelector("main header");
    if (!header) return;
    const h2 = header.querySelector("h2, h1");
    if (!h2) return;
    const username = (h2.textContent || "").trim().replace(/^@/, "");
    if (!username || username.indexOf(" ") !== -1) return;
    const lowerUser = username.toLowerCase();

    // Follows You badge from friendshipCache or synced followers set
    if (cfg().follows_you_indicator && !header.querySelector(".if-badge-follows")) {{
      let followsYou = null;
      const fCache = window.__instafastFriendshipCache;
      if (fCache && fCache.has(lowerUser)) {{
        followsYou = !!fCache.get(lowerUser).followed_by;
      }} else if (window.__instafastMyFollowers instanceof Set && window.__instafastMyFollowers.size > 0) {{
        followsYou = window.__instafastMyFollowers.has(lowerUser);
      }}
      if (followsYou !== null) {{
        const badge = document.createElement("span");
        badge.className = "if-badge-follows";
        badge.setAttribute("data-if-injected", "follows-badge");
        badge.textContent = followsYou ? tr("Follows you", "Segue você") : tr("Not following you", "Não segue você");
        h2.insertAdjacentElement("afterend", badge);
      }}
    }}

    // Profile picture: quick click opens Stories natively; click-and-hold opens HD photo
    const avatar = header.querySelector("img");
    if (avatar && cfg().zoom_profile_pics) {{
      const candidateTarget = avatar.closest('a[href*="/stories/"], [role="button"], button');
      const hitTarget = (
        candidateTarget &&
        candidateTarget !== header &&
        header.contains(candidateTarget) &&
        candidateTarget.getBoundingClientRect().width <= 240
      )
        ? candidateTarget
        : (avatar.parentElement && avatar.parentElement !== header ? avatar.parentElement : avatar);
      bindProfileAvatarGestures(
        avatar,
        hitTarget,
        function () {{ return username; }},
        function () {{ return resolveBestMediaUrl(avatar); }}
      );
    }}

    // Inline Copy @usuario & Copy Bio toolbar
    if ((cfg().copy_username || cfg().copy_bio) && !header.querySelector("[data-if-live-profile-bar]")) {{
      const bar = document.createElement("div");
      bar.setAttribute("data-if-live-profile-bar", "1");
      bar.setAttribute("data-if-injected", "profile-bar");
      bar.style.cssText = "display:flex;gap:6px;flex-wrap:wrap;margin-top:8px;";
      if (cfg().copy_username) {{
        const cu = document.createElement("button");
        cu.type = "button";
        cu.className = "if-inline-btn";
        setButtonIconLabel(cu, "copy", "@" + username);
        cu.addEventListener("click", function () {{ copyToClipboard("username", "@" + username); }});
        bar.appendChild(cu);
      }}
      if (cfg().copy_bio) {{
        const cb = document.createElement("button");
        cb.type = "button";
        cb.className = "if-inline-btn";
        setButtonIconLabel(cb, "copy", tr("Copy bio", "Copiar bio"));
        cb.addEventListener("click", function () {{
          const bioSection = header.querySelector("section");
          copyToClipboard("bio", bioSection ? bioSection.textContent.trim() : "");
        }});
        bar.appendChild(cb);
      }}
      header.appendChild(bar);
    }}
  }}

  // Account-scoped persistent username -> pk cache (capped at 10,000 entries per ds_user_id)
  const PK_STORAGE_PREFIX = "instafast_pk_cache_";
  const userPkCache = new Map();
  let activePkAccountScope = "";

  function resolvePkAccountScope(accountId) {{
    const explicit = accountId != null ? String(accountId).trim() : "";
    if (explicit) return explicit;
    const fromCookie = getCookie("ds_user_id");
    if (fromCookie) return fromCookie;
    return IS_DEMO_SANDBOX ? "demo" : "default";
  }}

  function ensurePkCacheScope(accountId) {{
    const scope = resolvePkAccountScope(accountId);
    if (scope === activePkAccountScope) return scope;
    activePkAccountScope = scope;
    userPkCache.clear();
    try {{
      if (typeof localStorage !== "undefined" && localStorage && typeof localStorage.getItem === "function") {{
        const raw = localStorage.getItem(PK_STORAGE_PREFIX + scope);
        if (raw) {{
          const obj = JSON.parse(raw);
          if (obj && typeof obj === "object") {{
            const keys = Object.keys(obj);
            for (let i = 0; i < keys.length && i < 10000; i++) {{
              userPkCache.set(keys[i], String(obj[keys[i]]));
            }}
          }}
        }}
      }}
    }} catch (_) {{}}
    return scope;
  }}
  ensurePkCacheScope();

  Object.defineProperty(window, "__instafastUserPkCache", {{
    value: userPkCache,
    enumerable: false,
    configurable: false
  }});

  function cacheUserPk(username, pk, accountId) {{
    if (!username || !pk) return;
    ensurePkCacheScope(accountId);
    const key = String(username).trim().replace(/^@/, "").toLowerCase();
    if (!key) return;
    userPkCache.set(key, String(pk));
    if (userPkCache.size > 10000) {{
      const oldest = userPkCache.keys().next().value;
      if (oldest !== undefined) userPkCache.delete(oldest);
    }}
  }}

  function persistPkCache(accountId) {{
    try {{
      const scope = ensurePkCacheScope(accountId);
      if (typeof localStorage === "undefined" || !localStorage || typeof localStorage.setItem !== "function") return;
      const obj = {{}};
      let count = 0;
      for (const entry of userPkCache.entries()) {{
        obj[entry[0]] = entry[1];
        count += 1;
        if (count >= 10000) break;
      }}
      localStorage.setItem(PK_STORAGE_PREFIX + scope, JSON.stringify(obj));
    }} catch (_) {{}}
  }}

  function getTiming(key, fallback) {{
    try {{
      const t = window.__instafastTestTimings;
      if (t && typeof t[key] === "number" && t[key] >= 0) return t[key];
    }} catch (_) {{}}
    return fallback;
  }}

  function sleepMs(ms) {{
    return new Promise(function (r) {{ setTimeout(r, Math.max(0, ms)); }});
  }}

  let followersSyncRunning = false;
  let followersSyncCancelled = false;

  bridge.onCancelFollowersSync(function () {{
    if (followersSyncRunning) {{
      followersSyncCancelled = true;
      bridge.send({{
        type: "followers_sync_progress",
        message: tr("Cancelling sync...", "Cancelando sincronização..."),
        finished: false,
        error: false
      }});
    }}
  }});

  async function runFollowersSync() {{
    if (IS_DEMO_SANDBOX) {{
      const followerEls = Array.from(document.querySelectorAll("[data-if-follower]"));
      const followingEls = Array.from(document.querySelectorAll("[data-if-following]"));
      const followers = [];
      const followerEntries = [];
      const seenF = new Set();
      for (let i = 0; i < followerEls.length; i++) {{
        const u = followerEls[i].getAttribute("data-if-follower");
        if (!u) continue;
        const lower = u.toLowerCase();
        if (seenF.has(lower)) continue;
        seenF.add(lower);
        const pk = followerEls[i].getAttribute("data-if-pk") || null;
        if (pk) cacheUserPk(u, pk, "demo");
        followers.push(u);
        followerEntries.push({{ username: u, user_id: pk }});
      }}
      const following = [];
      const followingEntries = [];
      const seenFg = new Set();
      for (let i = 0; i < followingEls.length; i++) {{
        const u = followingEls[i].getAttribute("data-if-following");
        if (!u) continue;
        const lower = u.toLowerCase();
        if (seenFg.has(lower)) continue;
        seenFg.add(lower);
        const pk = followingEls[i].getAttribute("data-if-pk") || null;
        if (pk) cacheUserPk(u, pk, "demo");
        following.push(u);
        followingEntries.push({{ username: u, user_id: pk }});
      }}
      persistPkCache("demo");
      window.__instafastMyFollowers = new Set(followers.map(function (u) {{ return u.toLowerCase(); }}));
      window.__instafastMyFollowing = new Set(following.map(function (u) {{ return u.toLowerCase(); }}));
      bridge.send({{
        type: "followers_sync",
        followers: followers,
        following: following,
        follower_entries: followerEntries,
        following_entries: followingEntries,
        reported_followers: followers.length,
        reported_following: following.length,
        complete: true
      }});
      bridge.send({{
        type: "followers_sync_progress",
        message: "Snapshot de seguidores enviado (" + followers.length + "/" + following.length + ")",
        finished: true,
        error: false
      }});
      showToast("Snapshot de seguidores enviado (" + followers.length + "/" + following.length + ")");
      return;
    }}

    if (followersSyncRunning) return;
    followersSyncRunning = true;
    followersSyncCancelled = false;

    let syncFinishedEmitted = false;
    let syncFinalError = false;
    let syncFinalMsg = tr("Sync finished.", "Sincronização finalizada.");

    function emitSyncProgress(message, finished, error) {{
      if (finished) {{
        syncFinishedEmitted = true;
        syncFinalError = Boolean(error);
        syncFinalMsg = String(message || "");
      }}
      bridge.send({{
        type: "followers_sync_progress",
        message: String(message || ""),
        finished: Boolean(finished),
        error: Boolean(error)
      }});
    }}

    try {{
      let userId = getCookie("ds_user_id");
      if (!userId) {{
        try {{
          const meResp = await apiFetch("/api/v1/accounts/current_user/?edit=true", {{
            credentials: "include",
            redirect: "manual",
            headers: igApiHeaders()
          }});
          const meParsed = await parseIgJsonResponse(meResp);
          if (meParsed.ok && meParsed.payload && meParsed.payload.user) {{
            const rawId = meParsed.payload.user.pk || meParsed.payload.user.id;
            if (rawId) userId = String(rawId);
          }}
        }} catch (_) {{}}
      }}

      if (!userId) {{
        const msg = tr("Please log in to Instagram first.", "Faça login no Instagram primeiro.");
        emitSyncProgress(msg, true, true);
        showToast(msg);
        return;
      }}

      ensurePkCacheScope(userId);

      // Read profile's reported follower_count / following_count (with web_profile_info fallback)
      let reportedFollowers = null;
      let reportedFollowing = null;
      try {{
        const infoResp = await apiFetch("/api/v1/users/" + encodeURIComponent(userId) + "/info/", {{
          credentials: "include",
          redirect: "manual",
          headers: igApiHeaders()
        }});
        const infoParsed = await parseIgJsonResponse(infoResp);
        if (infoParsed.authRequired || infoParsed.status === 401 || infoParsed.status === 403) {{
          const authMsg = tr("Session expired. Please log in to Instagram again.", "Sessão expirada. Faça login no Instagram novamente.");
          emitSyncProgress(authMsg, true, true);
          showToast(authMsg);
          return;
        }}
        if (infoParsed.ok && infoParsed.payload && infoParsed.payload.user) {{
          if (typeof infoParsed.payload.user.follower_count === "number") {{
            reportedFollowers = infoParsed.payload.user.follower_count;
          }}
          if (typeof infoParsed.payload.user.following_count === "number") {{
            reportedFollowing = infoParsed.payload.user.following_count;
          }}
        }}
      }} catch (_) {{}}
      if (reportedFollowers === null || reportedFollowing === null) {{
        try {{
          const metaU = extractViewerIdentityFromDom();
          const uname = metaU && metaU.username ? String(metaU.username).trim() : "";
          if (uname) {{
            const wpResp = await apiFetch("/api/v1/users/web_profile_info/?username=" + encodeURIComponent(uname), {{
              credentials: "include",
              redirect: "manual",
              headers: igApiHeaders()
            }});
            const wpParsed = await parseIgJsonResponse(wpResp);
            const u = wpParsed.ok && wpParsed.payload && wpParsed.payload.data && wpParsed.payload.data.user;
            if (u) {{
              if (reportedFollowers === null && u.edge_followed_by && typeof u.edge_followed_by.count === "number") {{
                reportedFollowers = u.edge_followed_by.count;
              }}
              if (reportedFollowing === null && u.edge_follow && typeof u.edge_follow.count === "number") {{
                reportedFollowing = u.edge_follow.count;
              }}
            }}
          }}
        }} catch (_) {{}}
      }}

      const retryDelaysMs = [
        getTiming("syncRetryMs1", 4000),
        getTiming("syncRetryMs2", 8000),
        getTiming("syncRetryMs3", 16000),
        getTiming("syncRetryMs4", 30000)
      ];
      const pageDelayMinMs = getTiming("syncPageDelayMinMs", 250);
      const pageDelayMaxMs = Math.max(pageDelayMinMs, getTiming("syncPageDelayMaxMs", 500));
      let streamAborted = false;
      const counts = {{ followers: 0, following: 0 }};

      function emitCombinedProgress() {{
        const fTot = reportedFollowers != null ? "/" + reportedFollowers : "";
        const gTot = reportedFollowing != null ? "/" + reportedFollowing : "";
        emitSyncProgress(
          "Sincronizando seguidores (" + counts.followers + fTot + ") · seguindo (" + counts.following + gTot + ")...",
          false,
          false
        );
      }}

      const paginate = async function (kind) {{
        const usernames = [];
        const entries = [];
        const seenUsers = new Set();
        const seenCursors = new Set();
        let maxId = null;

        for (let page = 0; page < 1000; page++) {{
          if (followersSyncCancelled) {{
            return {{ ok: false, cancelled: true, error: null, usernames: usernames, entries: entries }};
          }}
          if (streamAborted) {{
            return {{ ok: false, cancelled: false, error: null, usernames: usernames, entries: entries }};
          }}

          const qs = "count=50&search_surface=follow_list_page" + (maxId != null && maxId !== "" ? "&max_id=" + encodeURIComponent(maxId) : "");
          const url = "/api/v1/friendships/" + encodeURIComponent(userId) + "/" + kind + "/?" + qs;

          let parsed = null;
          let fetchedOk = false;
          let terminalErr = null;

          for (let attempt = 0; attempt <= retryDelaysMs.length; attempt++) {{
            if (followersSyncCancelled || streamAborted) break;
            let resp = null;
            try {{
              resp = await apiFetch(url, {{
                credentials: "include",
                redirect: "manual",
                headers: igApiHeaders()
              }});
            }} catch (_) {{
              resp = null;
            }}
            parsed = await parseIgJsonResponse(resp);

            if (parsed.ok && parsed.payload && Array.isArray(parsed.payload.users)) {{
              fetchedOk = true;
              break;
            }}

            const classified = classifyIgFailure(
              parsed,
              tr(
                "HTTP failure " + parsed.status + " while reading " + kind,
                "Falha HTTP " + parsed.status + " ao ler " + kind
              )
            );
            if (
              classified.outcome === "auth_required" ||
              classified.outcome === "checkpoint" ||
              classified.outcome === "hard_block"
            ) {{
              terminalErr = classified.error;
              break;
            }}

            const retryable =
              classified.outcome === "soft_rate_limit" ||
              parsed.status === 429 ||
              parsed.status >= 500 ||
              parsed.status === 0;
            if (!retryable || attempt >= retryDelaysMs.length) {{
              terminalErr = classified.error;
              break;
            }}

            const waitMs =
              parsed.retryAfterSecs && parsed.retryAfterSecs > 0
                ? Math.min(parsed.retryAfterSecs * 1000, getTiming("syncMaxRetryAfterMs", 60000))
                : retryDelaysMs[attempt];
            emitSyncProgress(
              tr("Waiting for Instagram sync rate limit (" + Math.max(1, Math.round(waitMs / 1000)) + "s)...", "Aguardando limite do Instagram na sincronização (" + Math.max(1, Math.round(waitMs / 1000)) + "s)..."),
              false,
              false
            );
            let left = waitMs;
            while (left > 0 && !followersSyncCancelled && !streamAborted) {{
              const chunk = Math.min(250, left);
              await sleepMs(chunk);
              left -= chunk;
            }}
          }}

          if (followersSyncCancelled) {{
            return {{ ok: false, cancelled: true, error: null, usernames: usernames, entries: entries }};
          }}
          if (streamAborted) {{
            return {{ ok: false, cancelled: false, error: terminalErr, usernames: usernames, entries: entries }};
          }}
          if (!fetchedOk || !parsed || !parsed.payload) {{
            streamAborted = true;
            return {{
              ok: false,
              cancelled: false,
              error:
                terminalErr ||
                tr(
                  "Error reading " + kind + " (HTTP " + (parsed ? parsed.status : 0) + ")",
                  "Erro ao ler " + kind + " (HTTP " + (parsed ? parsed.status : 0) + ")"
                ),
              usernames: usernames,
              entries: entries
            }};
          }}

          const data = parsed.payload;
          const users = Array.isArray(data.users) ? data.users : [];
          for (let i = 0; i < users.length; i++) {{
            const u = users[i];
            if (u && u.username) {{
              const uname = String(u.username);
              const lower = uname.toLowerCase();
              const rawPk = u.pk != null ? u.pk : (u.pk_id != null ? u.pk_id : u.id);
              const pkStr = rawPk != null && String(rawPk).trim() ? String(rawPk).trim() : null;
              if (pkStr) {{
                cacheUserPk(uname, pkStr, userId);
              }}
              if (!seenUsers.has(lower)) {{
                seenUsers.add(lower);
                usernames.push(uname);
                entries.push({{ username: uname, user_id: pkStr }});
              }}
            }}
          }}

          persistPkCache(userId);
          counts[kind] = usernames.length;
          emitCombinedProgress();

          if (data.next_max_id == null || String(data.next_max_id).trim() === "") {{
            return {{ ok: true, cancelled: false, error: null, usernames: usernames, entries: entries }};
          }}
          const nextCursor = String(data.next_max_id);
          if (seenCursors.has(nextCursor)) {{
            return {{ ok: true, cancelled: false, error: null, usernames: usernames, entries: entries }};
          }}
          seenCursors.add(nextCursor);
          maxId = nextCursor;

          const delay = pageDelayMinMs + Math.floor(Math.random() * (pageDelayMaxMs - pageDelayMinMs + 1));
          let left = delay;
          while (left > 0 && !followersSyncCancelled && !streamAborted) {{
            const chunk = Math.min(100, left);
            await sleepMs(chunk);
            left -= chunk;
          }}
        }}

        return {{ ok: true, cancelled: false, error: null, usernames: usernames, entries: entries }};
      }};

      emitSyncProgress("Sincronizando seguidores e seguindo em paralelo...", false, false);
      const results = await Promise.all([
        paginate("followers"),
        paginate("following")
      ]);
      const followersRes = results[0];
      const followingRes = results[1];

      if (followersSyncCancelled || followersRes.cancelled || followingRes.cancelled) {{
        persistPkCache(userId);
        emitSyncProgress(tr("Sync cancelled.", "Sincronização cancelada."), true, false);
        showToast(tr("Sync cancelled", "Sincronização cancelada"));
        return;
      }}

      // NEVER commit a truncated snapshot on stream error
      if (!followersRes.ok || !followingRes.ok) {{
        persistPkCache(userId);
        const failMsg =
          followersRes.error ||
          followingRes.error ||
          tr("Incomplete sync; snapshot discarded to avoid inaccurate data.", "Sincronização incompleta; snapshot descartado para evitar dados incorretos.");
        emitSyncProgress(failMsg, true, true);
        showToast(failMsg);
        return;
      }}

      persistPkCache(userId);
      window.__instafastMyFollowers = new Set(followersRes.usernames.map(function (u) {{ return u.toLowerCase(); }}));
      window.__instafastMyFollowing = new Set(followingRes.usernames.map(function (u) {{ return u.toLowerCase(); }}));
      bridge.send({{
        type: "followers_sync",
        followers: followersRes.usernames,
        following: followingRes.usernames,
        follower_entries: followersRes.entries,
        following_entries: followingRes.entries,
        reported_followers: reportedFollowers,
        reported_following: reportedFollowing,
        complete: true
      }});
      const doneMsg =
        tr("Followers synced (" + followersRes.usernames.length + " / " + followingRes.usernames.length + ")", "Seguidores sincronizados (" + followersRes.usernames.length + " / " + followingRes.usernames.length + ")");
      emitSyncProgress(doneMsg, true, false);
      showToast(doneMsg);
      enhanceProfileSection();
    }} catch (err) {{
      const errMsg =
        tr("Error syncing followers: ", "Erro ao sincronizar seguidores: ") +
        (err && err.message ? err.message : tr("network failure", "falha de rede"));
      emitSyncProgress(errMsg, true, true);
      showToast(errMsg);
    }} finally {{
      if (!syncFinishedEmitted) {{
        emitSyncProgress(syncFinalMsg, true, syncFinalError);
      }}
      followersSyncRunning = false;
      followersSyncCancelled = false;
    }}
  }}

  bridge.onSyncFollowers(runFollowersSync);

  // ── Target Profile Follower & Following Tracker ────────────────────────
  let targetSyncRunning = false;
  let targetSyncCancelled = false;

  if (typeof bridge.onCancelTargetFollowersSync === "function") {{
    bridge.onCancelTargetFollowersSync(function () {{
      if (targetSyncRunning) {{
        targetSyncCancelled = true;
      }}
    }});
  }}

  async function runTargetFollowersSync(cmd) {{
    const rawTarget = String((cmd && cmd.target_username) || "")
      .trim()
      .replace(/^https?:\/\/(www\.)?instagram\.com\//i, "")
      .replace(/^@+/, "")
      .split(/[/?#]/)[0]
      .trim()
      .toLowerCase();
    if (!rawTarget) return;

    if (targetSyncRunning) {{
      showToast(tr("A target sync is already running.", "Já existe uma sincronização de perfil em andamento."));
      return;
    }}
    targetSyncRunning = true;
    targetSyncCancelled = false;

    let finalSent = false;
    function emitTargetProgress(msg, finished, error) {{
      if (finished) finalSent = true;
      bridge.send({{
        type: "target_followers_sync_progress",
        target_username: rawTarget,
        message: String(msg || ""),
        finished: Boolean(finished),
        error: Boolean(error)
      }});
    }}

    try {{
      if (IS_DEMO_SANDBOX) {{
        const demoFollowers = [
          {{ username: "lucas.dev", user_id: "100010" }},
          {{ username: "rust.br", user_id: "100002" }}
        ];
        const demoFollowing = [
          {{ username: "lucas.dev", user_id: "100010" }},
          {{ username: "design.daily", user_id: "100003" }}
        ];
        bridge.send({{
          type: "target_followers_sync",
          target_username: rawTarget,
          target_user_id: "100001",
          followers: demoFollowers,
          following: demoFollowing
        }});
        emitTargetProgress(tr("Demo target synced.", "Perfil demo sincronizado."), true, false);
        return;
      }}

      emitTargetProgress(tr("Looking up @" + rawTarget + "...", "Consultando @" + rawTarget + "..."), false, false);
      const wpResp = await apiFetch("/api/v1/users/web_profile_info/?username=" + encodeURIComponent(rawTarget), {{
        credentials: "include",
        redirect: "manual",
        headers: igApiHeaders()
      }});
      const wpParsed = await parseIgJsonResponse(wpResp);
      if (wpParsed.authRequired || wpParsed.status === 401 || wpParsed.status === 403) {{
        const msg = tr("Session expired. Please log in to Instagram again.", "Sessão expirada. Faça login no Instagram novamente.");
        emitTargetProgress(msg, true, true);
        showToast(msg);
        return;
      }}
      const u = wpParsed.ok && wpParsed.payload && wpParsed.payload.data && wpParsed.payload.data.user;
      if (!u || !(u.id || u.pk)) {{
        const msg = tr("Profile @" + rawTarget + " not found.", "Perfil @" + rawTarget + " não encontrado.");
        emitTargetProgress(msg, true, true);
        showToast(msg);
        return;
      }}
      const targetUserId = String(u.id || u.pk);
      const isPrivate = Boolean(u.is_private);
      const followedByViewer = Boolean(u.followed_by_viewer);
      const viewerId = getCookie("ds_user_id");
      if (isPrivate && !followedByViewer && viewerId !== targetUserId) {{
        const msg = tr("Profile @" + rawTarget + " is private and you don't follow it.", "Perfil @" + rawTarget + " é privado e você não o segue.");
        emitTargetProgress(msg, true, true);
        showToast(msg);
        return;
      }}

      const reportedFollowers = u.edge_followed_by && typeof u.edge_followed_by.count === "number" ? u.edge_followed_by.count : null;
      const reportedFollowing = u.edge_follow && typeof u.edge_follow.count === "number" ? u.edge_follow.count : null;
      const retryDelaysMs = [4000, 8000, 16000];
      const counts = {{ followers: 0, following: 0 }};
      let aborted = false;

      function emitCounts() {{
        const fTot = reportedFollowers != null ? "/" + reportedFollowers : "";
        const gTot = reportedFollowing != null ? "/" + reportedFollowing : "";
        emitTargetProgress(
          tr(
            "Syncing @" + rawTarget + ": followers (" + counts.followers + fTot + ") · following (" + counts.following + gTot + ")...",
            "Sincronizando @" + rawTarget + ": seguidores (" + counts.followers + fTot + ") · seguindo (" + counts.following + gTot + ")..."
          ),
          false,
          false
        );
      }}

      async function paginateTarget(kind) {{
        const entries = [];
        const seenUsers = new Set();
        const seenCursors = new Set();
        let maxId = "";
        while (!targetSyncCancelled && !aborted) {{
          let qs = "count=50";
          if (maxId) qs += "&max_id=" + encodeURIComponent(maxId);
          const url = "/api/v1/friendships/" + encodeURIComponent(targetUserId) + "/" + kind + "/?" + qs;
          let parsed = null;
          for (let attempt = 0; attempt <= retryDelaysMs.length; attempt++) {{
            if (targetSyncCancelled || aborted) return {{ ok: false, cancelled: true, entries: [] }};
            const resp = await apiFetch(url, {{ credentials: "include", redirect: "manual", headers: igApiHeaders() }});
            parsed = await parseIgJsonResponse(resp);
            if (parsed.ok) break;
            if (parsed.status === 429 && attempt < retryDelaysMs.length) {{
              await sleepMs(retryDelaysMs[attempt]);
              continue;
            }}
            aborted = true;
            return {{ ok: false, cancelled: false, error: parsed.detail || ("HTTP " + (parsed.status || 0)), entries: [] }};
          }}
          const data = (parsed && parsed.payload) || {{}};
          const users = Array.isArray(data.users) ? data.users : [];
          for (let i = 0; i < users.length; i++) {{
            const item = users[i];
            const uname = item && item.username ? String(item.username).trim() : "";
            if (!uname) continue;
            const lower = uname.toLowerCase();
            if (!seenUsers.has(lower)) {{
              seenUsers.add(lower);
              const pkStr = item.pk != null ? String(item.pk) : (item.id != null ? String(item.id) : null);
              entries.push({{ username: uname, user_id: pkStr }});
            }}
          }}
          counts[kind] = entries.length;
          emitCounts();
          if (data.next_max_id == null || String(data.next_max_id).trim() === "") {{
            return {{ ok: true, cancelled: false, entries: entries }};
          }}
          const nextCursor = String(data.next_max_id);
          if (seenCursors.has(nextCursor)) {{
            return {{ ok: true, cancelled: false, entries: entries }};
          }}
          seenCursors.add(nextCursor);
          maxId = nextCursor;
          await sleepMs(280 + Math.floor(Math.random() * 240));
        }}
        return {{ ok: false, cancelled: targetSyncCancelled, entries: [] }};
      }}

      emitTargetProgress(
        tr("Syncing @" + rawTarget + " followers and following...", "Sincronizando seguidores e seguindo de @" + rawTarget + "..."),
        false,
        false
      );
      const [fRes, gRes] = await Promise.all([paginateTarget("followers"), paginateTarget("following")]);
      if (targetSyncCancelled || fRes.cancelled || gRes.cancelled) {{
        emitTargetProgress(tr("Target sync cancelled.", "Sincronização do perfil cancelada."), true, false);
        return;
      }}
      if (!fRes.ok || !gRes.ok) {{
        const errTxt = fRes.error || gRes.error || tr("Incomplete target sync; snapshot discarded.", "Sincronização incompleta; snapshot descartado.");
        emitTargetProgress(errTxt, true, true);
        showToast(errTxt);
        return;
      }}

      bridge.send({{
        type: "target_followers_sync",
        target_username: rawTarget,
        target_user_id: targetUserId,
        followers: fRes.entries,
        following: gRes.entries
      }});
      const okMsg = tr(
        "Synced @" + rawTarget + " (" + fRes.entries.length + " followers · " + gRes.entries.length + " following)",
        "Sincronizado @" + rawTarget + " (" + fRes.entries.length + " seguidores · " + gRes.entries.length + " seguindo)"
      );
      emitTargetProgress(okMsg, true, false);
      showToast(okMsg);
    }} catch (err) {{
      emitTargetProgress(tr("Target sync error: ", "Erro ao sincronizar perfil: ") + (err && err.message ? err.message : "network"), true, true);
    }} finally {{
      if (!finalSent) emitTargetProgress("", true, false);
      targetSyncRunning = false;
      targetSyncCancelled = false;
    }}
  }}

  if (typeof bridge.onSyncTargetFollowers === "function") {{
    bridge.onSyncTargetFollowers(runTargetFollowersSync);
  }}

  // ── Automated Non-Reciprocal Unfollow Engine (2026 Polaris Protocol) ────
  let autoUnfollowRunning = false;
  let autoUnfollowStopping = false;
  let autoUnfollowStop = false;
  let autoUnfollowPaused = false;
  let autoUnfollowDonePromise = null;

  bridge.onPauseAutoUnfollow(function () {{
    if (autoUnfollowRunning && !autoUnfollowStop) {{
      autoUnfollowPaused = true;
    }}
  }});

  bridge.onResumeAutoUnfollow(function () {{
    if (autoUnfollowRunning && autoUnfollowPaused) {{
      autoUnfollowPaused = false;
    }}
  }});

  bridge.onStopAutoUnfollow(function () {{
    if (autoUnfollowRunning) {{
      autoUnfollowStop = true;
      autoUnfollowStopping = true;
      autoUnfollowPaused = false;
    }} else {{
      bridge.send({{
        type: "unfollow_progress",
        message: tr("Interrupted.", "Interrompido."),
        done: 0,
        total: 0,
        running: false,
        state: "stopped",
        succeeded: 0,
        skipped: 0,
        failed: 0,
        cooldown_secs_remaining: 0,
        rate_per_min: 0,
        eta_secs: 0,
        error_detail: null,
        run_id: null
      }});
    }}
  }});

  async function lookupUserPkForUnfollow(username, accountId) {{
    const key = String(username || "").trim().replace(/^@/, "").toLowerCase();
    if (!key) {{
      return {{ pk: null, outcome: "not_found", error: tr("Empty username.", "Nome de usuário vazio."), retryAfterSecs: null }};
    }}
    ensurePkCacheScope(accountId);
    if (userPkCache.has(key)) {{
      return {{ pk: userPkCache.get(key), outcome: "ok", error: null, retryAfterSecs: null }};
    }}

    let sawNotFoundOrCleanMiss = false;
    let lastError = tr("Could not find user ID for @" + key, "Não foi possível localizar o ID de @" + key);

    // 1. Primary: GET /api/v1/users/web_profile_info/?username=...
    try {{
      const resp = await apiFetch("/api/v1/users/web_profile_info/?username=" + encodeURIComponent(key), {{
        credentials: "include",
        redirect: "manual",
        headers: igApiHeaders()
      }});
      const parsed = await parseIgJsonResponse(resp);
      if (parsed.ok && parsed.payload) {{
        const userObj = parsed.payload.data && parsed.payload.data.user;
        const pk = userObj && (userObj.id || userObj.pk);
        if (pk) {{
          cacheUserPk(key, pk, accountId);
          persistPkCache(accountId);
          return {{ pk: String(pk), outcome: "ok", error: null, retryAfterSecs: null }};
        }}
        sawNotFoundOrCleanMiss = true;
      }} else {{
        const c = classifyIgFailure(
          parsed,
          tr(
            "HTTP failure " + parsed.status + " while looking up @" + key,
            "Falha HTTP " + parsed.status + " ao consultar @" + key
          )
        );
        if (
          c.outcome === "auth_required" ||
          c.outcome === "checkpoint" ||
          c.outcome === "hard_block" ||
          c.outcome === "soft_rate_limit"
        ) {{
          return {{ pk: null, outcome: c.outcome, error: c.error, retryAfterSecs: c.retryAfterSecs }};
        }}
        if (c.outcome === "not_found") {{
          sawNotFoundOrCleanMiss = true;
        }} else {{
          lastError = c.error;
        }}
      }}
    }} catch (err) {{
      lastError = err && err.message ? err.message : lastError;
    }}

    // 2. Fallback: GET /api/v1/fbsearch/topsearch_flat/?query=... (exact username match)
    try {{
      const resp = await apiFetch("/api/v1/fbsearch/topsearch_flat/?query=" + encodeURIComponent(key), {{
        credentials: "include",
        redirect: "manual",
        headers: igApiHeaders()
      }});
      const parsed = await parseIgJsonResponse(resp);
      if (parsed.ok && parsed.payload && Array.isArray(parsed.payload.list)) {{
        const list = parsed.payload.list;
        for (let i = 0; i < list.length; i++) {{
          const u = list[i] && list[i].user;
          if (u && typeof u.username === "string" && u.username.toLowerCase() === key) {{
            const pk = u.pk || u.pk_id || u.id;
            if (pk) {{
              cacheUserPk(key, pk, accountId);
              persistPkCache(accountId);
              return {{ pk: String(pk), outcome: "ok", error: null, retryAfterSecs: null }};
            }}
          }}
        }}
        sawNotFoundOrCleanMiss = true;
      }} else if (!parsed.ok) {{
        const c = classifyIgFailure(
          parsed,
          tr(
            "HTTP failure " + parsed.status + " in top search for @" + key,
            "Falha HTTP " + parsed.status + " no topsearch para @" + key
          )
        );
        if (
          c.outcome === "auth_required" ||
          c.outcome === "checkpoint" ||
          c.outcome === "hard_block" ||
          c.outcome === "soft_rate_limit"
        ) {{
          return {{ pk: null, outcome: c.outcome, error: c.error, retryAfterSecs: c.retryAfterSecs }};
        }}
        if (c.outcome === "not_found") sawNotFoundOrCleanMiss = true;
        else lastError = c.error;
      }}
    }} catch (err) {{
      lastError = err && err.message ? err.message : lastError;
    }}

    // 3. Fallback: GET /api/v1/users/search/?q=... (exact username match)
    try {{
      const resp = await apiFetch("/api/v1/users/search/?q=" + encodeURIComponent(key), {{
        credentials: "include",
        redirect: "manual",
        headers: igApiHeaders()
      }});
      const parsed = await parseIgJsonResponse(resp);
      if (parsed.ok && parsed.payload && Array.isArray(parsed.payload.users)) {{
        const users = parsed.payload.users;
        for (let i = 0; i < users.length; i++) {{
          const u = users[i];
          if (u && typeof u.username === "string" && u.username.toLowerCase() === key) {{
            const pk = u.pk || u.pk_id || u.id;
            if (pk) {{
              cacheUserPk(key, pk, accountId);
              persistPkCache(accountId);
              return {{ pk: String(pk), outcome: "ok", error: null, retryAfterSecs: null }};
            }}
          }}
        }}
        sawNotFoundOrCleanMiss = true;
      }} else if (!parsed.ok) {{
        const c = classifyIgFailure(
          parsed,
          tr(
            "HTTP failure " + parsed.status + " while searching for @" + key,
            "Falha HTTP " + parsed.status + " na busca por @" + key
          )
        );
        if (
          c.outcome === "auth_required" ||
          c.outcome === "checkpoint" ||
          c.outcome === "hard_block" ||
          c.outcome === "soft_rate_limit"
        ) {{
          return {{ pk: null, outcome: c.outcome, error: c.error, retryAfterSecs: c.retryAfterSecs }};
        }}
        if (c.outcome === "not_found") sawNotFoundOrCleanMiss = true;
        else lastError = c.error;
      }}
    }} catch (err) {{
      lastError = err && err.message ? err.message : lastError;
    }}

    if (sawNotFoundOrCleanMiss) {{
      return {{
        pk: null,
        outcome: "not_found",
        error: tr("Account @" + key + " not found or deactivated.", "Conta @" + key + " não encontrada ou desativada."),
        retryAfterSecs: null
      }};
    }}
    return {{ pk: null, outcome: "error", error: lastError, retryAfterSecs: null }};
  }}

  const DEFAULT_UNFOLLOW_GRAPHQL_OPS = [
    {{
      docId: "36125934623721145",
      friendly: "usePolarisToggleFollowUserUnfollowMutation"
    }},
    {{
      docId: "25174972798866458",
      friendly: "usePolarisFollowUserUnfollowMutation"
    }}
  ];

  async function runSingleGraphqlUnfollowOp(pk, username, m, docId, friendly) {{
    const params = new URLSearchParams();
    const baseSource =
      (m.unfollowBaseParams && typeof m.unfollowBaseParams === "object" && m.unfollowBaseParams) ||
      (m.graphqlBaseParams && typeof m.graphqlBaseParams === "object" && m.graphqlBaseParams) ||
      null;
    if (baseSource) {{
      const baseKeys = Object.keys(baseSource);
      for (let i = 0; i < baseKeys.length; i++) {{
        params.set(baseKeys[i], String(baseSource[baseKeys[i]]));
      }}
    }}
    params.set("fb_dtsg", String(m.fbDtsg));
    params.set("jazoest", computeJazoest(m.fbDtsg));
    params.set("lsd", String(m.lsd));
    params.set("fb_api_caller_class", "RelayModern");
    params.set("fb_api_req_friendly_name", friendly);
    params.set("doc_id", String(docId));
    const vars =
      friendly === "usePolarisFollowUserUnfollowMutation"
        ? {{ target_user_id: String(pk) }}
        : {{
            target_user_id: String(pk),
            container_module: "profile",
            nav_chain: m.navChain || "",
            media_id_attribution: null
          }};
    params.set("variables", JSON.stringify(vars));
    params.set("server_timestamps", "true");

    let resp = null;
    try {{
      resp = await apiFetch("/api/graphql", {{
        method: "POST",
        credentials: "include",
        redirect: "manual",
        headers: igApiHeaders({{
          "Content-Type": "application/x-www-form-urlencoded",
          "X-FB-LSD": String(m.lsd),
          "X-FB-Friendly-Name": friendly
        }}),
        body: params.toString()
      }});
    }} catch (err) {{
      return {{
        outcome: "error",
        error: err && err.message ? err.message : tr("Network error in the GraphQL fallback", "Erro de rede no fallback GraphQL"),
        retryAfterSecs: null,
        endpointUsed: "graphql_xdt_destroy_friendship"
      }};
    }}

    const parsed = await parseIgJsonResponse(resp);
    if (
      parsed.ok &&
      parsed.payload &&
      !(Array.isArray(parsed.payload.errors) && parsed.payload.errors.length > 0) &&
      parsed.payload.data &&
      parsed.payload.data.xdt_destroy_friendship
    ) {{
      const xdt = parsed.payload.data.xdt_destroy_friendship;
      if (!xdt.friendship_status || xdt.friendship_status.following === false) {{
        return {{
          outcome: "unfollowed",
          error: null,
          retryAfterSecs: null,
          endpointUsed: "graphql_xdt_destroy_friendship",
          switchedToGraphql: true
        }};
      }}
    }}

    const c = classifyIgFailure(
      parsed,
      tr(
        "GraphQL HTTP failure " + parsed.status + " while unfollowing @" + username,
        "Falha GraphQL HTTP " + parsed.status + " ao deixar de seguir @" + username
      )
    );
    // HTTP 404 on /api/graphql means endpoint/doc_id error, never "user not found"
    const gqlOutcome = c.outcome === "not_found" ? "error" : c.outcome;
    return {{
      outcome: gqlOutcome,
      error: c.error,
      retryAfterSecs: c.retryAfterSecs,
      endpointUsed: "graphql_xdt_destroy_friendship"
    }};
  }}

  async function destroyUserViaGraphql(pk, username, meta) {{
    const m = meta || getPolarisMeta();
    if (!m || !m.fbDtsg || !m.lsd) {{
      return null;
    }}
    const ops = [];
    if (m.unfollowDocId) {{
      ops.push({{
        docId: String(m.unfollowDocId),
        friendly: m.unfollowFriendlyName || "usePolarisToggleFollowUserUnfollowMutation"
      }});
    }}
    for (let i = 0; i < DEFAULT_UNFOLLOW_GRAPHQL_OPS.length; i++) {{
      const defOp = DEFAULT_UNFOLLOW_GRAPHQL_OPS[i];
      if (!ops.some(function (o) {{ return o.docId === defOp.docId; }})) {{
        ops.push(defOp);
      }}
    }}
    let lastRes = null;
    for (let i = 0; i < ops.length; i++) {{
      const res = await runSingleGraphqlUnfollowOp(pk, username, m, ops[i].docId, ops[i].friendly);
      lastRes = res;
      if (
        res.outcome === "unfollowed" ||
        res.outcome === "already_unfollowed" ||
        res.outcome === "not_found" ||
        res.outcome === "hard_block" ||
        res.outcome === "soft_rate_limit" ||
        res.outcome === "checkpoint" ||
        res.outcome === "auth_required"
      ) {{
        return res;
      }}
      // Only try the next default doc_id if the current one failed with a generic schema/doc_id error
    }}
    return lastRes;
  }}

  async function destroyUserFriendship(pk, username, opts) {{
    const preferGraphql = Boolean(opts && opts.preferGraphql);
    const graphqlBlocked = Boolean(opts && opts.graphqlBlocked);
    const meta = getPolarisMeta();

    // If REST already hit a rate-limit/block and GraphQL succeeded earlier in this run,
    // keep calling the browser's GraphQL mutation directly without hammering REST.
    if (preferGraphql && !graphqlBlocked && meta && meta.fbDtsg && meta.lsd) {{
      const gqlDirect = await destroyUserViaGraphql(pk, username, meta);
      if (gqlDirect) {{
        if (
          gqlDirect.outcome === "unfollowed" ||
          gqlDirect.outcome === "already_unfollowed" ||
          gqlDirect.outcome === "not_found" ||
          gqlDirect.outcome === "hard_block" ||
          gqlDirect.outcome === "soft_rate_limit" ||
          gqlDirect.outcome === "checkpoint" ||
          gqlDirect.outcome === "auth_required"
        ) {{
          return gqlDirect;
        }}
      }}
    }}

    const headers = igApiHeaders({{
      "Content-Type": "application/x-www-form-urlencoded"
    }});
    const body = buildPolarisDestroyBody(pk, meta);

    let resp = null;
    try {{
      resp = await apiFetch("/api/v1/friendships/destroy/" + encodeURIComponent(pk) + "/", {{
        method: "POST",
        credentials: "include",
        redirect: "manual",
        headers: headers,
        body: body
      }});
    }} catch (err) {{
      return {{
        outcome: "error",
        error:
          err && err.message ? err.message : tr("Network error while unfollowing @" + username, "Erro de rede ao deixar de seguir @" + username),
        retryAfterSecs: null,
        endpointUsed: "rest_destroy"
      }};
    }}

    const parsed = await parseIgJsonResponse(resp);
    if (
      parsed.ok &&
      parsed.payload &&
      parsed.payload.status === "ok" &&
      (!parsed.payload.friendship_status || parsed.payload.friendship_status.following === false)
    ) {{
      const already = parsed.payload.previous_following === false;
      return {{
        outcome: already ? "already_unfollowed" : "unfollowed",
        error: null,
        retryAfterSecs: null,
        endpointUsed: "rest_destroy"
      }};
    }}

    const classified = classifyIgFailure(
      parsed,
      tr(
        "HTTP failure " + parsed.status + " while unfollowing @" + username,
        "Falha HTTP " + parsed.status + " ao deixar de seguir @" + username
      )
    );

    // Fallback to browser Web GraphQL (`xdt_destroy_friendship`) when:
    // 1. REST returned feedback_required (hard_block), 429 (soft_rate_limit), or HTTP 403 / 302 redirect
    //    while the browser still holds an active `ds_user_id` session cookie — Meta frequently
    //    rejects legacy REST `/api/v1/friendships/destroy/` separately from the browser GraphQL UI;
    // 2. Or REST returned non-auth 400/404 (not explicit "User not found").
    const isExplicitUserNotFound =
      parsed.status === 404 &&
      parsed.payload &&
      typeof parsed.payload.message === "string" &&
      /user not found/i.test(parsed.payload.message);
    const hasSessionCookie = Boolean(getCookie("ds_user_id"));
    const restRedirectWhileLoggedIn = Boolean(parsed.redirect && hasSessionCookie);
    const rest403WhileLoggedIn = parsed.status === 403 && hasSessionCookie && classified.outcome !== "auth_required";
    const eligibleForGqlFallback =
      !graphqlBlocked &&
      !isExplicitUserNotFound &&
      classified.outcome !== "checkpoint" &&
      classified.outcome !== "already_unfollowed" &&
      (
        classified.outcome === "hard_block" ||
        classified.outcome === "soft_rate_limit" ||
        rest403WhileLoggedIn ||
        restRedirectWhileLoggedIn ||
        (classified.outcome !== "auth_required" && (parsed.status === 400 || parsed.status === 404))
      ) &&
      Boolean(meta && meta.fbDtsg && meta.lsd);

    if (eligibleForGqlFallback) {{
      const gqlRes = await destroyUserViaGraphql(pk, username, meta);
      if (gqlRes) {{
        if (
          gqlRes.outcome === "unfollowed" ||
          gqlRes.outcome === "already_unfollowed"
        ) {{
          gqlRes.switchedToGraphql =
            classified.outcome === "hard_block" ||
            classified.outcome === "soft_rate_limit" ||
            rest403WhileLoggedIn ||
            restRedirectWhileLoggedIn;
          return gqlRes;
        }}
        if (
          gqlRes.outcome === "hard_block" ||
          gqlRes.outcome === "soft_rate_limit" ||
          gqlRes.outcome === "checkpoint" ||
          gqlRes.outcome === "auth_required"
        ) {{
          gqlRes.graphqlFailed = true;
          return gqlRes;
        }}
      }}
    }}

    return {{
      outcome: classified.outcome,
      error: classified.error,
      retryAfterSecs: classified.retryAfterSecs,
      endpointUsed: "rest_destroy",
      graphqlFailed: eligibleForGqlFallback
    }};
  }}

  async function precheckFriendshipsShowMany(targets, onChunkCheck) {{
    const statusMap = new Map();
    const knownPks = [];
    const seenPks = new Set();
    for (let i = 0; i < targets.length; i++) {{
      const pk = targets[i].user_id;
      if (pk && !seenPks.has(pk)) {{
        seenPks.add(pk);
        knownPks.push(pk);
      }}
    }}
    if (knownPks.length < 3) return statusMap;

    const meta = getPolarisMeta();
    const csrf = getCsrfToken(meta);
    for (let offset = 0; offset < knownPks.length; offset += 100) {{
      if (typeof onChunkCheck === "function") {{
        const proceed = await onChunkCheck();
        if (!proceed) return statusMap;
      }}
      const chunk = knownPks.slice(offset, offset + 100);
      const params = new URLSearchParams();
      params.set("user_ids", chunk.join(","));
      if (meta && meta.fbDtsg) params.set("fb_dtsg", String(meta.fbDtsg));
      const jazoestSeed = meta && meta.fbDtsg ? String(meta.fbDtsg) : csrf;
      const jazoest = computeJazoest(jazoestSeed);
      if (jazoest) params.set("jazoest", jazoest);

      try {{
        const resp = await apiFetch("/api/v1/friendships/show_many/", {{
          method: "POST",
          credentials: "include",
          redirect: "manual",
          headers: igApiHeaders({{ "Content-Type": "application/x-www-form-urlencoded" }}),
          body: params.toString()
        }});
        const parsed = await parseIgJsonResponse(resp);
        if (!parsed.ok || !parsed.payload || !parsed.payload.friendship_statuses) {{
          // Gracefully ignore show_many error and proceed with normal unfollow
          break;
        }}
        const statuses = parsed.payload.friendship_statuses;
        const pks = Object.keys(statuses);
        for (let j = 0; j < pks.length; j++) {{
          const st = statuses[pks[j]];
          if (st && typeof st === "object") {{
            statusMap.set(String(pks[j]), st);
          }}
        }}
      }} catch (_) {{
        break;
      }}
    }}
    return statusMap;
  }}

  function normalizeUnfollowTargets(cmd) {{
    const out = [];
    const seen = new Set();
    if (cmd && Array.isArray(cmd.targets) && cmd.targets.length > 0) {{
      for (let i = 0; i < cmd.targets.length; i++) {{
        const t = cmd.targets[i];
        if (!t || !t.username) continue;
        const uname = String(t.username).trim().replace(/^@/, "");
        const lower = uname.toLowerCase();
        if (!uname || seen.has(lower)) continue;
        seen.add(lower);
        const uid = t.user_id != null && String(t.user_id).trim() ? String(t.user_id).trim() : null;
        out.push({{ username: uname, user_id: uid }});
      }}
    }} else if (cmd && Array.isArray(cmd.usernames)) {{
      for (let i = 0; i < cmd.usernames.length; i++) {{
        const uname = String(cmd.usernames[i] || "").trim().replace(/^@/, "");
        const lower = uname.toLowerCase();
        if (!uname || seen.has(lower)) continue;
        seen.add(lower);
        out.push({{ username: uname, user_id: null }});
      }}
    }}
    return out;
  }}

  async function runAutoUnfollow(cmd, targets) {{
    const total = targets.length;
    const runId = cmd && cmd.run_id ? String(cmd.run_id) : null;
    const accountId = resolvePkAccountScope();
    ensurePkCacheScope(accountId);

    // Hydrate target.user_id from local cache (and populate cache from passed user_ids)
    for (let i = 0; i < targets.length; i++) {{
      const t = targets[i];
      const lower = t.username.toLowerCase();
      if (t.user_id) {{
        cacheUserPk(t.username, t.user_id, accountId);
      }} else if (userPkCache.has(lower)) {{
        t.user_id = userPkCache.get(lower);
      }}
    }}

    const delayMinMs =
      cmd && typeof cmd.delay_min_ms === "number" && cmd.delay_min_ms > 0
        ? Math.floor(cmd.delay_min_ms)
        : Math.max(0, Math.round((Number(cmd && cmd.delay_min_secs) || 0) * 1000));
    const rawDelayMaxMs =
      cmd && typeof cmd.delay_max_ms === "number" && cmd.delay_max_ms > 0
        ? Math.floor(cmd.delay_max_ms)
        : Math.max(0, Math.round((Number(cmd && cmd.delay_max_secs) || 0) * 1000));
    const delayMaxMs = Math.max(delayMinMs, rawDelayMaxMs);
    const burstSize = Math.max(0, Math.floor(Number(cmd && cmd.burst_size) || 0));
    const burstPauseMinSecs = Math.max(0, Math.floor(Number(cmd && cmd.burst_pause_min_secs) || 0));
    const burstPauseMaxSecs = Math.max(
      burstPauseMinSecs,
      Math.floor(Number(cmd && cmd.burst_pause_max_secs) || burstPauseMinSecs)
    );
    const precheckShowMany = cmd ? cmd.precheck_show_many !== false : true;
    const isRiskyMode = String((cmd && cmd.profile) || "").toLowerCase() === "risky";
    const hourlyCap = Math.max(0, Math.floor(Number(cmd && cmd.hourly_cap) || 0));
    const dailyCap = Math.max(0, Math.floor(Number(cmd && cmd.daily_cap) || 0));
    const alreadyDoneHour = Math.max(0, Math.floor(Number(cmd && cmd.already_done_hour) || 0));
    const alreadyDoneDay = Math.max(0, Math.floor(Number(cmd && cmd.already_done_day) || 0));

    let resolveDone = null;
    autoUnfollowDonePromise = new Promise(function (r) {{ resolveDone = r; }});
    autoUnfollowRunning = true;
    autoUnfollowStopping = false;
    autoUnfollowStop = false;
    autoUnfollowPaused = false;

    const startedAt = Date.now();
    let pausedDurationMs = 0;
    let sessionSucceeded = 0;
    let sessionSkipped = 0;
    let sessionFailed = 0;
    let burstWrites = 0;
    let consecutiveErrors = 0;
    let consecutiveSoft429 = 0;
    let sessionSoft429Count = 0;
    let lastErrorDetail = null;
    let terminalEmitted = false;
    let sessionPreferGraphql = false;
    let sessionGraphqlBlocked = false;

    function computeRateAndEta(cooldownSecs) {{
      const processed = sessionSucceeded + sessionSkipped + sessionFailed;
      const remaining = Math.max(0, total - processed);
      const elapsedSecs = Math.max(1, (Date.now() - startedAt - pausedDurationMs) / 1000);
      const basis = sessionSucceeded > 0 ? sessionSucceeded : processed;
      const ratePerMin = basis > 0 ? Math.round(((basis / elapsedSecs) * 60) * 10) / 10 : 0;
      let etaSecs = 0;
      if (remaining > 0) {{
        if (sessionSucceeded >= 2 && elapsedSecs >= 2) {{
          etaSecs = Math.round(remaining / (sessionSucceeded / elapsedSecs));
        }} else {{
          const avgItemSecs = (delayMinMs + delayMaxMs) / 2000 + 0.6;
          const expectedBursts = burstSize > 0 ? Math.floor(remaining / burstSize) : 0;
          const avgBurstSecs = (burstPauseMinSecs + burstPauseMaxSecs) / 2;
          etaSecs = Math.max(1, Math.round(remaining * avgItemSecs + expectedBursts * avgBurstSecs));
        }}
        if (cooldownSecs > 0) etaSecs += cooldownSecs;
      }}
      return {{ ratePerMin: ratePerMin, etaSecs: etaSecs }};
    }}

    function emitProgress(opts) {{
      const st = opts.state || "running";
      const running = Boolean(opts.running);
      const cooldown = Math.max(0, Math.floor(Number(opts.cooldownSecs) || 0));
      const processed = sessionSucceeded + sessionSkipped + sessionFailed;
      const metrics = computeRateAndEta(cooldown);
      if (!running) terminalEmitted = true;
      bridge.send({{
        type: "unfollow_progress",
        message: String(opts.message || ""),
        done: processed,
        total: total,
        running: running,
        state: st,
        succeeded: sessionSucceeded,
        skipped: sessionSkipped,
        failed: sessionFailed,
        cooldown_secs_remaining: cooldown,
        rate_per_min: metrics.ratePerMin,
        eta_secs: running ? metrics.etaSecs : 0,
        error_detail: opts.errorDetail != null ? String(opts.errorDetail) : null,
        run_id: runId
      }});
    }}

    function emitResult(opts) {{
      const processed = sessionSucceeded + sessionSkipped + sessionFailed;
      const remaining = Math.max(0, total - processed);
      bridge.send({{
        type: "unfollow_result",
        username: String(opts.username || ""),
        user_id: opts.userId ? String(opts.userId) : null,
        success: Boolean(opts.success),
        remaining: remaining,
        error: opts.error != null ? String(opts.error) : null,
        rate_limited: Boolean(opts.rateLimited),
        outcome: String(opts.outcome || "error"),
        retry_after_secs: opts.retryAfterSecs != null ? Math.floor(Number(opts.retryAfterSecs)) : null,
        endpoint_used: opts.endpointUsed ? String(opts.endpointUsed) : null,
        run_id: runId
      }});
    }}

    async function waitIfPaused() {{
      if (!autoUnfollowPaused || autoUnfollowStop) return;
      const pauseStart = Date.now();
      const processed = sessionSucceeded + sessionSkipped + sessionFailed;
      emitProgress({{
        state: "paused",
        running: true,
        message:
          tr(
            "Batch paused (" + processed + "/" + total + "). Click Resume to continue.",
            "Lote pausado (" + processed + "/" + total + "). Clique em Continuar para retomar."
          )
      }});
      const pollMs = getTiming("pausePollMs", 200);
      while (autoUnfollowPaused && !autoUnfollowStop) {{
        await sleepMs(pollMs);
      }}
      pausedDurationMs += Date.now() - pauseStart;
      if (!autoUnfollowStop) {{
        emitProgress({{
          state: "running",
          running: true,
          message: tr(
            "Resuming batch (" + processed + "/" + total + ")...",
            "Retomando lote (" + processed + "/" + total + ")..."
          )
        }});
      }}
    }}

    async function runInterruptibleCooldown(totalSecs, reasonLabel, errorDetail) {{
      let remainingSecs = Math.max(1, Math.ceil(totalSecs));
      const tickMs = getTiming("cooldownTickMs", 1000);
      while (remainingSecs > 0) {{
        if (autoUnfollowStop) return "stopped";
        if (autoUnfollowPaused) {{
          await waitIfPaused();
          if (autoUnfollowStop) return "stopped";
        }}
        emitProgress({{
          state: "cooldown",
          running: true,
          cooldownSecs: remainingSecs,
          errorDetail: errorDetail || null,
          message:
            tr(
              reasonLabel + " (" + remainingSecs + "s remaining)...",
              reasonLabel + " (" + remainingSecs + "s restantes)..."
            )
        }});
        let chunkLeft = tickMs;
        while (chunkLeft > 0 && !autoUnfollowStop && !autoUnfollowPaused) {{
          const step = Math.min(250, chunkLeft);
          await sleepMs(step);
          chunkLeft -= step;
        }}
        if (!autoUnfollowPaused) {{
          remainingSecs -= 1;
        }}
      }}
      if (autoUnfollowStop) return "stopped";
      emitProgress({{
        state: "running",
        running: true,
        cooldownSecs: 0,
        message: tr("Cooldown finished; resuming batch...", "Cooldown concluído; retomando lote...")
      }});
      return "done";
    }}

    async function sleepJitteredDelay(ms) {{
      let left = Math.max(0, Math.round(ms));
      let lastEmit = 0;
      while (left > 0) {{
        if (autoUnfollowStop) return "stopped";
        if (autoUnfollowPaused) {{
          await waitIfPaused();
          if (autoUnfollowStop) return "stopped";
        }}
        const now = Date.now();
        if (left >= 1200 && now - lastEmit >= 1500) {{
          lastEmit = now;
          const processed = sessionSucceeded + sessionSkipped + sessionFailed;
          const secsLeft = Math.max(1, Math.ceil(left / 1000));
          emitProgress({{
            state: "running",
            running: true,
            message: tr("Unfollowing (" + processed + "/" + total + ") · next in " + secsLeft + "s...", "Deixando de seguir (" + processed + "/" + total + ") · próximo em " + secsLeft + "s...")
          }});
        }}
        const step = Math.min(250, left);
        await sleepMs(step);
        left -= step;
      }}
      return autoUnfollowStop ? "stopped" : "done";
    }}

    function emitStopped() {{
      const processed = sessionSucceeded + sessionSkipped + sessionFailed;
      emitProgress({{
        state: "stopped",
        running: false,
        cooldownSecs: 0,
        message: tr("Stopped by user (" + processed + "/" + total + ").", "Interrompido pelo usuário (" + processed + "/" + total + ").")
      }});
    }}

    emitProgress({{
      state: "running",
      running: true,
      message: tr("Starting batch (" + total + " accounts)...", "Iniciando lote (" + total + " contas)...")
    }});

    try {{
      let workQueue = targets.slice();

      // Batch pre-check via POST /api/v1/friendships/show_many/ (or demo simulation)
      if (precheckShowMany && workQueue.length >= 3) {{
        if (IS_DEMO_SANDBOX) {{
          const filtered = [];
          for (let i = 0; i < workQueue.length; i++) {{
            const t = workQueue[i];
            const safeU = t.username.replace(/["\\]/g, "\\$&");
            const pill = document.querySelector('[data-if-following="' + safeU + '"]');
            const demoSt = pill ? pill.getAttribute("data-if-demo-status") : null;
            if (demoSt === "already_unfollowed" || demoSt === "mutual") {{
              sessionSkipped += 1;
              if (pill && demoSt === "already_unfollowed") pill.removeAttribute("data-if-following");
              if (pill && demoSt === "mutual") pill.setAttribute("data-if-follower", t.username);
              if (demoSt === "already_unfollowed" && window.__instafastMyFollowing instanceof Set) {{
                window.__instafastMyFollowing.delete(t.username.toLowerCase());
              }}
              if (demoSt === "mutual" && window.__instafastMyFollowers instanceof Set) {{
                window.__instafastMyFollowers.add(t.username.toLowerCase());
              }}
              emitResult({{
                username: t.username,
                userId: t.user_id,
                success: true,
                outcome: demoSt,
                endpointUsed: "demo_show_many"
              }});
            }} else {{
              filtered.push(t);
            }}
          }}
          workQueue = filtered;
          if (sessionSkipped > 0 && workQueue.length > 0) {{
            emitProgress({{
              state: "running",
              running: true,
              message: tr(
                "Pre-check skipped " + sessionSkipped + " account(s) (mutual / already removed).",
                "Pré-verificação pulou " + sessionSkipped + " conta(s) (mútuas / já removidas)."
              )
            }});
          }}
        }} else {{
          const knownCount = workQueue.filter(function (t) {{ return Boolean(t.user_id); }}).length;
          if (knownCount >= 3) {{
            emitProgress({{
              state: "running",
              running: true,
              message: tr(
                "Pre-checking " + knownCount + " accounts with show_many...",
                "Pré-verificando " + knownCount + " contas com show_many..."
              )
            }});
            const statusMap = await precheckFriendshipsShowMany(workQueue, async function () {{
              if (autoUnfollowStop) return false;
              if (autoUnfollowPaused) await waitIfPaused();
              return !autoUnfollowStop;
            }});
            if (autoUnfollowStop) {{
              emitStopped();
              return;
            }}
            if (statusMap.size > 0) {{
              const filtered = [];
              for (let i = 0; i < workQueue.length; i++) {{
                const t = workQueue[i];
                const st = t.user_id ? statusMap.get(String(t.user_id)) : null;
                if (st && (st.following === false || st.followed_by === true)) {{
                  const skipOutcome = st.following === false ? "already_unfollowed" : "mutual";
                  sessionSkipped += 1;
                  if (skipOutcome === "already_unfollowed" && window.__instafastMyFollowing instanceof Set) {{
                    window.__instafastMyFollowing.delete(t.username.toLowerCase());
                  }}
                  if (skipOutcome === "mutual" && window.__instafastMyFollowers instanceof Set) {{
                    window.__instafastMyFollowers.add(t.username.toLowerCase());
                  }}
                  emitResult({{
                    username: t.username,
                    userId: t.user_id,
                    success: true,
                    outcome: skipOutcome,
                    endpointUsed: "rest_show_many"
                  }});
                }} else {{
                  filtered.push(t);
                }}
              }}
              workQueue = filtered;
              if (sessionSkipped > 0 && workQueue.length > 0) {{
                emitProgress({{
                  state: "running",
                  running: true,
                  message: tr(
                    "Pre-check skipped " + sessionSkipped + " account(s) without spending actions.",
                    "Pré-verificação pulou " + sessionSkipped + " conta(s) sem gastar ações."
                  )
                }});
              }}
            }}
          }}
        }}
      }}

      // Serial execution loop (concurrency = 1 strictly)
      let idx = 0;
      while (idx < workQueue.length) {{
        if (autoUnfollowStop) {{
          emitStopped();
          return;
        }}
        if (autoUnfollowPaused) {{
          await waitIfPaused();
          if (autoUnfollowStop) {{
            emitStopped();
            return;
          }}
        }}

        // Check soft hourly & daily caps before executing an actual write
        if (dailyCap > 0 && alreadyDoneDay + sessionSucceeded >= dailyCap) {{
          emitProgress({{
            state: "halted_limit",
            running: false,
            errorDetail: "daily_cap_reached",
            message:
              tr(
                "Safe daily cap reached (" +
                  (alreadyDoneDay + sessionSucceeded) +
                  "/" +
                  dailyCap +
                  " in 24h). Queue preserved to continue later.",
                "Limite diário seguro atingido (" +
                  (alreadyDoneDay + sessionSucceeded) +
                  "/" +
                  dailyCap +
                  " em 24h). Fila preservada para continuar depois."
              )
          }});
          return;
        }}
        if (hourlyCap > 0 && alreadyDoneHour + sessionSucceeded >= hourlyCap) {{
          emitProgress({{
            state: "halted_limit",
            running: false,
            errorDetail: "hourly_cap_reached",
            message:
              tr(
                "Safe hourly cap reached (" +
                  (alreadyDoneHour + sessionSucceeded) +
                  "/" +
                  hourlyCap +
                  " in 1h). Queue preserved to continue later.",
                "Limite horário seguro atingido (" +
                  (alreadyDoneHour + sessionSucceeded) +
                  "/" +
                  hourlyCap +
                  " em 1h). Fila preservada para continuar depois."
              )
          }});
          return;
        }}

        const target = workQueue[idx];
        const rawUser = target.username;
        let pk = target.user_id;

        if (IS_DEMO_SANDBOX) {{
          const demoStepMs = getTiming("demoStepMs", Math.min(Math.max(120, Math.round(delayMinMs / 10)), 380));
          const waitRes = await sleepJitteredDelay(demoStepMs);
          if (waitRes === "stopped") {{
            emitStopped();
            return;
          }}
          sessionSucceeded += 1;
          burstWrites += 1;
          if (window.__instafastMyFollowing instanceof Set) {{
            window.__instafastMyFollowing.delete(rawUser.toLowerCase());
          }}
          const safeDemoUser = rawUser.replace(/["\\]/g, "\\$&");
          const pill = document.querySelector('[data-if-following="' + safeDemoUser + '"]');
          if (pill) pill.removeAttribute("data-if-following");
          emitResult({{
            username: rawUser,
            userId: pk,
            success: true,
            outcome: "unfollowed",
            endpointUsed: "demo_destroy"
          }});
          idx += 1;
          const moreLeft = idx < workQueue.length;
          if (moreLeft && burstSize > 0 && burstWrites >= burstSize) {{
            burstWrites = 0;
            const demoBurstSecs = getTiming("demoBurstSecs", 3);
            const cdRes = await runInterruptibleCooldown(demoBurstSecs, "Pausa de rajada (demo)", null);
            if (cdRes === "stopped") {{
              emitStopped();
              return;
            }}
          }} else if (moreLeft) {{
            emitProgress({{
              state: "running",
              running: true,
              message: tr(
                "Unfollowed @" + rawUser + " (" + (sessionSucceeded + sessionSkipped) + "/" + total + ")",
                "Deixou de seguir @" + rawUser + " (" + (sessionSucceeded + sessionSkipped) + "/" + total + ")"
              )
            }});
          }}
          continue;
        }}

        // Resolve PK for legacy rows lacking ig_user_id
        if (!pk) {{
          const lookup = await lookupUserPkForUnfollow(rawUser, accountId);
          if (lookup.pk) {{
            pk = lookup.pk;
            target.user_id = pk;
          }} else if (lookup.outcome === "soft_rate_limit") {{
            consecutiveSoft429 += 1;
            sessionSoft429Count += 1;
            const tiers = [
              getTiming("softCooldownSecs1", 300),
              getTiming("softCooldownSecs2", 900),
              getTiming("softCooldownSecs3", 1800)
            ];
            const tierSecs = tiers[Math.min(sessionSoft429Count - 1, tiers.length - 1)];
            const cooldownSecs = Math.min(3600, Math.max(tierSecs, lookup.retryAfterSecs || 0));
            emitResult({{
              username: rawUser,
              userId: null,
              success: false,
              error: lookup.error,
              rateLimited: true,
              outcome: "soft_rate_limit",
              retryAfterSecs: cooldownSecs,
              endpointUsed: "lookup_pk"
            }});
            if (isRiskyMode || consecutiveSoft429 >= 3) {{
              emitProgress({{
                state: "halted_limit",
                running: false,
                errorDetail: lookup.error,
                message: isRiskyMode
                  ? tr(
                      "Risky mode halted by Instagram rate limit: " + lookup.error,
                      "Modo Risky interrompido por limite do Instagram: " + lookup.error
                    )
                  : tr(
                      "3 consecutive rate limits while looking up profiles. Batch paused for safety.",
                      "3 limites temporários consecutivos ao consultar perfis. Lote pausado por segurança."
                    )
              }});
              return;
            }}
            const cdRes = await runInterruptibleCooldown(
              cooldownSecs,
              tr(
                "Temporary rate limit (HTTP 429) — automatic cooldown",
                "Limite temporário (HTTP 429) — cooldown automático"
              ),
              lookup.error
            );
            if (cdRes === "stopped") {{
              emitStopped();
              return;
            }}
            continue; // retry same target without burning it
          }} else if (lookup.outcome === "hard_block") {{
            lastErrorDetail = lookup.error;
            emitResult({{
              username: rawUser,
              userId: null,
              success: false,
              error: lookup.error,
              rateLimited: true,
              outcome: "hard_block",
              endpointUsed: "lookup_pk"
            }});
            emitProgress({{
              state: "halted_limit",
              running: false,
              errorDetail: lookup.error,
              message: tr(
                "Instagram action block: " + lookup.error,
                "Bloqueio de ação do Instagram: " + lookup.error
              )
            }});
            return;
          }} else if (lookup.outcome === "checkpoint" || lookup.outcome === "auth_required") {{
            lastErrorDetail = lookup.error;
            emitResult({{
              username: rawUser,
              userId: null,
              success: false,
              error: lookup.error,
              rateLimited: lookup.outcome === "checkpoint",
              outcome: lookup.outcome,
              endpointUsed: "lookup_pk"
            }});
            emitProgress({{
              state: "halted_auth",
              running: false,
              errorDetail: lookup.error,
              message: lookup.error
            }});
            return;
          }} else if (lookup.outcome === "not_found") {{
            sessionSkipped += 1;
            consecutiveErrors = 0;
            if (window.__instafastMyFollowing instanceof Set) {{
              window.__instafastMyFollowing.delete(rawUser.toLowerCase());
            }}
            emitResult({{
              username: rawUser,
              userId: null,
              success: true,
              outcome: "not_found",
              endpointUsed: "lookup_pk"
            }});
            idx += 1;
            if (idx < workQueue.length) {{
              emitProgress({{
                state: "running",
                running: true,
                message: tr(
                  "Account @" + rawUser + " not found; skipping without delay...",
                  "Conta @" + rawUser + " não encontrada; pulando sem atraso..."
                )
              }});
            }}
            continue;
          }} else {{
            sessionFailed += 1;
            consecutiveErrors += 1;
            lastErrorDetail = lookup.error;
            emitResult({{
              username: rawUser,
              userId: null,
              success: false,
              error: lookup.error,
              rateLimited: false,
              outcome: "error",
              endpointUsed: "lookup_pk"
            }});
            if (consecutiveErrors >= 3) {{
              emitProgress({{
                state: "halted_error",
                running: false,
                errorDetail: lookup.error,
                message: tr(
                  "3 consecutive errors; batch halted: " + lookup.error,
                  "3 erros consecutivos; lote interrompido: " + lookup.error
                )
              }});
              return;
            }}
            idx += 1;
            continue;
          }}
        }}

        // Execute unfollow write via REST primary (+ sticky GraphQL fallback if REST is throttled/blocked)
        const res = await destroyUserFriendship(pk, rawUser, {{
          preferGraphql: sessionPreferGraphql,
          graphqlBlocked: sessionGraphqlBlocked
        }});
        if (res.switchedToGraphql) {{
          sessionPreferGraphql = true;
        }}
        if (res.graphqlFailed) {{
          sessionGraphqlBlocked = true;
        }}

        if (res.outcome === "unfollowed") {{
          sessionSucceeded += 1;
          burstWrites += 1;
          consecutiveErrors = 0;
          consecutiveSoft429 = 0;
          if (window.__instafastMyFollowing instanceof Set) {{
            window.__instafastMyFollowing.delete(rawUser.toLowerCase());
          }}
          emitResult({{
            username: rawUser,
            userId: pk,
            success: true,
            outcome: "unfollowed",
            endpointUsed: res.endpointUsed
          }});
          idx += 1;

          const remainingAfter = workQueue.length - idx;
          if (remainingAfter > 0) {{
            emitProgress({{
              state: "running",
              running: true,
              message: tr(
                "Unfollowed @" + rawUser + " (" + (sessionSucceeded + sessionSkipped + sessionFailed) + "/" + total + ")",
                "Deixou de seguir @" + rawUser + " (" + (sessionSucceeded + sessionSkipped + sessionFailed) + "/" + total + ")"
              )
            }});
            if (burstSize > 0 && burstWrites >= burstSize && burstPauseMaxSecs > 0) {{
              burstWrites = 0;
              const pauseSecs =
                burstPauseMinSecs +
                Math.floor(Math.random() * (burstPauseMaxSecs - burstPauseMinSecs + 1));
              const cdRes = await runInterruptibleCooldown(
                pauseSecs,
                tr("Safety pause between bursts", "Pausa de segurança entre rajadas"),
                null
              );
              if (cdRes === "stopped") {{
                emitStopped();
                return;
              }}
            }} else if (delayMaxMs > 0) {{
              const delayMs = Math.round(delayMinMs + Math.random() * (delayMaxMs - delayMinMs));
              const dRes = await sleepJitteredDelay(delayMs);
              if (dRes === "stopped") {{
                emitStopped();
                return;
              }}
            }}
          }}
          continue;
        }}

        if (res.outcome === "already_unfollowed" || res.outcome === "not_found" || res.outcome === "mutual") {{
          sessionSkipped += 1;
          consecutiveErrors = 0;
          if (
            (res.outcome === "already_unfollowed" || res.outcome === "not_found") &&
            window.__instafastMyFollowing instanceof Set
          ) {{
            window.__instafastMyFollowing.delete(rawUser.toLowerCase());
          }}
          if (res.outcome === "mutual" && window.__instafastMyFollowers instanceof Set) {{
            window.__instafastMyFollowers.add(rawUser.toLowerCase());
          }}
          emitResult({{
            username: rawUser,
            userId: pk,
            success: true,
            outcome: res.outcome,
            endpointUsed: res.endpointUsed
          }});
          idx += 1;
          if (idx < workQueue.length) {{
            emitProgress({{
              state: "running",
              running: true,
              message: tr(
                "Skipping @" + rawUser + " (" + res.outcome + ") without delay...",
                "Pulando @" + rawUser + " (" + res.outcome + ") sem atraso..."
              )
            }});
          }}
          continue; // ZERO unfollow sleep on skipped items
        }}

        if (res.outcome === "soft_rate_limit") {{
          consecutiveSoft429 += 1;
          sessionSoft429Count += 1;
          const tiers = [
            getTiming("softCooldownSecs1", 300),
            getTiming("softCooldownSecs2", 900),
            getTiming("softCooldownSecs3", 1800)
          ];
          const tierSecs = tiers[Math.min(sessionSoft429Count - 1, tiers.length - 1)];
          const cooldownSecs = Math.min(3600, Math.max(tierSecs, res.retryAfterSecs || 0));
          lastErrorDetail = res.error;
          emitResult({{
            username: rawUser,
            userId: pk,
            success: false,
            error: res.error,
            rateLimited: true,
            outcome: "soft_rate_limit",
            retryAfterSecs: cooldownSecs,
            endpointUsed: res.endpointUsed
          }});
          if (isRiskyMode || consecutiveSoft429 >= 3) {{
            emitProgress({{
              state: "halted_limit",
              running: false,
              errorDetail: res.error,
              message: isRiskyMode
                ? tr(
                    "Risky mode halted by Instagram rate limit: " + res.error,
                    "Modo Risky interrompido por limite do Instagram: " + res.error
                  )
                : tr(
                    "3 consecutive rate limits (HTTP 429). Batch halted for safety.",
                    "3 limites temporários consecutivos (HTTP 429). Lote interrompido por segurança."
                  )
            }});
            return;
          }}
          const cdRes = await runInterruptibleCooldown(
            cooldownSecs,
            tr(
              "Temporary rate limit (HTTP 429) — waiting to resume automatically",
              "Limite temporário (HTTP 429) — aguardando retomada automática"
            ),
            res.error
          );
          if (cdRes === "stopped") {{
            emitStopped();
            return;
          }}
          continue; // keep target pending & retry after cooldown
        }}

        if (res.outcome === "hard_block") {{
          lastErrorDetail = res.error;
          emitResult({{
            username: rawUser,
            userId: pk,
            success: false,
            error: res.error,
            rateLimited: true,
            outcome: "hard_block",
            endpointUsed: res.endpointUsed
          }});
          emitProgress({{
            state: "halted_limit",
            running: false,
            errorDetail: res.error,
            message: tr(
              "Instagram action block: " + res.error,
              "Bloqueio de ação do Instagram: " + res.error
            )
          }});
          return; // NEVER retry feedback_required / spam
        }}

        if (res.outcome === "checkpoint" || res.outcome === "auth_required") {{
          lastErrorDetail = res.error;
          emitResult({{
            username: rawUser,
            userId: pk,
            success: false,
            error: res.error,
            rateLimited: res.outcome === "checkpoint",
            outcome: res.outcome,
            endpointUsed: res.endpointUsed
          }});
          emitProgress({{
            state: "halted_auth",
            running: false,
            errorDetail: res.error,
            message:
              res.outcome === "checkpoint"
                ? tr(
                    "Instagram requested a security verification (checkpoint). Resolve it in the WebView.",
                    "Instagram solicitou verificação de segurança (checkpoint). Resolva no WebView."
                  )
                : tr(
                    "Session expired or Instagram login required.",
                    "Sessão expirada ou login necessário no Instagram."
                  )
          }});
          return;
        }}

        // Unclassified error + 3-error circuit breaker
        sessionFailed += 1;
        consecutiveErrors += 1;
        lastErrorDetail = res.error;
        emitResult({{
          username: rawUser,
          userId: pk,
          success: false,
          error: res.error,
          rateLimited: false,
          outcome: "error",
          endpointUsed: res.endpointUsed
        }});
        if (
          consecutiveErrors >= 3 ||
          (isRiskyMode && /timeout|timed out|408|502|503|504|abort|network/i.test(String(res.error || "")))
        ) {{
          emitProgress({{
            state: "halted_error",
            running: false,
            errorDetail: res.error,
            message: isRiskyMode
              ? tr(
                  "Risky mode halted by error/timeout: " + res.error,
                  "Modo Risky interrompido por erro/timeout: " + res.error
                )
              : tr(
                  "3 consecutive errors; batch halted: " + res.error,
                  "3 erros consecutivos; lote interrompido: " + res.error
                )
          }});
          return;
        }}
        idx += 1;
      }}

      persistPkCache(accountId);
      if (sessionSucceeded === 0 && sessionSkipped === 0 && sessionFailed > 0) {{
        emitProgress({{
          state: "halted_error",
          running: false,
          errorDetail: lastErrorDetail,
          message:
            tr("Unfollow failed: ", "Falha ao deixar de seguir: ") +
            (lastErrorDetail ||
              tr(sessionFailed + " error(s).", sessionFailed + " erro(s)."))
        }});
      }} else {{
        const parts = [
          tr(sessionSucceeded + " removed", sessionSucceeded + " removida(s)")
        ];
        if (sessionSkipped > 0) {{
          parts.push(tr(sessionSkipped + " skipped", sessionSkipped + " pulada(s)"));
        }}
        if (sessionFailed > 0) {{
          parts.push(tr(sessionFailed + " failed", sessionFailed + " falha(s)"));
        }}
        emitProgress({{
          state: "completed",
          running: false,
          message:
            tr("Completed: ", "Concluído: ") + parts.join(", ") + tr(" of " + total + ".", " de " + total + ".")
        }});
      }}
    }} catch (err) {{
      const msg =
        err && err.message ? err.message : tr("Unexpected error in the unfollow engine.", "Erro inesperado no motor de unfollow.");
      emitProgress({{
        state: "halted_error",
        running: false,
        errorDetail: msg,
        message: msg
      }});
    }} finally {{
      persistPkCache(accountId);
      if (!terminalEmitted) {{
        emitProgress({{
          state: autoUnfollowStop ? "stopped" : "halted_error",
          running: false,
          errorDetail: lastErrorDetail,
          message: autoUnfollowStop
            ? tr("Interrupted by user.", "Interrompido pelo usuário.")
            : tr("Batch finished.", "Lote encerrado.")
        }});
      }}
      autoUnfollowRunning = false;
      autoUnfollowStopping = false;
      autoUnfollowStop = false;
      autoUnfollowPaused = false;
      const doneFn = resolveDone;
      autoUnfollowDonePromise = null;
      if (typeof doneFn === "function") doneFn();
    }}
  }}

  async function handleUnfollowUsersCommand(cmd) {{
    if (!cmd) return;
    const targets = normalizeUnfollowTargets(cmd);
    const cmdRunId = cmd.run_id ? String(cmd.run_id) : null;
    if (targets.length === 0) {{
      bridge.send({{
        type: "unfollow_progress",
        message: tr("No accounts queued to unfollow.", "Nenhuma conta na fila para deixar de seguir."),
        done: 0,
        total: 0,
        running: false,
        state: "completed",
        succeeded: 0,
        skipped: 0,
        failed: 0,
        cooldown_secs_remaining: 0,
        rate_per_min: 0,
        eta_secs: 0,
        error_detail: null,
        run_id: cmdRunId
      }});
      return;
    }}
    if (autoUnfollowRunning && autoUnfollowStopping && autoUnfollowDonePromise) {{
      await Promise.race([autoUnfollowDonePromise, sleepMs(1500)]);
    }}
    if (autoUnfollowRunning) {{
      bridge.send({{
        type: "unfollow_progress",
        message: tr("An unfollow batch is already running.", "Já existe um lote de unfollow em andamento."),
        done: 0,
        total: targets.length,
        running: false,
        state: "halted_error",
        succeeded: 0,
        skipped: 0,
        failed: 0,
        cooldown_secs_remaining: 0,
        rate_per_min: 0,
        eta_secs: 0,
        error_detail: "already_running",
        run_id: cmdRunId
      }});
      return;
    }}
    await runAutoUnfollow(cmd, targets);
  }}

  bridge.onUnfollowUsers(function (cmd) {{
    handleUnfollowUsersCommand(cmd);
  }});

  Object.defineProperty(window, "__instafastUnfollowHelpers", {{
    value: {{
      igApiHeaders: igApiHeaders,
      computeJazoest: computeJazoest,
      buildPolarisDestroyBody: buildPolarisDestroyBody,
      parseIgJsonResponse: parseIgJsonResponse,
      classifyIgFailure: classifyIgFailure,
      lookupUserPkForUnfollow: lookupUserPkForUnfollow,
      ensurePkCacheScope: ensurePkCacheScope
    }},
    enumerable: false,
    configurable: false
  }});

  // ── Direct: Hidden/Locked chats, Manual Mark Read, Forward ──────────────
  function enhanceDirectInbox() {{
    const c = cfg();
    const hiddenSet = new Set(Array.isArray(c.hidden_chats) ? c.hidden_chats : []);
    const lockedSet = new Set(Array.isArray(c.locked_chats) ? c.locked_chats : []);

    document.querySelectorAll("[data-thread-id]").forEach(function (threadEl) {{
      const tid = threadEl.getAttribute("data-thread-id");
      if (!tid) return;

      // Hidden chats
      if (hiddenSet.has(tid) && !bridge.isChatUnlocked(tid)) {{
        threadEl.style.display = "none";
        return;
      }} else {{
        threadEl.style.display = "";
      }}

      // Locked chats masking
      const body = threadEl.querySelector("[data-if-direct-messages]") || threadEl;
      const existingBanner = threadEl.querySelector(".if-locked-banner");
      if (lockedSet.has(tid) && !bridge.isChatUnlocked(tid)) {{
        body.classList.add("if-locked-mask");
        if (!existingBanner) {{
          const banner = document.createElement("div");
          banner.className = "if-locked-banner";
          const label = document.createElement("span");
          label.style.display = "inline-flex";
          label.style.alignItems = "center";
          label.style.gap = "6px";
          setButtonIconLabel(label, "lock", tr("Password-protected chat", "Conversa protegida por senha"));
          const unlockBtn = document.createElement("button");
          unlockBtn.type = "button";
          unlockBtn.className = "if-dl-btn if-dl-btn-primary";
          unlockBtn.textContent = "Desbloquear";
          unlockBtn.addEventListener("click", function () {{
            bridge.send({{
              type: "request_chat_unlock",
              thread_id: tid,
              thread_name: threadEl.getAttribute("data-thread-name") || tid
            }});
          }});
          banner.appendChild(label);
          banner.appendChild(unlockBtn);
          threadEl.insertBefore(banner, threadEl.firstChild);
        }}
      }} else {{
        body.classList.remove("if-locked-mask");
        if (existingBanner) existingBanner.remove();
      }}

      // Manual mark-as-read button when Ghost Direct + Manual Mark Read enabled
      const header = threadEl.querySelector(".if-thread-header");
      if (header && c.ghost_direct && c.manual_mark_read && !header.querySelector("[data-if-mark-read]")) {{
        const readBtn = document.createElement("button");
        readBtn.type = "button";
        readBtn.className = "if-inline-btn";
        readBtn.setAttribute("data-if-mark-read", "1");
        setButtonIconLabel(readBtn, "check", "Marcar como lida");
        readBtn.addEventListener("click", function () {{
          bridge.markRead(tid);
          showToast(tr("Conversation marked as read", "Conversa marcada como lida"));
        }});
        header.appendChild(readBtn);
      }}
    }});

    // Forward message buttons in Direct
    if (c.forward_messages_enabled) {{
      document.querySelectorAll("[data-if-direct-msg]").forEach(function (msgEl) {{
        if (msgEl.querySelector("[data-if-forward-btn]")) return;
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "if-inline-btn";
        btn.setAttribute("data-if-forward-btn", "1");
        setButtonIconLabel(btn, "forward", tr("Forward", "Encaminhar"));
        btn.addEventListener("click", function () {{
          const thread = msgEl.closest("[data-thread-id]");
          bridge.send({{
            type: "forward_message",
            source_thread_id: thread ? thread.getAttribute("data-thread-id") : "direct",
            message_id: msgEl.getAttribute("data-message-id") || ("m_" + Date.now()),
            text: (msgEl.querySelector("[data-if-msg-text]") || msgEl).textContent.trim(),
            media_url: msgEl.getAttribute("data-media-url") || null
          }});
          showToast(tr("Message forwarded", "Mensagem encaminhada"));
        }});
        msgEl.appendChild(btn);
      }});
    }}

    enhanceDirectViewOncePlaceholders();
    renderInlineAntiDeleteMessages();
  }}

  function formatShortTimeHm(unixSecs) {{
    try {{
      const ms = Number(unixSecs) > 1e12 ? Number(unixSecs) : (Number(unixSecs) || Math.floor(Date.now() / 1000)) * 1000;
      const d = new Date(ms);
      if (isNaN(d.getTime())) return "";
      const hh = String(d.getHours()).padStart(2, "0");
      const mm = String(d.getMinutes()).padStart(2, "0");
      return hh + ":" + mm;
    }} catch (_) {{
      return "";
    }}
  }}

  function findDirectMessagesScroller(pane) {{
    if (!pane) return null;
    if (IS_DEMO_SANDBOX) {{
      return pane.querySelector("[data-if-direct-messages]") || pane;
    }}
    const grids = pane.querySelectorAll('[role="grid"], [role="log"]');
    for (let i = 0; i < grids.length; i++) {{
      const g = grids[i];
      if (!g || g.closest("[data-if-injected]") || isInLeftDirectSidebar(g)) continue;
      const r = g.getBoundingClientRect ? g.getBoundingClientRect() : {{ width: 0, height: 0 }};
      if (r.height >= 120 && r.width >= 180) return g;
    }}
    const divs = pane.querySelectorAll("div");
    let best = null;
    let bestHeight = 0;
    for (let i = 0; i < divs.length; i++) {{
      const el = divs[i];
      if (el.closest("[data-if-injected]") || isInLeftDirectSidebar(el)) continue;
      if (el.querySelector('[role="textbox"], div[contenteditable="true"], textarea')) continue;
      try {{
        const cs = window.getComputedStyle(el);
        const oy = cs.overflowY || "";
        if (oy === "auto" || oy === "scroll") {{
          const r = el.getBoundingClientRect();
          if (r.height >= 160 && r.width >= 200 && r.height > bestHeight) {{
            best = el;
            bestHeight = r.height;
          }}
        }}
      }} catch (_) {{}}
    }}
    return best;
  }}

  // Capture outgoing Direct message text & media files before send so immediate unsends preserve them
  document.addEventListener("keydown", function (ev) {{
    if (!ev || ev.key !== "Enter" || ev.shiftKey) return;
    const t = ev.target;
    if (!t || !(t.isContentEditable || t.getAttribute("role") === "textbox" || t.tagName === "TEXTAREA")) return;
    const pane = findActiveDirectPane();
    if (!pane || !pane.contains(t)) return;
    const txt = (t.tagName === "TEXTAREA" ? t.value : t.textContent || "").trim();
    if (txt && typeof bridge.recordOutgoingDraft === "function") {{
      bridge.recordOutgoingDraft(extractActiveDirectThreadId(pane), txt);
    }}
  }}, true);

  function captureOutgoingMediaFiles(fileList) {{
    if (!fileList || !fileList.length || typeof URL === "undefined" || typeof URL.createObjectURL !== "function") return;
    const pane = findActiveDirectPane();
    if (!pane) return;
    const tid = extractActiveDirectThreadId(pane);
    for (let i = fileList.length - 1; i >= 0; i--) {{
      const f = fileList[i];
      if (!f || !f.type) continue;
      if (f.type.indexOf("video/") === 0 || f.type.indexOf("image/") === 0) {{
        try {{
          const objUrl = URL.createObjectURL(f);
          // Object URLs pin the full Blob bytes (pasted/dropped media can be
          // hundreds of MB) for the lifetime of the document. Revoke 200s after
          // capture — 20s past the 180s recent-outgoing-media lookup window.
          setTimeout(function () {{
            try {{ URL.revokeObjectURL(objUrl); }} catch (_) {{}}
          }}, 200000);
          if (typeof bridge.recordOutgoingMedia === "function") {{
            bridge.recordOutgoingMedia(tid, objUrl, f.type.indexOf("video/") === 0 ? "video" : "image");
          }}
        }} catch (_) {{}}
        break;
      }}
    }}
  }}

  document.addEventListener("change", function (ev) {{
    const t = ev && ev.target;
    if (t && t.tagName === "INPUT" && t.type === "file" && t.files && t.files.length > 0) {{
      captureOutgoingMediaFiles(t.files);
    }}
  }}, true);

  // Also hook detached <input type="file"> pickers created dynamically by React
  try {{
    if (typeof HTMLInputElement !== "undefined" && HTMLInputElement.prototype && !HTMLInputElement.prototype.__ifClickHooked) {{
      const origInputClick = HTMLInputElement.prototype.click;
      HTMLInputElement.prototype.__ifClickHooked = true;
      HTMLInputElement.prototype.click = function () {{
        try {{
          if (this && this.type === "file" && !this.__ifFileBound) {{
            this.__ifFileBound = true;
            this.addEventListener("change", function () {{
              if (this.files && this.files.length > 0) {{
                captureOutgoingMediaFiles(this.files);
              }}
            }});
          }}
        }} catch (_) {{}}
        return origInputClick.apply(this, arguments);
      }};
    }}
  }} catch (_) {{}}

  document.addEventListener("drop", function (ev) {{
    const dt = ev && ev.dataTransfer;
    if (dt && dt.files && dt.files.length > 0) {{
      captureOutgoingMediaFiles(dt.files);
    }}
  }}, true);

  document.addEventListener("paste", function (ev) {{
    const cd = ev && ev.clipboardData;
    if (cd && cd.files && cd.files.length > 0) {{
      captureOutgoingMediaFiles(cd.files);
    }}
  }}, true);

  function snapshotLatestDirectDomMedia(pane, threadId) {{
    if (!pane || IS_DEMO_SANDBOX || typeof bridge.recordLatestDomMedia !== "function") return;
    const videos = pane.querySelectorAll("video");
    for (let i = videos.length - 1; i >= 0; i--) {{
      const v = videos[i];
      if (v.closest("[data-if-injected]")) continue;
      const src = v.currentSrc || v.src || "";
      if (src && /^(https?:|blob:)/i.test(src)) {{
        bridge.recordLatestDomMedia(threadId, src, "video");
        return;
      }}
    }}
    const imgs = pane.querySelectorAll("img");
    for (let i = imgs.length - 1; i >= 0; i--) {{
      const img = imgs[i];
      if (img.closest("[data-if-injected]") || isInLeftDirectSidebar(img)) continue;
      const r = img.getBoundingClientRect ? img.getBoundingClientRect() : {{ width: 0, height: 0 }};
      if (r.width >= 90 && r.height >= 90 && img.src && /^(https?:|blob:)/i.test(img.src)) {{
        bridge.recordLatestDomMedia(threadId, img.src, "image");
        return;
      }}
    }}
  }}

  let lastAntiDeleteEventAt = 0;
  let lastAntiDeleteRecord = null;
  const inPlacePreservedIds = new Set();
  const recentRemovedRows = [];
  let antiDeleteFallbackTimer = null;
  const AD_ANCHOR_STORAGE_KEY = "instafast_ad_anchors_v1";
  let lastDirectScrollAt = 0;
  let lockedDirectListState = {{ threadId: "", listEl: null, reversed: false }};

  document.addEventListener("scroll", function (ev) {{
    const t = ev && ev.target;
    if (!t || t === document || t === window) return;
    if (IS_DEMO_SANDBOX || (location.pathname || "").indexOf("/direct") === 0 || findMiniDirectPane()) {{
      const pane = findActiveDirectPane();
      if (pane && (t === pane || pane.contains(t))) {{
        lastDirectScrollAt = Date.now();
      }}
    }}
  }}, {{ capture: true, passive: true }});

  function isDirectPaneScrolledUp(pane, reversed) {{
    if (!pane || IS_DEMO_SANDBOX) return false;
    const scroller = findDirectMessagesScroller(pane);
    if (!scroller) return false;
    const candidates = [scroller];
    const inner = scroller.querySelectorAll ? scroller.querySelectorAll("div") : [];
    for (let i = 0; i < inner.length && i < 12; i++) {{
      if (inner[i].scrollHeight > inner[i].clientHeight + 40) {{
        candidates.push(inner[i]);
      }}
    }}
    for (let i = 0; i < candidates.length; i++) {{
      const el = candidates[i];
      if (!el || el.scrollHeight <= el.clientHeight + 40) continue;
      if (reversed) {{
        // In column-reverse scrollers, bottom is scrollTop near 0 and scrolling up makes |scrollTop| grow
        if (Math.abs(el.scrollTop) > 180) return true;
      }} else {{
        const distFromBottom = el.scrollHeight - el.scrollTop - el.clientHeight;
        if (distFromBottom > 180) return true;
      }}
    }}
    return false;
  }}

  function loadAntiDeleteAnchors() {{
    try {{
      if (typeof localStorage === "undefined" || !localStorage) return {{}};
      const raw = localStorage.getItem(AD_ANCHOR_STORAGE_KEY);
      if (!raw) return {{}};
      const parsed = JSON.parse(raw);
      return parsed && typeof parsed === "object" ? parsed : {{}};
    }} catch (_) {{
      return {{}};
    }}
  }}

  function extractCleanRowSnippet(el) {{
    if (!el || !el.textContent) return "";
    const txt = String(el.textContent || "")
      .replace(/\s+/g, " ")
      .replace(/\b(?:Você enviou|Enviou|Visto|Visualizado|Editada|Reagir|Responder|Mais)\b/gi, " ")
      .replace(/\s+/g, " ")
      .trim();
    if (txt.length < 2 || txt.length > 140) return "";
    if (/^\d{{1,2}}:\d{{2}}$/.test(txt)) return "";
    return txt.slice(0, 80);
  }}

  function saveAntiDeleteAnchor(mid, prevEl, nextEl) {{
    if (!mid) return;
    try {{
      if (typeof localStorage === "undefined" || !localStorage) return;
      const map = loadAntiDeleteAnchors();
      const prev = map[mid] && typeof map[mid] === "object" ? map[mid] : {{}};
      const pTxt = extractCleanRowSnippet(prevEl);
      const nTxt = extractCleanRowSnippet(nextEl);
      if (!pTxt && !nTxt) return;
      map[mid] = {{
        prevText: pTxt || prev.prevText || "",
        nextText: nTxt || prev.nextText || "",
        ts: Date.now()
      }};
      const keys = Object.keys(map);
      if (keys.length > 200) {{
        keys.sort(function (a, b) {{ return (map[a].ts || 0) - (map[b].ts || 0); }});
        for (let i = 0; i < keys.length - 200; i++) delete map[keys[i]];
      }}
      localStorage.setItem(AD_ANCHOR_STORAGE_KEY, JSON.stringify(map));
    }} catch (_) {{}}
  }}

  function isRealDirectRowContainer(el) {{
    if (!el || el.nodeType !== 1) return false;
    if (el.hasAttribute && el.hasAttribute("data-if-injected")) return false;
    if (isOwnInjectedNode(el)) return false;
    if (el.getAttribute("role") === "row" || (el.querySelector && el.querySelector('[role="row"]'))) {{
      return true;
    }}
    const r = el.getBoundingClientRect ? el.getBoundingClientRect() : {{ width: 0, height: 0 }};
    if (r.height < 12 || r.width < 24) return false;
    const txt = (el.textContent || "").trim();
    if (txt.length > 0) return true;
    return Boolean(el.querySelector && el.querySelector("img, video, audio"));
  }}

  function findDirectMessageAtoms(scroller) {{
    if (!scroller) return [];
    const pickVisible = function (selector) {{
      const list = scroller.querySelectorAll(selector);
      const out = [];
      for (let i = 0; i < list.length; i++) {{
        const el = list[i];
        if (!el || isOwnInjectedNode(el)) continue;
        const r = el.getBoundingClientRect ? el.getBoundingClientRect() : {{ width: 0, height: 0 }};
        if (r.height >= 12 && r.width >= 16) out.push(el);
      }}
      return out;
    }};
    let atoms = pickVisible('[role="row"]');
    if (atoms.length > 0) return atoms;
    atoms = pickVisible('[role="gridcell"], [role="listitem"]');
    if (atoms.length > 0) return atoms;
    atoms = pickVisible('div[dir="auto"], span[dir="auto"], video, img');
    return atoms.filter(function (el) {{
      if (el.tagName === "IMG") {{
        const r = el.getBoundingClientRect();
        return r.width >= 24 && r.height >= 24;
      }}
      return el.tagName === "VIDEO" || (el.textContent || "").trim().length > 0;
    }});
  }}

  function collectVerticalRealChildren(parent) {{
    if (!parent || !parent.children) return [];
    try {{
      const fd = (window.getComputedStyle(parent).flexDirection || "").toLowerCase();
      if (fd === "row" || fd === "row-reverse") return [];
    }} catch (_) {{}}
    const kids = [];
    for (let i = 0; i < parent.children.length; i++) {{
      const ch = parent.children[i];
      if (!isRealDirectRowContainer(ch)) continue;
      const r = ch.getBoundingClientRect ? ch.getBoundingClientRect() : {{ top: 0, height: 0, width: 0 }};
      if (r.height >= 12 && r.width >= 24) {{
        kids.push({{ el: ch, top: r.top, height: r.height }});
      }}
    }}
    if (kids.length >= 2) {{
      const minTop = Math.min.apply(null, kids.map(function (k) {{ return k.top; }}));
      const maxTop = Math.max.apply(null, kids.map(function (k) {{ return k.top; }}));
      if (maxTop - minTop < 12) return [];
    }}
    return kids;
  }}

  function findDirectMessagesListTarget(pane, threadId) {{
    const scroller = findDirectMessagesScroller(pane);
    if (!scroller) return null;
    if (IS_DEMO_SANDBOX) return {{ listEl: scroller, reversed: false }};

    const tidKey = String(threadId || extractActiveDirectThreadId(pane) || "");
    if (
      tidKey &&
      lockedDirectListState.threadId === tidKey &&
      lockedDirectListState.listEl &&
      document.contains(lockedDirectListState.listEl) &&
      pane.contains(lockedDirectListState.listEl)
    ) {{
      return {{ listEl: lockedDirectListState.listEl, reversed: lockedDirectListState.reversed }};
    }}

    const atoms = findDirectMessageAtoms(scroller);
    if (atoms.length === 0) return null;

    const scrollerRect = scroller.getBoundingClientRect ? scroller.getBoundingClientRect() : {{ width: 0, height: 0 }};
    const minWidth = scrollerRect.width > 0 ? scrollerRect.width * 0.45 : 0;

    // Walk up from start/middle/end message atoms to scroller, picking the vertical stack container
    // with the MOST vertically stacked message children (immune to outlier header/footer atoms).
    let bestEl = null;
    let bestKids = [];
    const sampleIndices = [0, Math.floor(atoms.length / 2), atoms.length - 1];
    const visitedParents = new Set();
    for (let si = 0; si < sampleIndices.length; si++) {{
      let cur = atoms[sampleIndices[si]];
      while (cur && cur !== scroller.parentElement) {{
        const p = cur.parentElement;
        if (!p || !scroller.contains(p)) break;
        if (!visitedParents.has(p)) {{
          visitedParents.add(p);
          const pr = p.getBoundingClientRect ? p.getBoundingClientRect() : {{ width: 0, height: 0 }};
          if (pr.width >= minWidth) {{
            const vKids = collectVerticalRealChildren(p);
            if (vKids.length >= 2 && vKids.length > bestKids.length) {{
              bestEl = p;
              bestKids = vKids;
            }}
          }}
        }}
        if (p === scroller) break;
        cur = p;
      }}
    }}

    let listEl = bestEl;
    if (!listEl) {{
      // Single-message chat fallback: climb to the deepest full-width vertical container holding the message
      let cur = atoms[atoms.length - 1];
      while (cur && cur !== scroller) {{
        const p = cur.parentElement;
        if (!p || !scroller.contains(p)) break;
        try {{
          const fd = (window.getComputedStyle(p).flexDirection || "").toLowerCase();
          const pr = p.getBoundingClientRect ? p.getBoundingClientRect() : {{ width: 0 }};
          if (fd !== "row" && fd !== "row-reverse" && pr.width >= minWidth) {{
            listEl = p;
            break;
          }}
        }} catch (_) {{}}
        cur = p;
      }}
      if (!listEl) listEl = scroller;
      bestKids = collectVerticalRealChildren(listEl);
    }}

    // Detect visual order geometrically (immune to CSS column-reverse / scaleY / flex order)
    let reversed = false;
    if (bestKids.length >= 2) {{
      const firstTop = bestKids[0].top;
      const lastTop = bestKids[bestKids.length - 1].top;
      if (Math.abs(firstTop - lastTop) > 2) {{
        reversed = firstTop > lastTop;
      }}
    }} else {{
      try {{
        let node = listEl;
        while (node && node !== pane.parentElement) {{
          const fd = (window.getComputedStyle(node).flexDirection || "").toLowerCase();
          if (fd === "column-reverse") {{
            reversed = true;
            break;
          }}
          if (node === scroller) break;
          node = node.parentElement;
        }}
      }} catch (_) {{}}
    }}
    if (tidKey && bestKids.length >= 2) {{
      lockedDirectListState = {{ threadId: tidKey, listEl: listEl, reversed: reversed }};
    }}
    return {{ listEl: listEl, reversed: reversed }};
  }}

  function parseTimestampTextToSecs(rawText, nowMs) {{
    const raw = String(rawText || "").replace(/\s+/g, " ").trim();
    if (!raw || raw.length > 48) return null;
    const now = new Date(nowMs || Date.now());
    const todayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();

    function applyHm(baseDayMs, hh, mm, ampm) {{
      let h = Number(hh);
      const m = Number(mm);
      if (isNaN(h) || isNaN(m) || h < 0 || h > 23 || m < 0 || m > 59) return null;
      if (ampm) {{
        const ap = ampm.toLowerCase();
        if (ap === "pm" && h < 12) h += 12;
        if (ap === "am" && h === 12) h = 0;
      }}
      return Math.floor((baseDayMs + (h * 60 + m) * 60000) / 1000);
    }}

    // Pure time header: "23:35" or "11:35 PM"
    let m = /^(\d{{1,2}}):(\d{{2}})(?:\s*(am|pm))?$/i.exec(raw);
    if (m) {{
      let ts = applyHm(todayStart, m[1], m[2], m[3]);
      if (ts !== null) {{
        const nowSecs = Math.floor(now.getTime() / 1000);
        if (ts > nowSecs + 300) ts -= 86400;
        return ts;
      }}
    }}

    // "Ontem 16:59" / "Yesterday 4:59 PM"
    m = /^(?:ontem|yesterday)[\s,]*(\d{{1,2}}):(\d{{2}})(?:\s*(am|pm))?$/i.exec(raw);
    if (m) {{
      return applyHm(todayStart - 86400000, m[1], m[2], m[3]);
    }}

    // Weekday + time: "seg 16:59", "ter. 23:11", "Mon 4:59 PM"
    const wdMap = {{
      dom: 0, sun: 0,
      seg: 1, mon: 1,
      ter: 2, tue: 2,
      qua: 3, wed: 3,
      qui: 4, thu: 4,
      sex: 5, fri: 5,
      sab: 6, sáb: 6, sat: 6
    }};
    m = /^([a-záéíóúâêôãõ]{{3}})[a-z.]*[\s,]+(\d{{1,2}}):(\d{{2}})(?:\s*(am|pm))?$/i.exec(raw);
    if (m && wdMap[m[1].toLowerCase()] !== undefined) {{
      const targetWd = wdMap[m[1].toLowerCase()];
      let diff = (now.getDay() - targetWd + 7) % 7;
      if (diff === 0) diff = 7;
      return applyHm(todayStart - diff * 86400000, m[2], m[3], m[4]);
    }}

    // Date with time: "01/12/2026 16:59"
    m = /^(\d{{1,2}})\/(\d{{1,2}})\/(\d{{2,4}})[\s,]+(\d{{1,2}}):(\d{{2}})(?:\s*(am|pm))?$/i.exec(raw);
    if (m) {{
      const yr = Number(m[3]) < 100 ? 2000 + Number(m[3]) : Number(m[3]);
      const dayMs = new Date(yr, Number(m[2]) - 1, Number(m[1])).getTime();
      if (!isNaN(dayMs)) return applyHm(dayMs, m[4], m[5], m[6]);
    }}

    // PT-BR / EN month date + time: "1 de dez de 2026, 23:35" or "Dec 1, 2026, 11:35 PM"
    const monMap = {{
      jan: 0, fev: 1, feb: 1, mar: 2, abr: 3, apr: 3, mai: 4, may: 4, jun: 5,
      jul: 6, ago: 7, aug: 7, set: 8, sep: 8, out: 9, oct: 9, nov: 10, dez: 11, dec: 11
    }};
    m = /^(\d{{1,2}})\s+de\s+([a-z]{{3}})[a-z.]*(?:\s+de\s+(\d{{4}}))?[\s,]+(\d{{1,2}}):(\d{{2}})/i.exec(raw);
    if (m && monMap[m[2].toLowerCase()] !== undefined) {{
      const yr = m[3] ? Number(m[3]) : now.getFullYear();
      const dayMs = new Date(yr, monMap[m[2].toLowerCase()], Number(m[1])).getTime();
      if (!isNaN(dayMs)) return applyHm(dayMs, m[4], m[5], null);
    }}
    return null;
  }}

  function parseDirectRowTimestampSecs(rowEl, nowMs) {{
    if (!rowEl) return null;
    const wholeTxt = String(rowEl.textContent || "").trim();
    if (!wholeTxt || wholeTxt.length > 260) return null;
    const direct = parseTimestampTextToSecs(wholeTxt, nowMs);
    if (direct !== null) return direct;
    // Check <time datetime="..."> or leaf header spans inside a single message/header row
    const timeEl = rowEl.querySelector && rowEl.querySelector("time[datetime]");
    if (timeEl) {{
      const parsed = Date.parse(timeEl.getAttribute("datetime") || "");
      if (!isNaN(parsed)) return Math.floor(parsed / 1000);
    }}
    const candidates = rowEl.querySelectorAll ? rowEl.querySelectorAll("span, h4, h3, div") : [];
    for (let i = 0; i < candidates.length && i < 24; i++) {{
      const c = candidates[i];
      if (!c || c.children.length > 0) continue;
      const ts = parseTimestampTextToSecs(c.textContent, nowMs);
      if (ts !== null) return ts;
    }}
    return null;
  }}

  function parsePreservedMediaUrl(raw) {{
    const s = String(raw || "").trim();
    if (!s) return {{ url: "", audioUrl: null, forceVideo: false }};
    const hashIdx = s.indexOf("#");
    if (hashIdx === -1) return {{ url: s, audioUrl: null, forceVideo: false }};
    const base = s.slice(0, hashIdx);
    const frag = s.slice(hashIdx + 1);
    const forceVideo = /if-video/i.test(frag);
    let audioUrl = null;
    const am = /if-audio=([^&]+)/i.exec(frag);
    if (am && am[1]) {{
      try {{ audioUrl = decodeURIComponent(am[1]); }} catch (_) {{ audioUrl = am[1]; }}
    }}
    return {{ url: base, audioUrl: audioUrl, forceVideo: forceVideo }};
  }}

  function buildPreservedBubbleElement(it) {{
    const textVal = String(it.text != null ? it.text : (it.content || "")).trim();
    const parsedMedia = parsePreservedMediaUrl(it.media_url);
    const mediaUrl = parsedMedia.url;
    const audioUrl = parsedMedia.audioUrl;

    const row = document.createElement("div");
    row.className = "if-ad-row";
    row.setAttribute("data-if-injected", "anti-delete-item");
    if (it.message_id) row.setAttribute("data-if-ad-mid", String(it.message_id));
    row.setAttribute("data-if-ad-ts", String(Number(it.original_timestamp || it.deleted_at || Math.floor(Date.now() / 1000))));
    row.style.padding = "4px 16px";

    const bubble = document.createElement("div");
    bubble.className = "if-ad-bubble";

    if (mediaUrl && /^(https?:|data:|blob:)/i.test(mediaUrl)) {{
      const isVid =
        it.media_type === "video" ||
        parsedMedia.forceVideo ||
        /\.mp4(\?|$|#)|\.webm(\?|$|#)|\.mov(\?|$|#)|\/o1\/v\/|\/v\/t(?:50|42)|\/v\/.*video|video-|mime_type=video|video_mp4|vts_vod|^data:video\//i.test(mediaUrl);
      if (isVid) {{
        const vid = document.createElement("video");
        vid.className = "if-ad-media";
        vid.src = mediaUrl;
        vid.controls = true;
        vid.playsInline = true;
        vid.preload = "metadata";
        bubble.appendChild(vid);

        // If this video came from a DASH stream with a separate audio track, sync an <audio> element
        if (audioUrl && /^https?:\/\//i.test(audioUrl)) {{
          const aud = document.createElement("audio");
          aud.src = audioUrl;
          aud.preload = "none";
          aud.muted = false;
          aud.volume = 1;
          aud.style.display = "none";
          bubble.appendChild(aud);
          const syncAndPlayAudio = function () {{
            try {{
              aud.currentTime = vid.currentTime;
              aud.muted = vid.muted;
              aud.volume = vid.volume;
              aud.playbackRate = vid.playbackRate;
              aud.play().catch(function () {{}});
            }} catch (_) {{}}
          }};
          vid.addEventListener("pointerdown", function () {{
            try {{
              if (vid.paused) {{
                aud.muted = false;
                aud.load();
              }}
            }} catch (_) {{}}
          }});
          vid.addEventListener("play", syncAndPlayAudio);
          vid.addEventListener("playing", syncAndPlayAudio);
          vid.addEventListener("pause", function () {{
            try {{ aud.pause(); }} catch (_) {{}}
          }});
          vid.addEventListener("seeking", function () {{
            try {{ aud.currentTime = vid.currentTime; }} catch (_) {{}}
          }});
          vid.addEventListener("seeked", function () {{
            try {{ aud.currentTime = vid.currentTime; }} catch (_) {{}}
          }});
          vid.addEventListener("ratechange", function () {{
            try {{ aud.playbackRate = vid.playbackRate; }} catch (_) {{}}
          }});
          vid.addEventListener("volumechange", function () {{
            try {{
              aud.muted = vid.muted;
              aud.volume = vid.volume;
            }} catch (_) {{}}
          }});
          vid.addEventListener("ended", function () {{
            try {{ aud.pause(); }} catch (_) {{}}
          }});
          vid.addEventListener("timeupdate", function () {{
            try {{
              if (!vid.paused && Math.abs(aud.currentTime - vid.currentTime) > 0.3) {{
                aud.currentTime = vid.currentTime;
              }}
            }} catch (_) {{}}
          }});
        }}
      }} else {{
        const img = document.createElement("img");
        img.className = "if-ad-media";
        img.src = mediaUrl;
        img.alt = tr("Preserved deleted media", "Mídia apagada preservada");
        img.addEventListener("click", function () {{
          openMediaLightbox(mediaUrl, tr("Deleted media (preserved)", "Mídia apagada (preservada)"), false, "direct_media");
        }});
        bubble.appendChild(img);
      }}
    }}

    const topRow = document.createElement("div");
    topRow.className = "if-ad-top";

    const textSpan = document.createElement("span");
    textSpan.className = "if-ad-text";
    textSpan.textContent = textVal || (mediaUrl ? tr("Media", "Mídia") : tr("Deleted message", "Mensagem apagada"));
    topRow.appendChild(textSpan);

    const hm = formatShortTimeHm(it.original_timestamp || it.deleted_at);
    if (hm) {{
      const timeSpan = document.createElement("span");
      timeSpan.className = "if-ad-time";
      timeSpan.textContent = hm;
      topRow.appendChild(timeSpan);
    }}
    bubble.appendChild(topRow);

    const notice = document.createElement("div");
    notice.className = "if-ad-notice";
    notice.textContent = tr("Deleted by sender (preserved)", "Apagada pelo remetente (preservada)");
    bubble.appendChild(notice);

    row.appendChild(bubble);
    return row;
  }}

  function insertVisualBefore(listEl, reversed, itemEl, anchorEl) {{
    if (reversed) {{
      listEl.insertBefore(itemEl, anchorEl.nextSibling || null);
    }} else {{
      listEl.insertBefore(itemEl, anchorEl);
    }}
  }}

  function insertVisualAfter(listEl, reversed, itemEl, anchorEl) {{
    // Advance past any already-mounted .if-ad-row siblings immediately after anchorEl so multiple items stay chronological
    let targetAnchor = anchorEl;
    const itemTs = Number(itemEl.getAttribute("data-if-ad-ts") || 0);
    while (targetAnchor) {{
      const nextVisual = reversed ? targetAnchor.previousElementSibling : targetAnchor.nextElementSibling;
      if (
        nextVisual &&
        nextVisual.getAttribute &&
        nextVisual.getAttribute("data-if-injected") === "anti-delete-item" &&
        Number(nextVisual.getAttribute("data-if-ad-ts") || 0) <= itemTs
      ) {{
        targetAnchor = nextVisual;
      }} else {{
        break;
      }}
    }}
    if (reversed) {{
      listEl.insertBefore(itemEl, targetAnchor);
    }} else {{
      listEl.insertBefore(itemEl, targetAnchor.nextSibling || null);
    }}
  }}

  function insertPreservedChronologically(target, itemEl, itemTs, messageId) {{
    const listEl = target.listEl;
    const reversed = Boolean(target.reversed);
    const children = Array.from(listEl.children || []);
    const visualOrder = reversed ? children.slice().reverse() : children;
    const nowMs = Date.now();
    const nowSecs = Math.floor(nowMs / 1000);

    // 1. Check persisted neighbor anchor (remembers exact spot between previous/next messages across reloads)
    const anchors = loadAntiDeleteAnchors();
    const savedAnchor = messageId ? anchors[String(messageId)] : null;
    if (savedAnchor && (savedAnchor.nextText || savedAnchor.prevText)) {{
      if (savedAnchor.nextText) {{
        for (let i = 0; i < visualOrder.length; i++) {{
          const child = visualOrder[i];
          if (!isRealDirectRowContainer(child)) continue;
          const snip = extractCleanRowSnippet(child);
          if (snip && (snip === savedAnchor.nextText || snip.indexOf(savedAnchor.nextText) !== -1)) {{
            insertVisualBefore(listEl, reversed, itemEl, child);
            return;
          }}
        }}
      }}
      if (savedAnchor.prevText) {{
        for (let i = visualOrder.length - 1; i >= 0; i--) {{
          const child = visualOrder[i];
          if (!isRealDirectRowContainer(child)) continue;
          const snip = extractCleanRowSnippet(child);
          if (snip && (snip === savedAnchor.prevText || snip.indexOf(savedAnchor.prevText) !== -1)) {{
            insertVisualAfter(listEl, reversed, itemEl, child);
            return;
          }}
        }}
      }}
    }}

    // 2. Scan visual order for timestamp headers and real [role="row"] children
    let newerAnchor = null;
    let lastOlderHeader = null;
    let lastRowChild = null;
    let firstRowChild = null;
    for (let i = 0; i < visualOrder.length; i++) {{
      const child = visualOrder[i];
      if (!child || (child.hasAttribute && child.hasAttribute("data-if-injected"))) continue;
      if (isRealDirectRowContainer(child)) {{
        if (!firstRowChild) firstRowChild = child;
        lastRowChild = child;
      }}
      if (itemTs > 0) {{
        const rowTs = parseDirectRowTimestampSecs(child, nowMs);
        if (rowTs !== null) {{
          if (!newerAnchor && rowTs > itemTs + 30) {{
            newerAnchor = child;
          }} else if (rowTs <= itemTs + 30) {{
            lastOlderHeader = child;
          }}
        }}
      }}
    }}

    if (newerAnchor) {{
      insertVisualBefore(listEl, reversed, itemEl, newerAnchor);
      return;
    }}

    // 3. Older deleted message (> 3 min ago) with no newer timestamp header:
    // keep it right after its matching time header (or above the first row) rather than below brand-new messages
    if (itemTs > 0 && nowSecs - itemTs > 180) {{
      if (lastOlderHeader) {{
        insertVisualAfter(listEl, reversed, itemEl, lastOlderHeader);
        return;
      }}
      if (firstRowChild) {{
        insertVisualBefore(listEl, reversed, itemEl, firstRowChild);
        return;
      }}
    }}

    // 4. Freshly deleted message: place right after the last real [role="row"] child
    if (lastRowChild) {{
      insertVisualAfter(listEl, reversed, itemEl, lastRowChild);
      if (messageId) saveAntiDeleteAnchor(String(messageId), lastRowChild, null);
      return;
    }}

    if (reversed) {{
      listEl.insertBefore(itemEl, listEl.firstChild);
    }} else {{
      listEl.appendChild(itemEl);
    }}
  }}

  // Anti-leapfrog guard: whenever React appends a brand-new message row at the bottom of the chat,
  // ensure no already-deleted preserved bubble sits visually below that brand-new message.
  function keepPreservedAboveNewBottomRow(addedNode) {{
    if (!cfg().anti_delete || !addedNode || addedNode.nodeType !== 1 || isOwnInjectedNode(addedNode)) return;
    // Never shuffle messages while the user is actively scrolling history
    if (Date.now() - lastDirectScrollAt < 900) return;
    const pane = findActiveDirectPane();
    if (!pane || !pane.contains(addedNode)) return;
    const threadId = extractActiveDirectThreadId(pane);
    const target = findDirectMessagesListTarget(pane, threadId);
    if (!target || !target.listEl) return;
    const listEl = target.listEl;
    const reversed = Boolean(target.reversed);
    if (isDirectPaneScrolledUp(pane, reversed)) return;

    // Find the direct child of listEl that owns addedNode
    let newChild = addedNode;
    while (newChild && newChild.parentElement && newChild.parentElement !== listEl) {{
      newChild = newChild.parentElement;
    }}
    if (!newChild || newChild.parentElement !== listEl || !isRealDirectRowContainer(newChild)) return;

    // Only treat this as a newly sent/received message when it is at the visual bottom of real rows
    // (ignore older history rows prepended at the top when scrolling up)
    const children = Array.from(listEl.children || []);
    const visualOrder = reversed ? children.slice().reverse() : children;
    let lastRealIdx = -1;
    let newVisualIdx = -1;
    for (let i = 0; i < visualOrder.length; i++) {{
      const ch = visualOrder[i];
      if (ch === newChild) newVisualIdx = i;
      if (isRealDirectRowContainer(ch)) lastRealIdx = i;
    }}
    if (newVisualIdx === -1 || newVisualIdx < lastRealIdx - 1) return;

    const nowSecs = Math.floor(Date.now() / 1000);
    const newRect = newChild.getBoundingClientRect ? newChild.getBoundingClientRect() : null;
    const adItems = Array.from(pane.querySelectorAll('[data-if-injected="anti-delete-item"]'));
    for (let i = 0; i < adItems.length; i++) {{
      const adEl = adItems[i];
      const adTs = Number(adEl.getAttribute("data-if-ad-ts") || 0);
      // Only guard deleted messages that already existed before this new message arrived
      if (adTs > 0 && adTs >= nowSecs - 1) continue;
      let isBelowNew = false;
      try {{
        if (adEl.parentElement === listEl) {{
          const adVisualIdx = visualOrder.indexOf(adEl);
          if (adVisualIdx > newVisualIdx) isBelowNew = true;
        }}
        if (!isBelowNew && newRect && newRect.height > 0 && adEl.getBoundingClientRect) {{
          const adRect = adEl.getBoundingClientRect();
          if (adRect.height > 0 && adRect.top >= newRect.top - 2) isBelowNew = true;
        }}
      }} catch (_) {{}}
      if (isBelowNew) {{
        insertVisualBefore(listEl, reversed, adEl, newChild);
        const mid = adEl.getAttribute("data-if-ad-mid");
        if (mid) saveAntiDeleteAnchor(mid, null, newChild);
      }}
    }}
  }}

  function tryInsertAntiDeleteAtRecentRemoval(rec) {{
    if (!rec || !rec.message_id) return false;
    const mid = String(rec.message_id);
    if (inPlacePreservedIds.has(mid)) return true;
    const now = Date.now();
    for (let i = recentRemovedRows.length - 1; i >= 0; i--) {{
      const entry = recentRemovedRows[i];
      if (!entry || now - entry.ts > 2500) {{
        // Evict stale entries: they pin detached message subtrees (with decoded
        // media) for the rest of the session if left in place.
        recentRemovedRows.splice(i, 1);
        continue;
      }}
      if (!entry.parent || !document.contains(entry.parent)) continue;
      recentRemovedRows.splice(i, 1);
      inPlacePreservedIds.add(mid);
      const preservedEl = buildPreservedBubbleElement(rec);
      try {{
        if (entry.nextSibling && entry.nextSibling.parentElement === entry.parent) {{
          entry.parent.insertBefore(preservedEl, entry.nextSibling);
        }} else if (entry.prevSibling && entry.prevSibling.parentElement === entry.parent) {{
          entry.parent.insertBefore(preservedEl, entry.prevSibling.nextSibling || null);
        }} else {{
          entry.parent.appendChild(preservedEl);
        }}
        saveAntiDeleteAnchor(mid, entry.prevSibling, entry.nextSibling);
        return true;
      }} catch (_) {{}}
    }}
    return false;
  }}

  function renderInlineAntiDeleteMessages() {{
    if (!cfg().anti_delete) {{
      document.querySelectorAll('[data-if-injected="anti-delete-inline"], [data-if-injected="anti-delete-item"]').forEach(function (el) {{
        el.remove();
      }});
      inPlacePreservedIds.clear();
      return;
    }}
    // Remove any legacy container if present
    document.querySelectorAll('[data-if-injected="anti-delete-inline"]').forEach(function (el) {{
      el.remove();
    }});

    const pane = findActiveDirectPane();
    if (!pane) return;
    if (typeof bridge.getAntiDeleteForThread !== "function") return;

    const threadId = extractActiveDirectThreadId(pane);
    const peerHints = getDirectHeaderPeerHints();
    const allItems = bridge.getAntiDeleteForThread(threadId, peerHints) || [];
    const target = findDirectMessagesListTarget(pane, threadId);
    if (!target || !target.listEl) return;

    const isScrollingNow = Date.now() - lastDirectScrollAt < 700;
    if (!isScrollingNow) {{
      snapshotLatestDirectDomMedia(pane, threadId);
    }}

    const activeIds = new Set();
    const sorted = allItems.slice().sort(function (a, b) {{
      const ta = Number(a.original_timestamp || a.deleted_at || 0);
      const tb = Number(b.original_timestamp || b.deleted_at || 0);
      return ta - tb;
    }});

    for (let i = 0; i < sorted.length; i++) {{
      const it = sorted[i];
      if (!it || !it.message_id) continue;
      const mid = String(it.message_id);
      activeIds.add(mid);
      const escMid = mid.replace(/\\/g, "\\\\").replace(/"/g, '\\"');
      // Never destroy/recreate an already-mounted preserved bubble while staying in this thread
      // (recreating <video> bubbles on scroll causes flickering and jumps).
      if (pane.querySelector('[data-if-ad-mid="' + escMid + '"]')) continue;
      if (isScrollingNow) continue;
      const itemEl = buildPreservedBubbleElement(it);
      const itemTs = Number(it.original_timestamp || it.deleted_at || 0);
      insertPreservedChronologically(target, itemEl, itemTs, mid);
    }}

    // Clean up bubbles from another thread after SPA thread switch
    pane.querySelectorAll('[data-if-injected="anti-delete-item"]').forEach(function (el) {{
      const mid = el.getAttribute("data-if-ad-mid") || "";
      if (mid && !activeIds.has(mid)) {{
        el.remove();
        inPlacePreservedIds.delete(mid);
      }}
    }});
  }}

  // ── Direct Disappearing / Replayable Photo & Video 3-Layer Viewer ───────
  const VIEW_ONCE_STRONG_RE =
    /use o app (?:do instagram|para celular) para (?:ver|visualiz)|abra (?:o app do instagram|no app do instagram)|voc[eê] recebeu um[a]? (?:foto|v[íi]deo)|foto de visualiza[çc][ãa]o [úu]nica|v[íi]deo de visualiza[çc][ãa]o [úu]nica|visualizar foto|ver foto|visualizar v[íi]deo|ver v[íi]deo|foto tempor[áa]ria|v[íi]deo tempor[áa]rio|enviou uma foto|enviou um v[íi]deo|s[óo] pode ser (?:visualizad|repetid|vist)[ao] uma vez|foto expirada|v[íi]deo expirado|m[íi]dia expirada|use the (?:instagram|mobile) app to view|open (?:in )?the instagram app|you received a (?:photo|video)|view photo|view video|sent a (?:photo|video)|can only be (?:viewed|replayed) once|this (?:photo|video) can only be (?:viewed|replayed) once|expired (?:photo|video)|disappearing (?:photo|video)|view once/i;
  const VIEW_ONCE_SHORT_PILL_RE = /^(?:foto|v[íi]deo|photo|video)$/i;
  const VIEW_ONCE_CUE_RE =
    /expir|tempor|uma vez|once|app|visualiza[çc][ãa]o|abrir|open|replay|unopened|reproduz/i;
  const ssrRefreshCooldown = new Map();
  let viewOnceRefreshTimer = null;

  function findMiniDirectPane() {{
    if (IS_DEMO_SANDBOX) return null;
    if ((location.pathname || "").indexOf("/direct") === 0) return null;
    const vw = window.innerWidth || 1200;
    const main = document.querySelector('main, div[role="main"]');
    const composers = document.querySelectorAll(
      '[role="textbox"], div[contenteditable="true"], textarea'
    );
    for (let i = composers.length - 1; i >= 0; i--) {{
      const comp = composers[i];
      if (!comp || !comp.getBoundingClientRect) continue;
      if (main && main.contains(comp)) continue;
      if (comp.closest("[data-if-injected]")) continue;
      const cr = comp.getBoundingClientRect();
      if (cr.width < 100 || cr.height === 0) continue;
      let cur = comp.parentElement;
      let best = null;
      while (cur && cur !== document.body) {{
        const r = cur.getBoundingClientRect();
        if (
          r.width >= 240 &&
          r.width <= 560 &&
          r.height >= 240 &&
          r.height <= 760 &&
          r.right >= vw - 620
        ) {{
          best = cur;
        }}
        if (r.width > 640 || r.height > 800) break;
        cur = cur.parentElement;
      }}
      if (best) return best;
    }}
    return null;
  }}

  function extractActiveDirectThreadId(fallbackEl) {{
    const m = /\/direct\/t\/([^/?#]+)/i.exec(location.pathname || "");
    if (m && m[1]) return m[1];
    if (IS_DEMO_SANDBOX) {{
      const card =
        (fallbackEl && fallbackEl.closest && fallbackEl.closest("[data-thread-id]")) ||
        document.querySelector("#view-direct [data-thread-id]");
      return (card && card.getAttribute("data-thread-id")) || "thread_ana";
    }}
    const pane =
      (fallbackEl && fallbackEl.closest && findMiniDirectPane()) || findMiniDirectPane();
    if (pane) {{
      const directLink = pane.querySelector('a[href*="/direct/t/"]');
      if (directLink) {{
        const lm = /\/direct\/t\/([^/?#]+)/i.exec(directLink.getAttribute("href") || "");
        if (lm && lm[1]) return lm[1];
      }}
      const hints = getDirectHeaderPeerHints();
      if (hints.length > 0 && typeof bridge.getViewOnceBySender === "function") {{
        const bySender = bridge.getViewOnceBySender(hints);
        if (bySender.length > 0 && bySender[0].threadId) {{
          return String(bySender[0].threadId);
        }}
      }}
      if (hints.length > 0) {{
        return "peer:" + hints[0];
      }}
    }}
    return null;
  }}

  function isInLeftDirectSidebar(el) {{
    if (IS_DEMO_SANDBOX || !el || !el.getBoundingClientRect) return false;
    if ((location.pathname || "").indexOf("/direct") !== 0) return false;
    const vw = window.innerWidth || 1200;
    if (vw < 820) return false;
    const r = el.getBoundingClientRect();
    if (r.width === 0 && r.height === 0) return false;
    const sidebarCutoff = Math.min(400, vw * 0.34);
    return r.right > 0 && r.right <= sidebarCutoff;
  }}

  function findActiveDirectPane() {{
    if (IS_DEMO_SANDBOX) {{
      return (
        document.querySelector('#view-direct .if-thread-card[data-thread-id="thread_ana"]') ||
        document.querySelector("#view-direct") ||
        document.body
      );
    }}
    if ((location.pathname || "").indexOf("/direct") !== 0) {{
      return findMiniDirectPane();
    }}
    const main = document.querySelector('main, div[role="main"]') || document.body;
    if (!main) return document.body;
    const vw = window.innerWidth || 1200;

    const composer = main.querySelector('[role="textbox"], div[contenteditable="true"], textarea');
    if (composer) {{
      let cur = composer.parentElement;
      let best = null;
      while (cur && cur !== main && cur !== document.body) {{
        const r = cur.getBoundingClientRect();
        const threadLinks = cur.querySelectorAll('a[href*="/direct/t/"]').length;
        if (threadLinks >= 3) break;
        if (r.width >= 300 && r.height >= 260 && (vw < 820 || r.left >= 180)) {{
          best = cur;
        }}
        cur = cur.parentElement;
      }}
      if (best) return best;
    }}

    return main;
  }}

  function getDirectHeaderPeerHints() {{
    const hints = [];
    const seen = new Set();
    const RESERVED = new Set(["direct", "explore", "reels", "stories", "accounts", "p", "tv", "inbox"]);
    const pane = findActiveDirectPane();
    if (!pane) return hints;

    if (IS_DEMO_SANDBOX) {{
      const tn = pane.getAttribute && pane.getAttribute("data-thread-name");
      if (tn) hints.push(String(tn).trim().replace(/^@/, "").toLowerCase());
      return hints;
    }}

    const paneRect = pane.getBoundingClientRect ? pane.getBoundingClientRect() : {{ top: 0 }};
    const headerMaxY = paneRect.top + 150;
    const links = pane.querySelectorAll('a[href^="/"]');
    for (let i = 0; i < links.length && hints.length < 4; i++) {{
      const a = links[i];
      if (isInLeftDirectSidebar(a)) continue;
      const r = a.getBoundingClientRect();
      if (r.width === 0 && r.height === 0) continue;
      if (r.top > headerMaxY) continue;
      const href = a.getAttribute("href") || "";
      const m = /^\/([A-Za-z0-9._]{{2,30}})\/?$/.exec(href);
      if (m && m[1]) {{
        const lower = m[1].toLowerCase();
        if (!RESERVED.has(lower) && !seen.has(lower)) {{
          seen.add(lower);
          hints.push(lower);
        }}
      }}
    }}

    if (hints.length === 0) {{
      const headings = pane.querySelectorAll("h1, h2, h3, header span, header strong");
      for (let i = 0; i < headings.length && hints.length < 4; i++) {{
        const el = headings[i];
        if (isInLeftDirectSidebar(el) || el.closest("[data-if-injected]")) continue;
        const r = el.getBoundingClientRect();
        if (r.width === 0 || r.top > headerMaxY) continue;
        const txt = (el.textContent || "").trim().replace(/^@/, "");
        if (/^[A-Za-z0-9._]{{2,30}}$/.test(txt)) {{
          const lower = txt.toLowerCase();
          if (!RESERVED.has(lower) && !seen.has(lower)) {{
            seen.add(lower);
            hints.push(lower);
          }}
        }}
      }}
    }}
    return hints;
  }}

  function hasLargeVisibleMedia(el) {{
    if (!el || !el.querySelectorAll) return false;
    if (el.querySelector("video")) return true;
    const imgs = el.querySelectorAll("img");
    for (let i = 0; i < imgs.length; i++) {{
      const r = imgs[i].getBoundingClientRect();
      if (r.width >= 60 && r.height >= 60) return true;
    }}
    return false;
  }}

  function findBubbleContainer(startEl, root) {{
    let bubble = startEl.closest('[data-if-media-type="view_once"], [data-message-id], [role="button"], [dir="auto"]') || startEl;
    if (bubble.getAttribute && bubble.getAttribute("data-if-media-type") === "view_once") {{
      return bubble;
    }}
    for (let step = 0; step < 4; step++) {{
      const up = bubble.parentElement;
      if (!up || up === root || up === document.body) break;
      if (up.getAttribute && (up.getAttribute("role") === "grid" || up.getAttribute("role") === "main")) break;
      const upText = (up.textContent || "").trim();
      if (upText.length > 260) break;
      if (up.querySelectorAll && up.querySelectorAll("[data-if-injected=\"view-once-open\"]").length > 1) break;
      bubble = up;
    }}
    return bubble;
  }}

  function collectDirectViewOnceBubbles() {{
    const pane = findActiveDirectPane();
    if (!pane) return [];
    const paneRect = pane.getBoundingClientRect ? pane.getBoundingClientRect() : {{ top: 0 }};
    const isMiniDirect = !IS_DEMO_SANDBOX && (location.pathname || "").indexOf("/direct") !== 0;
    const headerFloor = IS_DEMO_SANDBOX ? -1 : paneRect.top + (isMiniDirect ? 44 : 96);

    const bubbles = [];
    const seenBubbles = new Set();

    // Explicit demo cards (if any)
    if (IS_DEMO_SANDBOX) {{
      pane.querySelectorAll('[data-if-media-type="view_once"]').forEach(function (card) {{
        if (!seenBubbles.has(card)) {{
          seenBubbles.add(card);
          bubbles.push(card);
        }}
      }});
    }}

    const walker = document.createTreeWalker(pane, NodeFilter.SHOW_TEXT);
    let textNode;
    while ((textNode = walker.nextNode())) {{
      const trimmed = (textNode.nodeValue || "").trim();
      if (!trimmed || trimmed.length > 220) continue;
      const isStrong = VIEW_ONCE_STRONG_RE.test(trimmed);
      const isShortPill = !isStrong && VIEW_ONCE_SHORT_PILL_RE.test(trimmed);
      if (!isStrong && !isShortPill) continue;

      const parentEl = textNode.parentElement;
      if (!parentEl) continue;
      if (parentEl.closest("[data-if-injected], script, style, textarea, [contenteditable='true'], [role='textbox']")) continue;
      if (isInLeftDirectSidebar(parentEl)) continue;

      if (!IS_DEMO_SANDBOX && parentEl.getBoundingClientRect) {{
        const pr = parentEl.getBoundingClientRect();
        if (pr.width === 0 && pr.height === 0) continue;
        if (pr.top < headerFloor) continue;
      }}

      const bubble = findBubbleContainer(parentEl, pane);
      if (!bubble || seenBubbles.has(bubble)) continue;

      if (isShortPill) {{
        if (hasLargeVisibleMedia(bubble)) continue;
        const bText = (bubble.textContent || "").trim();
        const hasCue =
          Boolean(bubble.querySelector("svg")) ||
          Boolean(parentEl.closest('[role="button"], button')) ||
          VIEW_ONCE_CUE_RE.test(bText);
        if (!hasCue) continue;
      }}

      seenBubbles.add(bubble);
      bubbles.push(bubble);
    }}

    return bubbles;
  }}

  function hasViewOnceSource(item) {{
    return Boolean(
      item &&
        (item.mediaUrl ||
          (typeof item.dashManifest === "string" && item.dashManifest.trim()) ||
          item.localReady)
    );
  }}

  async function refreshThreadFromWebLayers(threadId) {{
    if (typeof bridge.scanSjsScripts === "function") {{
      bridge.scanSjsScripts();
    }}
    let items = typeof bridge.getViewOnceForThread === "function"
      ? bridge.getViewOnceForThread(threadId)
      : [];
    let ready = items.filter(hasViewOnceSource);
    if (ready.length > 0 || IS_DEMO_SANDBOX) {{
      return items;
    }}

    // Safe Layer 2a: replay captured live Relay IGDThreadDetailQuery / IGDMessageListOffMsysQuery
    if (typeof bridge.replayLiveThreadQuery === "function") {{
      try {{
        await bridge.replayLiveThreadQuery(threadId);
      }} catch (_) {{}}
      items = bridge.getViewOnceForThread(threadId);
      ready = items.filter(hasViewOnceSource);
      if (ready.length > 0) return items;
    }}

    // Safe Layer 2b: same-origin SSR HTML fetch of /direct/t/{{threadId}}/ (throttled 10s per thread)
    const now = Date.now();
    const last = ssrRefreshCooldown.get(threadId) || 0;
    if (now - last >= 10000) {{
      ssrRefreshCooldown.set(threadId, now);
      while (ssrRefreshCooldown.size > 200) {{
        ssrRefreshCooldown.delete(ssrRefreshCooldown.keys().next().value);
      }}
      try {{
        const resp = await fetch("/direct/t/" + encodeURIComponent(threadId) + "/", {{
          credentials: "include"
        }});
        if (resp && resp.ok) {{
          const html = await resp.text();
          if (typeof bridge.inspectHtmlForSjsScripts === "function") {{
            bridge.inspectHtmlForSjsScripts(html, threadId);
          }}
        }}
      }} catch (_) {{}}
      items = bridge.getViewOnceForThread(threadId);
    }}
    return items;
  }}

  function extractDomMessageId(bubbleEl) {{
    if (!bubbleEl) return null;
    const msgHolder = bubbleEl.closest ? bubbleEl.closest("[data-message-id]") : null;
    return (
      (bubbleEl.getAttribute && bubbleEl.getAttribute("data-message-id")) ||
      (msgHolder && msgHolder.getAttribute("data-message-id")) ||
      null
    );
  }}

  function pickMatchedViewOnceItem(bubbleEl, candidates) {{
    if (!candidates || candidates.length === 0) return null;

    if (bubbleEl) {{
      const domMsgId = extractDomMessageId(bubbleEl);
      if (domMsgId) {{
        const exact = candidates.find(function (c) {{
          return c && (c.messageId === domMsgId || c.itemId === domMsgId || c.capture_id === domMsgId);
        }});
        if (exact) return exact;
        if (typeof bridge.getViewOnceByMessageId === "function") {{
          const byId = bridge.getViewOnceByMessageId(domMsgId);
          if (byId) return byId;
        }}
      }}

      const liveBubbles = collectDirectViewOnceBubbles();
      const pos = liveBubbles.indexOf(bubbleEl);
      if (pos >= 0 && liveBubbles.length > 0) {{
        if (liveBubbles.length === candidates.length) {{
          return candidates[pos];
        }}
        const fromBottom = liveBubbles.length - 1 - pos;
        const idx = Math.max(0, Math.min(candidates.length - 1, candidates.length - 1 - fromBottom));
        return candidates[idx];
      }}
    }}

    return candidates[candidates.length - 1];
  }}

  async function openOrDownloadDirectViewOnce(bubbleEl, downloadOnly, forceMobileFallback) {{
    const threadId = extractActiveDirectThreadId(bubbleEl);
    if (!threadId) {{
      showToast(tr("Open the Direct thread to view this media.", "Abra a conversa do Direct para visualizar esta mídia."));
      return;
    }}

    const peerHints = getDirectHeaderPeerHints();
    let aliases = typeof bridge.getThreadAliases === "function" ? bridge.getThreadAliases(threadId) : [threadId];

    // Explicit user-triggered Layer 3 mobile API fallback: never mask with an unrelated cached item
    if (forceMobileFallback) {{
      const domMsgId = extractDomMessageId(bubbleEl);
      if (typeof bridge.hasRustHandler === "function" && bridge.hasRustHandler() && typeof bridge.requestViewOnceOpen === "function") {{
        bridge.requestViewOnceOpen({{
          thread_id: threadId,
          thread_aliases: aliases,
          message_id: domMsgId,
          media_url: null,
          fallback_url: null,
          dash_manifest: null,
          media_type: null,
          sender: peerHints[0] || null,
          view_mode: null,
          peer_hints: peerHints,
          allow_mobile_fallback: true,
          download_only: Boolean(downloadOnly)
        }});
        showToast(tr("Fetching media via mobile API...", "Buscando mídia via API móvel..."));
      }} else {{
        showToast(tr("Mobile API is only available in the desktop app.", "API móvel disponível apenas no aplicativo desktop."));
      }}
      return;
    }}

    // Layer 1: in-memory cache + live DOM <script data-sjs> scan
    if (typeof bridge.scanSjsScripts === "function") {{
      bridge.scanSjsScripts();
    }}
    let allCached = typeof bridge.getViewOnceForThread === "function" ? bridge.getViewOnceForThread(threadId) : [];
    if (allCached.length === 0 && peerHints.length > 0 && typeof bridge.getViewOnceBySender === "function") {{
      allCached = bridge.getViewOnceBySender(peerHints);
    }}
    let readyCached = allCached.filter(hasViewOnceSource);

    // Layer 2: check Rust Vault first, then safe same-origin web refresh (Relay / SSR)
    let vaultItems = [];
    if (readyCached.length === 0) {{
      if (typeof bridge.requestViewOnceResolve === "function") {{
        const res = await bridge.requestViewOnceResolve({{
          thread_id: threadId,
          thread_aliases: aliases,
          peer_hints: peerHints,
          allow_mobile_fallback: false
        }});
        if (res && Array.isArray(res.items)) {{
          vaultItems = res.items;
        }}
      }}
      if (vaultItems.length === 0) {{
        showToast(tr("Checking temporary media...", "Verificando mídia temporária..."));
        allCached = await refreshThreadFromWebLayers(threadId);
        readyCached = allCached.filter(hasViewOnceSource);
        aliases = typeof bridge.getThreadAliases === "function" ? bridge.getThreadAliases(threadId) : aliases;
      }}
    }}

    // Merge full chronological timeline (allCached including attachmentMissing placeholders + Vault items)
    const mergedByKey = new Map();
    for (let i = 0; i < allCached.length; i++) {{
      const it = allCached[i];
      if (!it) continue;
      const key = it.messageId || it.itemId || it.mediaUrl || ("js_" + i);
      const prev = mergedByKey.get(key);
      if (!prev || (!hasViewOnceSource(prev) && hasViewOnceSource(it))) {{
        mergedByKey.set(key, Object.assign({{}}, it));
      }}
    }}
    for (let i = 0; i < vaultItems.length; i++) {{
      const v = vaultItems[i];
      if (!v) continue;
      const key = v.capture_id || v.source_url || ("vault_" + i);
      const vaultEntry = {{
        itemId: v.capture_id,
        messageId: v.capture_id,
        capture_id: v.capture_id,
        threadId: v.thread_id || threadId,
        sender: v.sender || "unknown",
        mediaUrl: v.source_url || null,
        fallbackUrl: null,
        dashManifest: null,
        mediaType: v.media_type === "video" ? "video" : "image",
        viewMode: v.view_mode || "once",
        localReady: Boolean(v.local_ready),
        attachmentMissing: !v.local_ready && !v.source_url,
        timestamp: (v.captured_at || 0) * 1000,
        timestampMs: (v.captured_at || 0) * 1000
      }};
      const prev = mergedByKey.get(key);
      if (!prev) {{
        mergedByKey.set(key, vaultEntry);
      }} else {{
        if (vaultEntry.localReady) prev.localReady = true;
        if (!prev.mediaUrl && vaultEntry.mediaUrl) prev.mediaUrl = vaultEntry.mediaUrl;
        if (hasViewOnceSource(prev)) prev.attachmentMissing = false;
      }}
    }}

    const candidates = Array.from(mergedByKey.values());
    candidates.sort(function (a, b) {{
      return (a.timestampMs || a.timestamp || 0) - (b.timestampMs || b.timestamp || 0);
    }});

    if (IS_DEMO_SANDBOX && candidates.length === 0 && bubbleEl) {{
      const demoUrl = bubbleEl.getAttribute && bubbleEl.getAttribute("data-media-url");
      if (demoUrl) {{
        candidates.push({{
          itemId: bubbleEl.getAttribute("data-message-id") || "view_once_demo",
          messageId: bubbleEl.getAttribute("data-message-id") || "view_once_demo",
          threadId: threadId,
          sender: bubbleEl.getAttribute("data-username") || "ana.foto",
          mediaUrl: demoUrl,
          fallbackUrl: null,
          dashManifest: null,
          mediaType: /\.(mp4|webm)(\?|$)/i.test(demoUrl) ? "video" : "image",
          viewMode: "once",
          timestampMs: Date.now()
        }});
      }}
    }}

    const chosen = pickMatchedViewOnceItem(bubbleEl, candidates);
    const chosenHasSource = hasViewOnceSource(chosen);
    const allowMobile = Boolean(cfg().view_once_mobile_fallback);

    if (typeof bridge.hasRustHandler === "function" && bridge.hasRustHandler() && typeof bridge.requestViewOnceOpen === "function") {{
      bridge.requestViewOnceOpen({{
        thread_id: threadId,
        thread_aliases: aliases,
        message_id: chosen ? (chosen.messageId || chosen.itemId || chosen.capture_id || null) : extractDomMessageId(bubbleEl),
        media_url: chosenHasSource && chosen.mediaUrl ? chosen.mediaUrl : null,
        fallback_url: chosenHasSource && chosen.fallbackUrl ? chosen.fallbackUrl : null,
        dash_manifest: chosenHasSource && chosen.dashManifest ? chosen.dashManifest : null,
        media_type: chosen && chosen.mediaType ? chosen.mediaType : null,
        sender: chosen && chosen.sender ? chosen.sender : (peerHints[0] || null),
        view_mode: chosen && chosen.viewMode ? chosen.viewMode : null,
        peer_hints: peerHints,
        allow_mobile_fallback: allowMobile,
        download_only: Boolean(downloadOnly)
      }});
      if (downloadOnly) {{
        showToast(tr("Saving temporary media to Vault...", "Salvando mídia temporária no cofre..."));
      }}
      return;
    }}

    // Fallback when running outside WebKitGTK (standalone test / browser)
    if (chosen && chosen.mediaUrl) {{
      if (downloadOnly) {{
        triggerDownload({{
          url: chosen.mediaUrl,
          mediaType: "view_once",
          username: chosen.sender,
          filenameHint: (chosen.itemId || "view_once") + (chosen.mediaType === "video" ? ".mp4" : ".jpg")
        }});
      }} else {{
        openMediaLightbox(
          chosen.mediaUrl,
          tr(
            "Temporary media (" + (chosen.viewMode || "once") + ")",
            "Mídia temporária (" + (chosen.viewMode || "once") + ")"
          ),
          true,
          "view_once",
          chosen.mediaType === "video"
        );
      }}
      return;
    }}

    showToast(
      tr(
        "Temporary media not released by the web. Use the Mobile API button in the viewer.",
        "Mídia temporária não liberada pela web. Use o botão API móvel no visualizador."
      )
    );
  }}

  function syncDirectViewOnceHeaderPill(bubblesCount) {{
    const onDirect = IS_DEMO_SANDBOX || (location.pathname || "").indexOf("/direct") === 0;
    const existing = document.querySelector('[data-if-injected="view-once-header-pill"]');
    if (!onDirect) {{
      if (existing) existing.remove();
      return;
    }}

    const threadId = extractActiveDirectThreadId(null);
    if (!threadId) {{
      if (existing) existing.remove();
      return;
    }}

    const cached = typeof bridge.getViewOnceForThread === "function" ? bridge.getViewOnceForThread(threadId) : [];
    const rustSt = typeof bridge.getViewOnceStatusForThread === "function" ? bridge.getViewOnceStatusForThread(threadId) : null;
    const rustCount = rustSt && typeof rustSt.count === "number" ? rustSt.count : 0;
    const totalCount = Math.max(cached.length, rustCount, bubblesCount || 0);

    if (totalCount <= 0) {{
      if (existing) existing.remove();
      return;
    }}

    const pane = findActiveDirectPane();
    let host = null;
    if (IS_DEMO_SANDBOX) {{
      host = pane && pane.querySelector(".if-thread-header");
    }} else if (pane) {{
      const paneRect = pane.getBoundingClientRect ? pane.getBoundingClientRect() : {{ top: 0 }};
      const headerCandidates = pane.querySelectorAll("header, [role='banner'], div");
      for (let i = 0; i < headerCandidates.length && i < 60; i++) {{
        const el = headerCandidates[i];
        if (el.closest("[data-if-injected]") || isInLeftDirectSidebar(el)) continue;
        const r = el.getBoundingClientRect();
        if (r.width >= 260 && r.height >= 40 && r.height <= 92 && r.top >= paneRect.top - 4 && r.top <= paneRect.top + 40) {{
          if (el.querySelector('a[href^="/"], h1, h2, h3, svg')) {{
            host = el;
            break;
          }}
        }}
      }}
    }}

    let pill = existing;
    const label = "Ver View-Once (" + totalCount + ")";
    if (!pill) {{
      pill = document.createElement("button");
      pill.type = "button";
      pill.className = "if-dl-btn if-dl-btn-primary";
      pill.setAttribute("data-if-injected", "view-once-header-pill");
      pill.style.cssText =
        "display:inline-flex;align-items:center;gap:6px;margin-left:8px;white-space:nowrap;flex-shrink:0;z-index:20;";
      pill.addEventListener("click", function (ev) {{
        ev.preventDefault();
        ev.stopPropagation();
        openOrDownloadDirectViewOnce(null, false, false);
      }});
    }}
    if (pill.dataset.ifVoLabel !== label) {{
      pill.dataset.ifVoLabel = label;
      setButtonIconLabel(pill, "eye", label);
    }}

    if (host) {{
      pill.style.position = "";
      pill.style.top = "";
      pill.style.right = "";
      if (pill.parentElement !== host) {{
        host.appendChild(pill);
      }}
    }} else if (document.body) {{
      pill.style.position = "fixed";
      pill.style.top = "14px";
      pill.style.right = "16px";
      pill.style.zIndex = "2147483635";
      if (pill.parentElement !== document.body) {{
        document.body.appendChild(pill);
      }}
    }}
  }}

  function enhanceDirectViewOncePlaceholders() {{
    const onDirect = IS_DEMO_SANDBOX || (location.pathname || "").indexOf("/direct") === 0;
    const miniPane = onDirect ? null : findMiniDirectPane();
    if (!onDirect && !miniPane) {{
      syncDirectViewOnceHeaderPill(0);
      return;
    }}

    if (typeof bridge.scanSjsScripts === "function") {{
      bridge.scanSjsScripts();
    }}

    const threadId = extractActiveDirectThreadId(miniPane);
    const peerHints = getDirectHeaderPeerHints();
    let cached = threadId && typeof bridge.getViewOnceForThread === "function"
      ? bridge.getViewOnceForThread(threadId)
      : [];
    if (cached.length === 0 && peerHints.length > 0 && typeof bridge.getViewOnceBySender === "function") {{
      cached = bridge.getViewOnceBySender(peerHints);
    }}
    const hasReadyUrl = cached.some(hasViewOnceSource);
    const hasMissingUrl =
      cached.some(function (x) {{ return Boolean(x && x.attachmentMissing); }}) ||
      (typeof bridge.hasRecentUnimplementedDelta === "function" && bridge.hasRecentUnimplementedDelta());

    const bubbles = collectDirectViewOnceBubbles();
    bubbles.forEach(function (bubble) {{
      if (bubble.dataset.ifVoBound !== "1") {{
        bubble.dataset.ifVoBound = "1";
        bubble.style.cursor = "pointer";
        bubble.addEventListener("click", function (ev) {{
          if (ev.target && ev.target.closest("[data-if-injected]")) return;
          openOrDownloadDirectViewOnce(bubble, false, false);
        }});
      }}

      const slot = bubble.querySelector && bubble.querySelector('[data-if-actions="1"]');
      let bar =
        (slot && slot.querySelector('[data-if-injected="view-once-open"]')) ||
        (bubble.querySelector && bubble.querySelector(':scope > [data-if-injected="view-once-open"]')) ||
        (bubble.nextElementSibling &&
          bubble.nextElementSibling.getAttribute &&
          bubble.nextElementSibling.getAttribute("data-if-injected") === "view-once-open"
          ? bubble.nextElementSibling
          : null);

      if (!bar) {{
        bar = document.createElement("div");
        bar.className = "if-vo-actions";
        bar.setAttribute("data-if-injected", "view-once-open");
        bar.style.cssText = "display:flex;gap:6px;flex-wrap:wrap;margin:6px 0 4px 0;align-items:center;";

        const openBtn = document.createElement("button");
        openBtn.type = "button";
        openBtn.className = "if-dl-btn if-dl-btn-primary";
        setButtonIconLabel(openBtn, "eye", tr("Open media", "Abrir mídia"));
        openBtn.addEventListener("click", function (ev) {{
          ev.preventDefault();
          ev.stopPropagation();
          openOrDownloadDirectViewOnce(bubble, false, false);
        }});

        const dlBtn = document.createElement("button");
        dlBtn.type = "button";
        dlBtn.className = "if-dl-btn";
        setButtonIconLabel(dlBtn, "download", "Baixar");
        dlBtn.addEventListener("click", function (ev) {{
          ev.preventDefault();
          ev.stopPropagation();
          openOrDownloadDirectViewOnce(bubble, true, false);
        }});

        const mobileBtn = document.createElement("button");
        mobileBtn.type = "button";
        mobileBtn.className = "if-dl-btn";
        mobileBtn.setAttribute("data-if-vo-mobile", "1");
        mobileBtn.title = tr("Fetch temporary media on demand via mobile API (when hidden on web)", "Buscar mídia temporária sob demanda pela API móvel (quando oculta na web)");
        mobileBtn.textContent = tr("Mobile API", "API móvel");
        mobileBtn.addEventListener("click", function (ev) {{
          ev.preventDefault();
          ev.stopPropagation();
          openOrDownloadDirectViewOnce(bubble, false, true);
        }});

        bar.appendChild(openBtn);
        bar.appendChild(dlBtn);
        bar.appendChild(mobileBtn);

        if (slot) {{
          slot.appendChild(bar);
        }} else if (bubble.tagName === "DIV" || bubble.tagName === "ARTICLE" || bubble.tagName === "SECTION" || bubble.tagName === "LI") {{
          bubble.appendChild(bar);
        }} else {{
          bubble.insertAdjacentElement("afterend", bar);
        }}
      }}

      const mBtn = bar.querySelector('[data-if-vo-mobile="1"]');
      if (mBtn) {{
        mBtn.style.display = (!hasReadyUrl || hasMissingUrl) && !IS_DEMO_SANDBOX ? "" : "none";
      }}
    }});

    syncDirectViewOnceHeaderPill(bubbles.length);
  }}

  function scheduleViewOnceUiRefresh() {{
    if (viewOnceRefreshTimer) clearTimeout(viewOnceRefreshTimer);
    viewOnceRefreshTimer = setTimeout(function () {{
      viewOnceRefreshTimer = null;
      enhanceDirectViewOncePlaceholders();
    }}, 120);
  }}

  // ── Media Playback: Video progress bar, seek, Reels audio, Stories, Preview
  let floatingBar = null;
  let floatingBarSlider = null;
  let floatingBarTime = null;
  let activeFloatingVideo = null;
  let floatingHideTimer = null;

  function formatVideoTime(sec) {{
    const s = Math.floor(sec || 0);
    const mm = Math.floor(s / 60);
    const ss = String(s % 60).padStart(2, "0");
    return mm + ":" + ss;
  }}

  function ensureFloatingVideoBar() {{
    if (floatingBar) return floatingBar;
    const c = cfg();
    const bar = document.createElement("div");
    bar.id = "if-floating-video-bar";
    bar.className = "if-video-controls";
    bar.setAttribute("data-if-injected", "video-bar");
    bar.style.position = "fixed";
    bar.style.zIndex = "999990";
    bar.style.display = "none";
    bar.style.marginTop = "0";
    bar.style.boxSizing = "border-box";

    const back = document.createElement("button");
    back.type = "button";
    back.className = "if-inline-btn";
    back.textContent = "-5s";
    back.addEventListener("click", function (ev) {{
      ev.stopPropagation();
      if (activeFloatingVideo) {{
        activeFloatingVideo.currentTime = Math.max(0, (activeFloatingVideo.currentTime || 0) - 5);
      }}
    }});
    bar.appendChild(back);

    const slider = document.createElement("input");
    slider.type = "range";
    slider.min = "0";
    slider.max = "100";
    slider.value = "0";
    if (!c.video_manual_seek) slider.disabled = true;
    slider.addEventListener("input", function () {{
      if (activeFloatingVideo && activeFloatingVideo.duration && isFinite(activeFloatingVideo.duration)) {{
        activeFloatingVideo.currentTime = (parseFloat(slider.value) / 100) * activeFloatingVideo.duration;
      }}
    }});
    bar.appendChild(slider);

    const timeLabel = document.createElement("span");
    timeLabel.textContent = "0:00";
    bar.appendChild(timeLabel);

    const fwd = document.createElement("button");
    fwd.type = "button";
    fwd.className = "if-inline-btn";
    fwd.textContent = "+5s";
    fwd.addEventListener("click", function (ev) {{
      ev.stopPropagation();
      if (activeFloatingVideo) {{
        const dur = isFinite(activeFloatingVideo.duration)
          ? activeFloatingVideo.duration
          : (activeFloatingVideo.currentTime || 0) + 5;
        activeFloatingVideo.currentTime = Math.min(dur, (activeFloatingVideo.currentTime || 0) + 5);
      }}
    }});
    bar.appendChild(fwd);

    bar.addEventListener("mouseenter", function () {{
      if (floatingHideTimer) {{
        clearTimeout(floatingHideTimer);
        floatingHideTimer = null;
      }}
    }});
    bar.addEventListener("mouseleave", function () {{
      scheduleHideFloatingBar();
    }});

    document.body.appendChild(bar);
    floatingBar = bar;
    floatingBarSlider = slider;
    floatingBarTime = timeLabel;
    return bar;
  }}

  function positionFloatingBarFor(video) {{
    if (!floatingBar || !video || !video.isConnected) return;
    const rect = video.getBoundingClientRect();
    if (rect.width < 80 || rect.height < 80) {{
      floatingBar.style.display = "none";
      return;
    }}
    const w = Math.min(Math.max(rect.width - 16, 180), 420);
    const left = Math.max(8, Math.min(window.innerWidth - w - 8, rect.left + (rect.width - w) / 2));
    const top = Math.max(8, Math.min(window.innerHeight - 44, rect.bottom - 42));
    floatingBar.style.width = w + "px";
    floatingBar.style.left = left + "px";
    floatingBar.style.top = top + "px";
    floatingBar.style.display = "flex";
    if (floatingBarSlider && video.duration && isFinite(video.duration)) {{
      floatingBarSlider.value = String(Math.round((video.currentTime / video.duration) * 100));
    }}
    if (floatingBarTime) {{
      floatingBarTime.textContent = formatVideoTime(video.currentTime);
    }}
  }}

  function scheduleHideFloatingBar() {{
    if (floatingHideTimer) clearTimeout(floatingHideTimer);
    floatingHideTimer = setTimeout(function () {{
      if (floatingBar) floatingBar.style.display = "none";
      activeFloatingVideo = null;
    }}, 350);
  }}

  function enhanceVideosAndPlayback() {{
    const c = cfg();
    document.querySelectorAll("video").forEach(function (video) {{
      // Start Reels with audio unmuted safely on play (avoid blocking autoplay before gesture)
      if (c.reels_start_with_audio && video.dataset.ifAudioBound !== "1") {{
        const isReel =
          Boolean(video.closest(".if-reel-card, [data-if-media-type='reel']")) ||
          location.pathname.indexOf("/reels") === 0 ||
          location.pathname.indexOf("/reel/") === 0;
        if (isReel) {{
          video.dataset.ifAudioBound = "1";
          video.addEventListener("play", function () {{
            try {{
              if (cfg().reels_start_with_audio && video.muted) {{
                video.muted = false;
              }}
            }} catch (_) {{}}
          }}, {{ once: true }});
        }}
      }}

      if ((c.video_progress_bar || c.video_manual_seek) && video.dataset.ifControlsBound !== "1") {{
        video.dataset.ifControlsBound = "1";
        if (IS_DEMO_SANDBOX) {{
          const bar = document.createElement("div");
          bar.className = "if-video-controls";
          bar.setAttribute("data-if-injected", "video-bar");

          if (c.video_manual_seek) {{
            const back = document.createElement("button");
            back.type = "button";
            back.className = "if-inline-btn";
            back.textContent = "-5s";
            back.addEventListener("click", function () {{
              video.currentTime = Math.max(0, (video.currentTime || 0) - 5);
            }});
            bar.appendChild(back);
          }}

          const slider = document.createElement("input");
          slider.type = "range";
          slider.min = "0";
          slider.max = "100";
          slider.value = "0";
          if (!c.video_manual_seek) slider.disabled = true;
          slider.addEventListener("input", function () {{
            if (video.duration && isFinite(video.duration)) {{
              video.currentTime = (parseFloat(slider.value) / 100) * video.duration;
            }}
          }});
          bar.appendChild(slider);

          const timeLabel = document.createElement("span");
          timeLabel.textContent = "0:00";
          bar.appendChild(timeLabel);

          if (c.video_manual_seek) {{
            const fwd = document.createElement("button");
            fwd.type = "button";
            fwd.className = "if-inline-btn";
            fwd.textContent = "+5s";
            fwd.addEventListener("click", function () {{
              const dur = isFinite(video.duration) ? video.duration : (video.currentTime || 0) + 5;
              video.currentTime = Math.min(dur, (video.currentTime || 0) + 5);
            }});
            bar.appendChild(fwd);
          }}

          video.addEventListener("timeupdate", function () {{
            if (video.duration && isFinite(video.duration)) {{
              slider.value = String(Math.round((video.currentTime / video.duration) * 100));
            }}
            timeLabel.textContent = formatVideoTime(video.currentTime);
          }});

          video.insertAdjacentElement("afterend", bar);
        }} else {{
          // Live Instagram: never mutate React's video container DOM; use floating overlay bar on body
          video.addEventListener("mouseenter", function () {{
            if (floatingHideTimer) {{
              clearTimeout(floatingHideTimer);
              floatingHideTimer = null;
            }}
            ensureFloatingVideoBar();
            activeFloatingVideo = video;
            positionFloatingBarFor(video);
          }});
          video.addEventListener("mouseleave", function () {{
            scheduleHideFloatingBar();
          }});
          video.addEventListener("timeupdate", function () {{
            if (activeFloatingVideo === video && floatingBar && floatingBar.style.display !== "none") {{
              if (floatingBarSlider && video.duration && isFinite(video.duration)) {{
                floatingBarSlider.value = String(Math.round((video.currentTime / video.duration) * 100));
              }}
              if (floatingBarTime) {{
                floatingBarTime.textContent = formatVideoTime(video.currentTime);
              }}
            }}
          }});
        }}
      }}
    }});

    // Stories autoplay / disable auto-advance flags for page/sandbox
    window.__instafastStoriesPlayback = {{
      autoplay: !!c.stories_autoplay,
      disableAutoAdvance: !!c.disable_stories_auto_advance
    }};

    // Media preview popover on hover
    if (c.media_preview_enabled) {{
      document.querySelectorAll("[data-if-preview-src]").forEach(function (el) {{
        if (el.dataset.ifPreviewBound === "1") return;
        el.dataset.ifPreviewBound = "1";
        el.addEventListener("mouseenter", function (ev) {{
          const src = el.getAttribute("data-if-preview-src");
          if (!src) return;
          if (!previewEl) {{
            previewEl = document.createElement("div");
            previewEl.className = "if-preview-popover";
            document.body.appendChild(previewEl);
          }}
          previewEl.innerHTML = "";
          const img = document.createElement("img");
          img.src = src;
          previewEl.appendChild(img);
          previewEl.style.left = Math.min(window.innerWidth - 340, ev.clientX + 16) + "px";
          previewEl.style.top = Math.min(window.innerHeight - 340, ev.clientY + 16) + "px";
          previewEl.style.display = "block";
        }});
        el.addEventListener("mouseleave", function () {{
          if (previewEl) previewEl.style.display = "none";
        }});
      }});
    }}
  }}

  // ── Text & Communication: Copy, Translate, Links ────────────────────────
  function attachTranslateButton(container, textEl, context) {{
    if (!container || !textEl || container.querySelector("[data-if-translate-btn]")) return;
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "if-inline-btn";
    btn.setAttribute("data-if-translate-btn", context);
    setButtonIconLabel(btn, "translate", tr("Translate", "Traduzir"));
    btn.addEventListener("click", function () {{
      const text = textEl.textContent.trim();
      if (!text) return;
      const reqId = "tr_" + Date.now() + "_" + Math.random().toString(36).slice(2, 7);
      pendingTranslations.set(reqId, container);
      // Fallback cleanup so a dropped translation result can never pin the
      // message DOM subtree forever.
      setTimeout(function () {{ pendingTranslations.delete(reqId); }}, 30000);
      setButtonIconLabel(btn, "translate", tr("Translating...", "Traduzindo..."));
      bridge.send({{
        type: "translate_request",
        request_id: reqId,
        context: context,
        text: text,
        target_lang: cfg().translate_target_lang || "pt"
      }});
    }});
    container.appendChild(btn);
  }}

  bridge.onTranslation(function (res) {{
    if (!res || !res.request_id) return;
    const container = pendingTranslations.get(res.request_id);
    pendingTranslations.delete(res.request_id);
    if (!container) return;
    const btn = container.querySelector("[data-if-translate-btn]");
    if (btn) setButtonIconLabel(btn, "translate", tr("Translate", "Traduzir"));
    let box = container.querySelector(".if-translation-box");
    if (!box) {{
      box = document.createElement("div");
      box.className = "if-translation-box";
      container.appendChild(box);
    }}
    box.textContent = res.error ? (tr("Translation error: ", "Erro na tradução: ") + res.error) : res.translated_text;
  }});

  function enhanceTextAndCommunication() {{
    const c = cfg();

    // Captions: copy + translate
    document.querySelectorAll("[data-if-caption]").forEach(function (capEl) {{
      const parent = capEl.parentElement || capEl;
      if (c.copy_captions && !parent.querySelector("[data-if-copy-caption]")) {{
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "if-inline-btn";
        btn.setAttribute("data-if-copy-caption", "1");
        setButtonIconLabel(btn, "copy", tr("Copy caption", "Copiar legenda"));
        btn.addEventListener("click", function () {{
          copyToClipboard("caption", capEl.textContent);
        }});
        parent.appendChild(btn);
      }}
      if (c.translate_posts) {{
        attachTranslateButton(parent, capEl, "post");
      }}
    }});

    // Comments: copy + translate + clickable links
    document.querySelectorAll("[data-if-comment]").forEach(function (comEl) {{
      const textNode = comEl.querySelector("[data-if-comment-text]") || comEl;
      if (c.clickable_comment_links && comEl.dataset.ifLinkified !== "1") {{
        comEl.dataset.ifLinkified = "1";
        linkifyElement(textNode);
      }}
      if (c.copy_comments && !comEl.querySelector("[data-if-copy-comment]")) {{
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "if-inline-btn";
        btn.setAttribute("data-if-copy-comment", "1");
        setButtonIconLabel(btn, "copy", tr("Copy", "Copiar"));
        btn.addEventListener("click", function () {{
          copyToClipboard("comment", textNode.textContent);
        }});
        comEl.appendChild(btn);
      }}
      if (c.translate_comments) {{
        attachTranslateButton(comEl, textNode, "comment");
      }}
    }});

    // Direct messages: translate
    if (c.translate_direct) {{
      document.querySelectorAll("[data-if-direct-msg]").forEach(function (msgEl) {{
        const textNode = msgEl.querySelector("[data-if-msg-text]") || msgEl;
        attachTranslateButton(msgEl, textNode, "direct");
      }});
    }}
  }}

  function linkifyElement(el) {{
    if (!el || el.querySelector("a")) return;
    const text = el.textContent || "";
    const urlRegex = /(https?:\/\/[^\s<>"]+)/g;
    if (!urlRegex.test(text)) return;
    const parts = text.split(urlRegex);
    el.textContent = "";
    parts.forEach(function (part) {{
      if (/^https?:\/\//.test(part)) {{
        const a = document.createElement("a");
        a.href = part;
        a.textContent = part;
        a.style.color = "var(--if-link)";
        a.style.textDecoration = "underline";
        a.setAttribute("data-if-external-link", "1");
        el.appendChild(a);
      }} else {{
        el.appendChild(document.createTextNode(part));
      }}
    }});
  }}

  // Open links in external browser via IPC
  document.addEventListener("click", function (ev) {{
    if (!cfg().open_links_external) return;
    const link = ev.target && ev.target.closest("a[href]");
    if (!link) return;
    const href = link.getAttribute("href") || "";
    if (!/^https?:\/\//i.test(href)) return;
    if (href.indexOf("instagram.com") !== -1 && !link.hasAttribute("data-if-external-link")) return;
    ev.preventDefault();
    bridge.send({{ type: "open_external_url", url: href }});
  }}, true);

  // ── Ad-blocking DOM sweep ───────────────────────────────────────────────
{sponsored_detection}
  function sweepSponsoredDom() {{
    const c = cfg();
    const blockFeed = Boolean(c.block_feed_ads || c.hide_sponsored_posts);
    const blockReels = Boolean(c.block_reels_ads);
    if (!(blockFeed || c.block_story_ads || blockReels || c.block_shopping_ads)) {{
      return;
    }}
    let removed = 0;
    if (blockFeed) {{
      document.querySelectorAll("article").forEach(function (art) {{
        const sponsored = isSponsoredArticle(art);
        if (sponsored) {{
          const wasAlreadyHidden = art.dataset.ifSponsored === "true";
          art.dataset.ifSponsored = "true";
          art.classList.add("if-sponsored-collapsed");
          art.querySelectorAll("video").forEach(function (v) {{
            try {{
              v.pause();
              v.muted = true;
            }} catch (_) {{}}
          }});
          art.querySelectorAll('[data-if-injected="download"]').forEach(function (b) {{
            b.remove();
          }});
          if (!wasAlreadyHidden) removed += 1;
        }} else if (art.dataset.ifSponsored === "true" && !IS_DEMO_SANDBOX) {{
          // React virtualized feed recycled this <article> into an organic post -> unhide cleanly
          delete art.dataset.ifSponsored;
          art.classList.remove("if-sponsored-collapsed");
        }}
      }});
    }}
    if (blockReels && !IS_DEMO_SANDBOX && /^\/reels?(\/|$)/i.test(location.pathname || "")) {{
      document.querySelectorAll("main section, main article").forEach(function (card) {{
        if (card.dataset.ifSponsored === "true") return;
        if (isSponsoredArticle(card)) {{
          card.dataset.ifSponsored = "true";
          card.style.setProperty("display", "none", "important");
          card.querySelectorAll("video").forEach(function (v) {{
            try {{ v.pause(); v.muted = true; }} catch (_) {{}}
          }});
          removed += 1;
        }}
      }});
    }}
    if (removed > 0) {{
      bridge.bumpStat("ads_blocked", removed);
    }}
  }}

  // ── Native Instagram Sidebar Hiding, Live Badges, Viewer Avatar & Profile Search ──
  const IG_RESERVED_PATHS = new Set([
    "", "direct", "reels", "reel", "explore", "accounts", "stories", "p", "tv", "about", "legal", "developer", "api"
  ]);
  let cachedNativeSidebar = null;
  let lastViewerKey = "";
  let lastBadgeKey = "";
  let pendingOpenStories = false;

  function findNativeInstagramSidebar() {{
    if (IS_DEMO_SANDBOX) return null;
    if (cachedNativeSidebar && document.contains(cachedNativeSidebar) &&
        cachedNativeSidebar.querySelector('a[href*="/direct/inbox"]') &&
        cachedNativeSidebar.querySelector('a[href*="/reels"], a[href="/"]')) {{
      return cachedNativeSidebar;
    }}
    cachedNativeSidebar = null;
    const directLink = document.querySelector('a[href*="/direct/inbox"]');
    const reelsLink = document.querySelector('a[href*="/reels"]');
    const homeLink = document.querySelector('a[href="/"]');
    const anchor = directLink || reelsLink || homeLink;
    if (!anchor) return null;

    let cur = anchor.parentElement;
    let best = null;
    for (let depth = 0; depth < 12 && cur && cur !== document.body; depth++) {{
      if (cur.tagName === "MAIN" || cur.getAttribute("role") === "main") break;
      const hasDirect = Boolean(cur.querySelector('a[href*="/direct/inbox"]'));
      const hasReelsOrHome = Boolean(cur.querySelector('a[href*="/reels"], a[href="/"]'));
      if (hasDirect && hasReelsOrHome) {{
        const rect = cur.getBoundingClientRect();
        // Exclude full-page wrappers; keep the narrow left navigation column (<= 340px)
        const isAlreadyTagged = cur.getAttribute("data-if-native-sidebar") === "1";
        if (isAlreadyTagged || (rect.width > 0 && rect.width <= 340 && rect.left <= 40)) {{
          best = cur;
        }}
      }}
      cur = cur.parentElement;
    }}
    cachedNativeSidebar = best;
    return best;
  }}

  function hideNativeInstagramSidebar() {{
    if (IS_DEMO_SANDBOX) return;
    const sidebar = findNativeInstagramSidebar();
    if (!sidebar) return;
    if (sidebar.getAttribute("data-if-native-sidebar") !== "1") {{
      sidebar.setAttribute("data-if-native-sidebar", "1");
    }}
    // Clear left margin/padding reserved for Instagram's native sidebar on adjacent/parent layout containers
    const parent = sidebar.parentElement;
    if (parent && parent !== document.body) {{
      const siblings = parent.children;
      for (let i = 0; i < siblings.length; i++) {{
        const sib = siblings[i];
        if (sib === sidebar || sib.nodeType !== 1) continue;
        try {{
          const cs = window.getComputedStyle(sib);
          const ml = parseFloat(cs.marginLeft || "0");
          const pl = parseFloat(cs.paddingLeft || "0");
          if ((ml >= 50 && ml <= 360) || (pl >= 50 && pl <= 360)) {{
            sib.setAttribute("data-if-native-sidebar-offset", "1");
          }}
        }} catch (_) {{}}
      }}
    }}
    const mainEl = document.querySelector("main");
    if (mainEl && mainEl.parentElement) {{
      try {{
        const cs = window.getComputedStyle(mainEl.parentElement);
        const ml = parseFloat(cs.marginLeft || "0");
        if (ml >= 50 && ml <= 360) {{
          mainEl.parentElement.setAttribute("data-if-native-sidebar-offset", "1");
        }}
      }} catch (_) {{}}
    }}
  }}

  function findSidebarNavButton(kind) {{
    const sidebar = findNativeInstagramSidebar();
    // A feed/DM link is not evidence of the signed-in viewer.
    if (kind === "profile" && !sidebar) return null;
    const scope = sidebar || document;
    if (kind === "search") {{
      const svg = scope.querySelector('svg[aria-label*="Pesquis"], svg[aria-label*="Search"]');
      if (svg) return svg.closest('a, button, div[role="button"]');
      const els = scope.querySelectorAll('a, button, div[role="button"]');
      for (let i = 0; i < els.length; i++) {{
        const txt = (els[i].textContent || "").trim().toLowerCase();
        if (txt === "pesquisar" || txt === "search") return els[i];
      }}
      return null;
    }}
    if (kind === "notifications") {{
      const svg = scope.querySelector('svg[aria-label*="Notifica"], svg[aria-label*="Activity"]');
      if (svg) return svg.closest('a, button, div[role="button"]');
      const link = scope.querySelector('a[href*="/accounts/activity"]');
      if (link) return link;
      const els = scope.querySelectorAll('a, button, div[role="button"]');
      for (let i = 0; i < els.length; i++) {{
        const txt = (els[i].textContent || "").trim().toLowerCase();
        if (txt === "notificações" || txt === "notificacoes" || txt === "notifications") return els[i];
      }}
      return null;
    }}
    if (kind === "direct") {{
      return scope.querySelector('a[href*="/direct/inbox"]');
    }}
    if (kind === "home") {{
      return scope.querySelector('a[href="/"]');
    }}
    if (kind === "profile") {{
      const links = scope.querySelectorAll('a[href^="/"]');
      const candidates = [];
      const labeled = [];
      for (let i = 0; i < links.length; i++) {{
        const a = links[i];
        const href = (a.getAttribute("href") || "").split("?")[0];
        const m = href.match(/^\/([A-Za-z0-9._]{{1,40}})\/?$/);
        if (!m) continue;
        const uname = m[1];
        if (IG_RESERVED_PATHS.has(uname.toLowerCase())) continue;
        const label = [a.getAttribute("aria-label"), a.getAttribute("title"), a.textContent]
          .some(function (text) {{ return /^(?:profile|perfil)$/i.test((text || "").trim()); }});
        if (label) labeled.push(a);
        if (a.querySelector("img")) candidates.push(a);
      }}
      if (labeled.length) return labeled.length === 1 ? labeled[0] : null;
      return candidates.length === 1 ? candidates[0] : null;
    }}
    return null;
  }}

  function extractNumericBadgeFromElement(el) {{
    if (!el) return 0;
    const aria = el.getAttribute("aria-label") || "";
    const ariaMatch = aria.match(/(\d+)\s*(?:novas?|unread|mensagen|notifica|message|notification)/i);
    if (ariaMatch) {{
      const n = parseInt(ariaMatch[1], 10);
      if (Number.isFinite(n) && n > 0) return n;
    }}
    const spans = el.querySelectorAll("span, div");
    for (let i = 0; i < spans.length; i++) {{
      const node = spans[i];
      if (node.children.length > 0) continue;
      const t = (node.textContent || "").trim();
      if (/^\d{{1,3}}\+?$/.test(t)) {{
        const n = parseInt(t, 10);
        if (Number.isFinite(n) && n > 0) return n;
      }}
    }}
    return 0;
  }}

  function hasUnreadDotInElement(el) {{
    if (!el) return false;
    const nodes = el.querySelectorAll("span, div");
    for (let i = 0; i < nodes.length; i++) {{
      const node = nodes[i];
      if ((node.textContent || "").trim() !== "") continue;
      try {{
        const cs = window.getComputedStyle(node);
        const bg = (cs.backgroundColor || "").toLowerCase();
        const w = parseFloat(cs.width || "0");
        const h = parseFloat(cs.height || "0");
        if (
          w >= 5 && w <= 16 && h >= 5 && h <= 16 &&
          (bg.indexOf("255, 48, 64") !== -1 || bg.indexOf("237, 73, 86") !== -1 || bg.indexOf("255, 48") !== -1)
        ) {{
          return true;
        }}
      }} catch (_) {{}}
    }}
    return false;
  }}

  function syncViewerProfileAndBadges() {{
    if (IS_DEMO_SANDBOX) return;
    // 1. Viewer username & avatar from native profile nav item
    const profLink = findSidebarNavButton("profile");
    if (profLink) {{
      const href = (profLink.getAttribute("href") || "").split("?")[0];
      const m = href.match(/^\/([A-Za-z0-9._]{{1,40}})\/?$/);
      if (m && !IG_RESERVED_PATHS.has(m[1].toLowerCase())) {{
        const uname = m[1];
        const img = profLink.querySelector("img");
        const avatarUrl = img && img.src && /^https?:\/\//i.test(img.src) ? img.src : null;
        const key = uname + "|" + (avatarUrl || "");
        if (key !== lastViewerKey) {{
          lastViewerKey = key;
          bridge.send({{
            type: "viewer_profile_update",
            username: uname,
            avatar_url: avatarUrl
          }});
        }}
      }}
    }}

    // 2. Live Direct unread count + Notifications count / dot
    const directEl = findSidebarNavButton("direct");
    const notifEl = findSidebarNavButton("notifications");
    let directUnread = extractNumericBadgeFromElement(directEl);
    if (directUnread === 0 && typeof document.title === "string") {{
      const tm = document.title.match(/^\((\d+)\)\s*/);
      if (tm && location.pathname.indexOf("/direct") === 0) {{
        const n = parseInt(tm[1], 10);
        if (Number.isFinite(n) && n > 0) directUnread = n;
      }}
    }}
    const notifUnread = extractNumericBadgeFromElement(notifEl);
    const notifDot = notifUnread > 0 || hasUnreadDotInElement(notifEl);
    const badgeKey = directUnread + "|" + notifUnread + "|" + (notifDot ? "1" : "0");
    if (badgeKey !== lastBadgeKey) {{
      lastBadgeKey = badgeKey;
      bridge.send({{
        type: "nav_badges_update",
        direct_unread: directUnread,
        notifications_unread: notifUnread,
        notifications_dot: notifDot
      }});
    }}
  }}

  function clickFirstFeedStory() {{
    const traySelectors = [
      'div[role="menu"] button[aria-label*="Story"]',
      'ul li button[aria-label*="Story"]',
      'div[role="presentation"] ul li button',
      'section ul li button',
      'div[role="button"] canvas'
    ];
    for (let i = 0; i < traySelectors.length; i++) {{
      const el = document.querySelector(traySelectors[i]);
      if (el) {{
        const target = el.closest('button, a, div[role="button"]') || el;
        target.click();
        return true;
      }}
    }}
    return false;
  }}

  function handleOpenStories() {{
    if (IS_DEMO_SANDBOX) {{
      if (typeof window.switchTab === "function") window.switchTab("stories");
      return;
    }}
    if (location.pathname === "/" || location.pathname === "") {{
      window.scrollTo({{ top: 0, behavior: "smooth" }});
      if (!clickFirstFeedStory()) {{
        showToast(tr("No Stories available at the top of the Feed.", "Nenhum Story disponível no topo do Feed."));
      }}
      return;
    }}
    pendingOpenStories = true;
    try {{ sessionStorage.setItem("if_open_stories_once", "1"); }} catch (_) {{}}
    const homeBtn = findSidebarNavButton("home");
    if (homeBtn) {{
      homeBtn.click();
      setTimeout(function () {{
        if (pendingOpenStories && clickFirstFeedStory()) {{
          pendingOpenStories = false;
          try {{ sessionStorage.removeItem("if_open_stories_once"); }} catch (_) {{}}
        }}
      }}, 900);
    }} else {{
      location.assign("https://www.instagram.com/");
    }}
  }}

  function extractSearchProfilesFromPayload(payload) {{
    if (!payload || typeof payload !== "object") return [];
    const rawUsers = [];
    const pushCandidate = function (cand) {{
      if (!cand || typeof cand !== "object") return;
      const u = (cand.user && typeof cand.user === "object") ? cand.user : cand;
      if (u && typeof u.username === "string" && u.username.trim()) {{
        rawUsers.push(u);
      }}
    }};

    const conn =
      payload.data &&
      typeof payload.data === "object" &&
      (payload.data.xdt_api__v1__fbsearch__topsearch_connection ||
        payload.data.xdt_api__v1__fbsearch__non_profiled_serp ||
        payload.data.fbsearch_topsearch);
    if (conn && Array.isArray(conn.users)) {{
      for (let i = 0; i < conn.users.length; i++) pushCandidate(conn.users[i]);
    }}
    if (conn && Array.isArray(conn.list)) {{
      for (let i = 0; i < conn.list.length; i++) pushCandidate(conn.list[i]);
    }}
    if (Array.isArray(payload.users)) {{
      for (let i = 0; i < payload.users.length; i++) pushCandidate(payload.users[i]);
    }}
    if (Array.isArray(payload.list)) {{
      for (let i = 0; i < payload.list.length; i++) pushCandidate(payload.list[i]);
    }}
    if (payload.data && payload.data.user && typeof payload.data.user === "object") {{
      pushCandidate(payload.data.user);
    }}

    const seen = new Set();
    const profiles = [];
    for (let j = 0; j < rawUsers.length && profiles.length < 8; j++) {{
      const u = rawUsers[j];
      const uname = String(u.username || "").trim();
      if (!uname || seen.has(uname.toLowerCase())) continue;
      seen.add(uname.toLowerCase());
      profiles.push({{
        username: uname,
        full_name: String(u.full_name || ""),
        is_verified: Boolean(u.is_verified),
        profile_pic_url: u.profile_pic_url ? String(u.profile_pic_url) : null,
        user_id: u.pk || u.id ? String(u.pk || u.id) : null
      }});
    }}
    return profiles;
  }}

  function resolveSearchGraphqlDocIds(meta) {{
    const ids = [];
    const add = function (id, name) {{
      const s = String(id || "").trim();
      if (!s || !/^\d+$/.test(s)) return;
      if (ids.some(function (x) {{ return x.docId === s; }})) return;
      ids.push({{ docId: s, friendlyName: name || "PolarisSearchBoxRefetchableQuery" }});
    }};
    if (meta && meta.searchDocId) {{
      add(meta.searchDocId, meta.searchFriendlyName || "PolarisSearchBoxRefetchableQuery");
    }}
    // Dynamically resolve the current deployment's Relay operation doc_id from Instagram's Haste registry
    if (typeof window.require === "function") {{
      const modNames = [
        ["PolarisSearchBoxRefetchableQuery_instagramRelayOperation", "PolarisSearchBoxRefetchableQuery"],
        ["PolarisSearchBoxQuery_instagramRelayOperation", "PolarisSearchBoxQuery"],
        ["usePolarisSearchBoxQuery_instagramRelayOperation", "usePolarisSearchBoxQuery"]
      ];
      for (let i = 0; i < modNames.length; i++) {{
        try {{
          const v = window.require(modNames[i][0]);
          if (typeof v === "string" || typeof v === "number") {{
            add(v, modNames[i][1]);
          }} else if (v && (v.default || v.id)) {{
            add(v.default || v.id, modNames[i][1]);
          }}
        }} catch (_) {{}}
      }}
    }}
    add("27706427925724183", "PolarisSearchBoxRefetchableQuery");
    return ids;
  }}

  async function tryGraphqlProfileSearch(rawQuery) {{
    const meta = getPolarisMeta();
    const candidates = resolveSearchGraphqlDocIds(meta);
    if (candidates.length === 0) return null;
    const baseParams = (meta && meta.graphqlBaseParams && typeof meta.graphqlBaseParams === "object")
      ? meta.graphqlBaseParams
      : {{}};
    const lsd = (meta && meta.lsd) || baseParams.lsd || "";
    const fbDtsg = (meta && meta.fbDtsg) || baseParams.fb_dtsg || "";
    const vars = JSON.stringify({{
      data: {{
        context: "blended",
        include_reel: "true",
        query: rawQuery,
        rank_token: "",
        search_surface: "web_top_search"
      }},
      hasQuery: true
    }});
    const gqlPaths = ["/graphql/query", "/api/graphql"];
    for (let ci = 0; ci < candidates.length; ci++) {{
      const cand = candidates[ci];
      const form = new URLSearchParams();
      const baseKeys = Object.keys(baseParams);
      for (let bi = 0; bi < baseKeys.length; bi++) {{
        form.set(baseKeys[bi], String(baseParams[baseKeys[bi]]));
      }}
      if (fbDtsg) form.set("fb_dtsg", fbDtsg);
      if (lsd) {{
        form.set("lsd", lsd);
        form.set("jazoest", computeJazoest(lsd));
      }}
      form.set("fb_api_caller_class", "RelayModern");
      form.set("fb_api_req_friendly_name", cand.friendlyName);
      form.set("variables", vars);
      form.set("server_timestamps", "true");
      form.set("doc_id", cand.docId);

      const hdrs = igApiHeaders({{
        "Content-Type": "application/x-www-form-urlencoded",
        "X-FB-Friendly-Name": cand.friendlyName
      }});
      if (lsd) hdrs["X-FB-LSD"] = lsd;

      for (let pi = 0; pi < gqlPaths.length; pi++) {{
        try {{
          const resp = await apiFetch(gqlPaths[pi], {{
            method: "POST",
            credentials: "include",
            redirect: "manual",
            headers: hdrs,
            body: form.toString()
          }});
          const parsed = await parseIgJsonResponse(resp);
          if (!parsed.ok || !parsed.payload) continue;
          const hasData =
            parsed.payload.data &&
            typeof parsed.payload.data === "object" &&
            (parsed.payload.data.xdt_api__v1__fbsearch__topsearch_connection ||
              parsed.payload.data.xdt_api__v1__fbsearch__non_profiled_serp ||
              parsed.payload.data.fbsearch_topsearch);
          if (hasData) {{
            return extractSearchProfilesFromPayload(parsed.payload);
          }}
        }} catch (_) {{}}
      }}
    }}
    return null;
  }}

  async function handleSearchIgProfiles(cmd) {{
    const reqId = String((cmd && cmd.request_id) || "");
    const rawQuery = String((cmd && cmd.query) || "").trim().replace(/^@+/, "");
    if (!reqId || rawQuery.length < 2) return;

    if (IS_DEMO_SANDBOX) {{
      const q = rawQuery.toLowerCase();
      const demo = [
        {{ username: "ana.foto", full_name: "Ana Fotografia", is_verified: true }},
        {{ username: "rust.br", full_name: "Rust Brasil", is_verified: false }},
        {{ username: "dev.linux", full_name: "Linux Desktop Dev", is_verified: false }},
        {{ username: "design.ui", full_name: "Design & UI", is_verified: true }}
      ].filter(function (u) {{
        return u.username.indexOf(q) !== -1 || u.full_name.toLowerCase().indexOf(q) !== -1;
      }});
      bridge.send({{
        type: "ig_profile_search_result",
        request_id: reqId,
        query: rawQuery,
        profiles: demo,
        error: null
      }});
      return;
    }}

    const headers = igApiHeaders({{ "Accept": "application/json, */*" }});
    const restEndpoints = [
      "/api/v1/web/search/topsearch/?context=blended&query=" + encodeURIComponent(rawQuery) + "&include_reel=true",
      "/web/search/topsearch/?context=blended&query=" + encodeURIComponent(rawQuery),
      "/api/v1/fbsearch/topsearch_flat/?context=blended&query=" + encodeURIComponent(rawQuery) + "&include_reel=false",
      "/api/v1/users/search/?q=" + encodeURIComponent(rawQuery) + "&count=12"
    ];

    // 1. Try Instagram Web's primary topsearch REST endpoint first
    for (let i = 0; i < 2; i++) {{
      try {{
        const resp = await apiFetch(restEndpoints[i], {{
          method: "GET",
          credentials: "include",
          redirect: "manual",
          headers: headers
        }});
        const parsed = await parseIgJsonResponse(resp);
        if (parsed.ok && parsed.payload && (Array.isArray(parsed.payload.users) || Array.isArray(parsed.payload.list))) {{
          bridge.send({{
            type: "ig_profile_search_result",
            request_id: reqId,
            query: rawQuery,
            profiles: extractSearchProfilesFromPayload(parsed.payload),
            error: null
          }});
          return;
        }}
      }} catch (_) {{}}
    }}

    // 2. Try Polaris GraphQL search (live Relay doc_id or fallback)
    try {{
      const gqlProfiles = await tryGraphqlProfileSearch(rawQuery);
      if (Array.isArray(gqlProfiles)) {{
        bridge.send({{
          type: "ig_profile_search_result",
          request_id: reqId,
          query: rawQuery,
          profiles: gqlProfiles,
          error: null
        }});
        return;
      }}
    }} catch (_) {{}}

    // 3. Legacy REST fallbacks
    for (let i = 2; i < restEndpoints.length; i++) {{
      try {{
        const resp = await apiFetch(restEndpoints[i], {{
          method: "GET",
          credentials: "include",
          redirect: "manual",
          headers: headers
        }});
        const parsed = await parseIgJsonResponse(resp);
        if (parsed.ok && parsed.payload && (Array.isArray(parsed.payload.users) || Array.isArray(parsed.payload.list))) {{
          bridge.send({{
            type: "ig_profile_search_result",
            request_id: reqId,
            query: rawQuery,
            profiles: extractSearchProfilesFromPayload(parsed.payload),
            error: null
          }});
          return;
        }}
      }} catch (_) {{}}
    }}

    // 4. Direct exact-handle fallback via web_profile_info
    if (/^[a-z0-9._]{{2,30}}$/i.test(rawQuery)) {{
      try {{
        const resp = await apiFetch(
          "/api/v1/users/web_profile_info/?username=" + encodeURIComponent(rawQuery),
          {{
            method: "GET",
            credentials: "include",
            redirect: "manual",
            headers: headers
          }}
        );
        const parsed = await parseIgJsonResponse(resp);
        if (parsed.ok && parsed.payload) {{
          const profiles = extractSearchProfilesFromPayload(parsed.payload);
          if (profiles.length > 0) {{
            bridge.send({{
              type: "ig_profile_search_result",
              request_id: reqId,
              query: rawQuery,
              profiles: profiles,
              error: null
            }});
            return;
          }}
        }}
      }} catch (_) {{}}
    }}

    bridge.send({{
      type: "ig_profile_search_result",
      request_id: reqId,
      query: rawQuery,
      profiles: [],
      error: tr("Could not search Instagram profiles.", "Não foi possível consultar perfis no Instagram.")
    }});
  }}

  if (typeof bridge.onOpenStories === "function") {{
    bridge.onOpenStories(handleOpenStories);
  }}
  if (typeof bridge.onToggleIgSearch === "function") {{
    bridge.onToggleIgSearch(function () {{
      if (IS_DEMO_SANDBOX) {{
        showToast("Busca de perfis disponível na conta conectada ou na barra superior (Ctrl+K).");
        return;
      }}
      const btn = findSidebarNavButton("search");
      if (btn) {{
        btn.click();
      }} else {{
        location.assign("https://www.instagram.com/explore/");
      }}
    }});
  }}
  if (typeof bridge.onToggleIgNotifications === "function") {{
    bridge.onToggleIgNotifications(function () {{
      if (IS_DEMO_SANDBOX) {{
        showToast("Notificações nativas disponíveis na conta conectada.");
        return;
      }}
      const btn = findSidebarNavButton("notifications");
      if (btn) {{
        btn.click();
        setTimeout(syncViewerProfileAndBadges, 600);
      }} else {{
        location.assign("https://www.instagram.com/accounts/activity/");
      }}
    }});
  }}
  if (typeof bridge.onOpenViewerProfile === "function") {{
    bridge.onOpenViewerProfile(function () {{
      if (IS_DEMO_SANDBOX) {{
        if (typeof window.switchTab === "function") window.switchTab("profile");
        return;
      }}
      const btn = findSidebarNavButton("profile");
      if (btn) {{
        btn.click();
      }} else {{
        location.assign("https://www.instagram.com/accounts/edit/");
      }}
    }});
  }}
  async function handleCheckUserBlockStatus(cmd) {{
    const reqId = String((cmd && cmd.request_id) || "");
    const username = String((cmd && cmd.username) || "").trim().replace(/^@+/, "");
    if (!reqId || !username) return;

    if (IS_DEMO_SANDBOX) {{
      const lower = username.toLowerCase();
      const isBlockedDemo = lower.indexOf("bloq") !== -1 || lower.indexOf("block") !== -1;
      const isDeletedDemo = lower.indexOf("apag") !== -1 || lower.indexOf("delet") !== -1;
      bridge.send({{
        type: "block_status_check_result",
        request_id: reqId,
        username: username,
        auth_found: !(isBlockedDemo || isDeletedDemo),
        auth_status: (isBlockedDemo || isDeletedDemo) ? 404 : 200,
        has_blocked_viewer: isBlockedDemo,
        blocked_by_viewer: false,
        is_private: false,
        full_name: (isBlockedDemo || isDeletedDemo) ? null : ("Perfil Demo @" + username),
        followers_count: (isBlockedDemo || isDeletedDemo) ? null : 1240,
        posts_count: (isBlockedDemo || isDeletedDemo) ? null : 42,
        auth_error: null
      }});
      return;
    }}

    try {{
      const resp = await apiFetch(
        "/api/v1/users/web_profile_info/?username=" + encodeURIComponent(username),
        {{
          method: "GET",
          credentials: "include",
          redirect: "manual",
          headers: igApiHeaders({{ "Accept": "application/json, */*" }})
        }}
      );
      const parsed = await parseIgJsonResponse(resp);
      const u = parsed.ok && parsed.payload && parsed.payload.data && parsed.payload.data.user;
      if (u && typeof u === "object") {{
        bridge.send({{
          type: "block_status_check_result",
          request_id: reqId,
          username: String(u.username || username),
          auth_found: true,
          auth_status: parsed.status || 200,
          has_blocked_viewer: Boolean(u.has_blocked_viewer),
          blocked_by_viewer: Boolean(u.blocked_by_viewer),
          is_private: Boolean(u.is_private),
          full_name: u.full_name ? String(u.full_name) : null,
          followers_count: (u.edge_followed_by && typeof u.edge_followed_by.count === "number") ? u.edge_followed_by.count : null,
          posts_count: (u.edge_owner_to_timeline_media && typeof u.edge_owner_to_timeline_media.count === "number") ? u.edge_owner_to_timeline_media.count : null,
          auth_error: null
        }});
        return;
      }}
      if (parsed.status === 404 || (parsed.ok && parsed.payload && parsed.payload.data && parsed.payload.data.user === null)) {{
        bridge.send({{
          type: "block_status_check_result",
          request_id: reqId,
          username: username,
          auth_found: false,
          auth_status: parsed.status || 404,
          has_blocked_viewer: false,
          blocked_by_viewer: false,
          is_private: false,
          full_name: null,
          followers_count: null,
          posts_count: null,
          auth_error: null
        }});
        return;
      }}
      bridge.send({{
        type: "block_status_check_result",
        request_id: reqId,
        username: username,
        auth_found: false,
        auth_status: parsed.status || 0,
        has_blocked_viewer: false,
        blocked_by_viewer: false,
        is_private: false,
        full_name: null,
        followers_count: null,
        posts_count: null,
        auth_error: parsed.authRequired
          ? tr("Instagram session not authenticated.", "Sessão não autenticada no Instagram.")
          : (parsed.status === 429
            ? tr("Instagram temporary rate limit (HTTP 429).", "Limite temporário do Instagram (HTTP 429).")
            : "HTTP " + (parsed.status || 0))
      }});
    }} catch (err) {{
      bridge.send({{
        type: "block_status_check_result",
        request_id: reqId,
        username: username,
        auth_found: false,
        auth_status: 0,
        has_blocked_viewer: false,
        blocked_by_viewer: false,
        is_private: false,
        full_name: null,
        followers_count: null,
        posts_count: null,
        auth_error: (err && err.message)
          ? String(err.message)
          : tr("Network error in the authenticated lookup.", "Erro de rede na consulta autenticada.")
      }});
    }}
  }}

  if (typeof bridge.onSearchIgProfiles === "function") {{
    bridge.onSearchIgProfiles(function (cmd) {{
      handleSearchIgProfiles(cmd);
    }});
  }}
  if (typeof bridge.onCheckBlockStatus === "function") {{
    bridge.onCheckBlockStatus(function (cmd) {{
      handleCheckUserBlockStatus(cmd);
    }});
  }}

  // Complete deferred story open after navigating back to Feed
  try {{
    if (!IS_DEMO_SANDBOX && sessionStorage.getItem("if_open_stories_once") === "1" && (location.pathname === "/" || location.pathname === "")) {{
      sessionStorage.removeItem("if_open_stories_once");
      setTimeout(function () {{ clickFirstFeedStory(); }}, 1100);
    }}
  }} catch (_) {{}}

  setInterval(function () {{
    if (!IS_DEMO_SANDBOX && document.visibilityState !== "hidden") {{
      hideNativeInstagramSidebar();
      syncViewerProfileAndBadges();
    }}
  }}, 2500);

  // ── Main scan & reactive listeners ──────────────────────────────────────
  function runPass() {{
    hideNativeInstagramSidebar();
    syncViewerProfileAndBadges();
    syncSwipeGuards();
    syncFloatingMediaPills();
    sweepSponsoredDom();
    enhanceDownloadableMedia();
    enhanceProfileSection();
    enhanceDirectInbox();
    enhanceVideosAndPlayback();
    enhanceTextAndCommunication();
  }}

  bridge.onConfig(function () {{
    runPass();
  }});

  bridge.onChatUnlocked(function () {{
    enhanceDirectInbox();
    showToast(tr("Chat unlocked", "Conversa desbloqueada"));
  }});

  bridge.onDownloadStatus(function (st) {{
    if (!st) return;
    if (st.status === "completed") {{
      showToast(tr("Download complete!", "Download concluído!"));
    }} else if (st.status === "error") {{
      showToast(tr("Download error: ", "Erro no download: ") + (st.error || ""));
    }}
  }});

  if (typeof bridge.onViewOnceStatus === "function") {{
    bridge.onViewOnceStatus(function () {{
      scheduleViewOnceUiRefresh();
    }});
  }}

  if (typeof bridge.onViewOnceUpdate === "function") {{
    bridge.onViewOnceUpdate(function () {{
      scheduleViewOnceUiRefresh();
    }});
  }}

  if (typeof bridge.onAntiDelete === "function") {{
    bridge.onAntiDelete(function (items) {{
      if (Array.isArray(items) && items.length > 0) {{
        const latest = items[items.length - 1];
        const ageSecs = Math.abs(Date.now() / 1000 - (Number(latest && latest.deleted_at) || 0));
        if (latest && ageSecs < 15) {{
          lastAntiDeleteEventAt = Date.now();
          lastAntiDeleteRecord = latest;
          // Handle optimistic unsend (React already removed the row just before the server delta arrived)
          if (tryInsertAntiDeleteAtRecentRemoval(latest)) {{
            return;
          }}
          // Otherwise wait briefly for MutationObserver to catch the row removal and preserve it in-place
          if (antiDeleteFallbackTimer) clearTimeout(antiDeleteFallbackTimer);
          antiDeleteFallbackTimer = setTimeout(function () {{
            antiDeleteFallbackTimer = null;
            renderInlineAntiDeleteMessages();
          }}, 280);
          return;
        }}
      }}
      renderInlineAntiDeleteMessages();
    }});
  }}

  function isOwnInjectedNode(node) {{
    if (!node) return false;
    if (node.nodeType === 3) {{
      const pe = node.parentElement;
      return Boolean(pe && pe.closest && pe.closest("[data-if-injected]"));
    }}
    if (node.nodeType !== 1) return false;
    if (node.hasAttribute && node.hasAttribute("data-if-injected")) return true;
    if (node.closest && node.closest("[data-if-injected]")) return true;
    const id = node.id || "";
    if (id.indexOf("if-") === 0) return true;
    const cls = typeof node.className === "string" ? node.className : "";
    return cls.indexOf("if-") === 0 || cls.indexOf(" if-") !== -1;
  }}

  let scanDebounceTimer = null;
  const observer = new MutationObserver(function (mutations) {{
    let hasExternalChange = false;
    let sawArticleMutation = false;
    for (let i = 0; i < mutations.length; i++) {{
      const mut = mutations[i];
      if (mut.type === "characterData") {{
        if (!isOwnInjectedNode(mut.target)) {{
          hasExternalChange = true;
        }}
        continue;
      }}
      const added = mut.addedNodes;
      const recentlyScrolled = Date.now() - lastDirectScrollAt < 900;
      for (let j = 0; j < added.length; j++) {{
        const aNode = added[j];
        if (!isOwnInjectedNode(aNode)) {{
          hasExternalChange = true;
          if (aNode && aNode.nodeType === 1) {{
            if (
              !sawArticleMutation &&
              (aNode.tagName === "ARTICLE" ||
                (aNode.closest && aNode.closest("article")) ||
                (aNode.querySelector && aNode.querySelector("article")))
            ) {{
              sawArticleMutation = true;
            }}
            if (cfg().anti_delete && !recentlyScrolled) {{
              const paneNow = findActiveDirectPane();
              if (paneNow && paneNow.contains(aNode)) {{
                keepPreservedAboveNewBottomRow(aNode);
                if (typeof requestAnimationFrame === "function") {{
                  requestAnimationFrame(function () {{ keepPreservedAboveNewBottomRow(aNode); }});
                }}
              }}
            }}
          }}
        }}
      }}
      // Track Direct message row removals for both optimistic and reactive in-place Anti-Delete preservation
      if (
        cfg().anti_delete &&
        !recentlyScrolled &&
        mut.removedNodes &&
        mut.removedNodes.length >= 1 &&
        mut.removedNodes.length <= 3 &&
        mut.target &&
        document.contains(mut.target)
      ) {{
        const paneNow = findActiveDirectPane();
        const inDirectPane = Boolean(paneNow && paneNow.contains(mut.target));
        let remRow = null;
        if (inDirectPane) {{
          for (let rj = 0; rj < mut.removedNodes.length; rj++) {{
            const cand = mut.removedNodes[rj];
            if (!cand || cand.nodeType !== 1 || isOwnInjectedNode(cand)) continue;
            const looksLikeMsg =
              cand.getAttribute("role") === "row" ||
              cand.getAttribute("role") === "gridcell" ||
              cand.getAttribute("role") === "listitem" ||
              Boolean(cand.querySelector && cand.querySelector('[role="row"], [role="gridcell"], div[dir="auto"], video, img'));
            if (looksLikeMsg) {{
              remRow = cand;
              break;
            }}
          }}
        }}
        if (remRow) {{
          hasExternalChange = true;
          if (lastAntiDeleteRecord && Date.now() - lastAntiDeleteEventAt < 4000) {{
            const rec = lastAntiDeleteRecord;
            const mid = String(rec.message_id || "");
            if (mid && !inPlacePreservedIds.has(mid)) {{
              if (inPlacePreservedIds.size > 1000) {{
                inPlacePreservedIds.clear();
              }}
              inPlacePreservedIds.add(mid);
              const preservedEl = buildPreservedBubbleElement(rec);
              try {{
                mut.target.insertBefore(preservedEl, mut.nextSibling || null);
                saveAntiDeleteAnchor(mid, mut.previousSibling, mut.nextSibling);
              }} catch (_) {{}}
              continue;
            }}
          }}
          recentRemovedRows.push({{
            parent: mut.target,
            nextSibling: mut.nextSibling || null,
            prevSibling: mut.previousSibling || null,
            ts: Date.now()
          }});
          if (recentRemovedRows.length > 6) recentRemovedRows.shift();
        }}
      }}
    }}
    if (sawArticleMutation) {{
      if (typeof requestAnimationFrame === "function") {{
        requestAnimationFrame(sweepSponsoredDom);
      }} else {{
        sweepSponsoredDom();
      }}
    }}
    if (!hasExternalChange) return;
    if (scanDebounceTimer) clearTimeout(scanDebounceTimer);
    const delayMs = Date.now() - lastDirectScrollAt < 900 ? 900 : 450;
    scanDebounceTimer = setTimeout(function () {{
      scanDebounceTimer = null;
      runPass();
    }}, delayMs);
  }});

  if (document.body) {{
    runPass();
    observer.observe(document.body, {{ childList: true, subtree: true }});
  }} else {{
    document.addEventListener("DOMContentLoaded", function () {{
      runPass();
      observer.observe(document.body, {{ childList: true, subtree: true }});
    }});
  }}
}})();
"###,
        fallback_cfg = fallback_cfg,
        sponsored_detection = SPONSORED_DETECTION,
        nonce_json = nonce_json,
    )
}
