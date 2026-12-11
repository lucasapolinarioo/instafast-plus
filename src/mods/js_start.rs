//! DocumentStart JavaScript engine (`UserScriptInjectionTime::Start`).
//!
//! Installs the nonce-authenticated `instafast` IPC bridge, intercepts network
//! and WebSocket calls for Ghost Story, Ghost Live, Ghost Direct (with manual
//! `window.__instafastMarkRead(threadId)`), Anti-Typing, Hide Online Status /
//! Last Activity, Anti-Delete, 2026 Slide/DGW/LightSpeed View-Once capture,
//! SSR `data-sjs` scanning, and Media Quality upload/camera hooks.

use crate::core::config::AppConfig;

pub(crate) const PRIVACY_RULES: &str = include_str!("privacy_rules.js");

fn escape_json_for_js(raw: String) -> String {
    raw.replace("</", "<\\/")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

/// Builds the DocumentStart ES2022 script for `config` and `session_nonce`.
pub fn build_js_start(config: &AppConfig, session_nonce: &str) -> String {
    let nonce_json = escape_json_for_js(
        serde_json::to_string(session_nonce).unwrap_or_else(|_| "\"\"".to_owned()),
    );
    let config_json = escape_json_for_js(
        serde_json::to_string(config).unwrap_or_else(|_| "{}".to_owned()),
    );

    format!(
        r###"// InstaFast Plus DocumentStart Engine
(function () {{
  "use strict";
  if (window.__instafastStartLoaded) return;
  Object.defineProperty(window, "__instafastStartLoaded", {{
    value: true,
    enumerable: false,
    configurable: false
  }});

  const NONCE = {nonce_json};
  const state = {{
    config: {config_json},
    pendingReadRequests: new Map(),
    pendingReadWsFrames: new Map(),
    lastBlockedReadReq: null,
    lastBlockedReadWs: null,
    activeDirectWs: null,
    allowReadReceiptsUntil: 0,
    allowReadReceiptsRemaining: 0,
    bypassReadUrls: new Set(),
    messageCache: new Map(),
    capturedDeletes: new Set(),
    capturedViewOnce: new Set(),
    unlockedChats: new Set(),
    antiDeleteItems: [],
    configListeners: new Set(),
    translationListeners: new Set(),
    chatUnlockListeners: new Set(),
    downloadStatusListeners: new Set(),
    navigateListeners: new Set(),
    antiDeleteListeners: new Set(),
    syncFollowersListeners: new Set(),
    cancelFollowersSyncListeners: new Set(),
    syncTargetFollowersListeners: new Set(),
    cancelTargetFollowersSyncListeners: new Set(),
    unfollowUsersListeners: new Set(),
    pauseAutoUnfollowListeners: new Set(),
    resumeAutoUnfollowListeners: new Set(),
    stopAutoUnfollowListeners: new Set(),
    viewOnceStatusListeners: new Set(),
    viewOnceUpdateListeners: new Set(),
    openStoriesListeners: new Set(),
    toggleIgSearchListeners: new Set(),
    toggleIgNotificationsListeners: new Set(),
    openViewerProfileListeners: new Set(),
    searchIgProfilesListeners: new Set(),
    checkBlockStatusListeners: new Set(),
    pendingViewOnceResolves: new Map(),
    viewOnceStatusByThread: new Map(),
    liveRelayTemplates: new Map(),
    relayRefreshCooldown: new Map(),
    scannedSjsScripts: typeof WeakMap === "function" ? new WeakMap() : null,
    scannedPolarisScripts: typeof WeakMap === "function" ? new WeakMap() : null,
    polarisMeta: {{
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
      unfollowBaseParams: null,
      searchDocId: "",
      searchFriendlyName: "",
      graphqlBaseParams: null
    }},
    lastUnimplementedDeltaAt: 0,
    lastOutgoingMessage: null,
    lastOutgoingMedia: null,
    lastServerMediaByThread: new Map(),
    lastDomMediaByThread: new Map(),
    stats: {{ ads_blocked: 0, trackers_blocked: 0, ghost_blocks: 0 }},
    statsTimer: null
  }};

  const mediaRegistry = new Map();
  const friendshipCache = new Map();
  const viewOnceCache = new Map();
  const viewOnceByMsgId = new Map();
  const threadAliasMap = new Map();
  const userNameMap = new Map();
  const utf8Decoder = typeof TextDecoder === "function" ? new TextDecoder("utf-8", {{ fatal: false }}) : null;

  Object.defineProperty(window, "__instafastMediaRegistry", {{
    value: mediaRegistry,
    enumerable: false,
    configurable: false
  }});
  Object.defineProperty(window, "__instafastFriendshipCache", {{
    value: friendshipCache,
    enumerable: false,
    configurable: false
  }});
  Object.defineProperty(window, "__instafastViewOnceCache", {{
    value: viewOnceCache,
    enumerable: false,
    configurable: false
  }});

  function isGenericThreadPlaceholder(id) {{
    const s = String(id || "").trim();
    return (
      !s ||
      s === "direct_unknown" ||
      s === "direct_thread" ||
      s === "active" ||
      s === "unknown" ||
      s === "0" ||
      s === "null" ||
      s === "undefined"
    );
  }}

  function linkThreadAliases(ids) {{
    if (!Array.isArray(ids) || ids.length === 0) return;
    const clean = [];
    for (let i = 0; i < ids.length; i++) {{
      const v = ids[i];
      if (v === null || v === undefined) continue;
      const s = String(v).trim();
      if (isGenericThreadPlaceholder(s) || /^mid\./i.test(s)) continue;
      if (clean.indexOf(s) === -1) clean.push(s);
    }}
    if (clean.length < 2) return;
    const merged = new Set();
    for (let i = 0; i < clean.length; i++) {{
      merged.add(clean[i]);
      const existing = threadAliasMap.get(clean[i]);
      if (existing) {{
        for (const a of existing) merged.add(a);
      }}
    }}
    for (const alias of merged) {{
      threadAliasMap.set(alias, merged);
    }}
    while (threadAliasMap.size > 320) {{
      const oldest = threadAliasMap.keys().next().value;
      if (oldest === undefined) break;
      threadAliasMap.delete(oldest);
    }}
  }}

  function getThreadAliases(threadId) {{
    const out = [];
    const tid = String(threadId || "").trim();
    if (!isGenericThreadPlaceholder(tid)) out.push(tid);
    const set = tid ? threadAliasMap.get(tid) : null;
    if (set) {{
      for (const a of set) {{
        if (out.indexOf(a) === -1) out.push(a);
      }}
    }}
    return out;
  }}

  function pickShortThreadFbid(threadId) {{
    const aliases = getThreadAliases(threadId);
    for (let i = 0; i < aliases.length; i++) {{
      const a = aliases[i];
      if (/^\d{{10,24}}$/.test(a)) return a;
    }}
    return String(threadId || "").trim();
  }}

  function rememberUser(idLike, nameLike) {{
    if (idLike === null || idLike === undefined || !nameLike) return;
    const key = String(idLike).trim();
    const name = String(nameLike).trim().replace(/^@/, "");
    if (!key || !name || key === "0") return;
    userNameMap.set(key, name);
    if (userNameMap.size > 600) {{
      const oldest = userNameMap.keys().next().value;
      if (oldest !== undefined) userNameMap.delete(oldest);
    }}
  }}

  function collectUsersFromContainer(obj) {{
    if (!obj || typeof obj !== "object") return;
    const lists = [obj.users, obj.usersWithoutViewer, obj.participants];
    for (let li = 0; li < lists.length; li++) {{
      const arr = lists[li];
      if (!Array.isArray(arr)) continue;
      for (let i = 0; i < arr.length && i < 60; i++) {{
        const u = arr[i];
        if (!u || typeof u !== "object") continue;
        const uname =
          (u.user_dict && u.user_dict.username) ||
          u.username ||
          u.name ||
          u.full_name ||
          null;
        if (!uname) continue;
        rememberUser(u.interop_messaging_user_fbid, uname);
        rememberUser(u.messaging_user_fbid, uname);
        rememberUser(u.fbid, uname);
        rememberUser(u.id, uname);
        rememberUser(u.pk, uname);
        rememberUser(u.pk_id, uname);
        rememberUser(u.igid, uname);
      }}
    }}
    if (obj.sender && typeof obj.sender === "object") {{
      const s = obj.sender;
      const uname = (s.user_dict && s.user_dict.username) || s.username || s.name || null;
      if (uname) {{
        rememberUser(obj.sender_fbid, uname);
        rememberUser(s.id, uname);
        rememberUser(s.igid, uname);
        rememberUser(s.interop_messaging_user_fbid, uname);
      }}
    }}
  }}

  function resolveSenderName(rawSender, senderObj) {{
    if (senderObj && typeof senderObj === "object") {{
      const direct =
        (senderObj.user_dict && senderObj.user_dict.username) ||
        senderObj.username ||
        senderObj.name ||
        senderObj.full_name ||
        null;
      if (direct) return String(direct).trim().replace(/^@/, "");
    }}
    if (rawSender !== null && rawSender !== undefined) {{
      const key = String(rawSender).trim();
      if (key && userNameMap.has(key)) {{
        return userNameMap.get(key);
      }}
      if (key && key !== "undefined" && key !== "null") {{
        return key.replace(/^@/, "");
      }}
    }}
    return "unknown";
  }}

  function normalizeViewMode(raw) {{
    if (raw === 0 || raw === "0") return "once";
    if (raw === 1 || raw === "1") return "replayable";
    if (raw === 2 || raw === "2") return "permanent";
    const s = String(raw || "").trim().toLowerCase();
    if (s === "replayable" || s === "allow_replay" || s === "view_twice" || s === "replayed") return "replayable";
    if (s === "permanent" || s === "keep_in_chat") return "permanent";
    return "once";
  }}

  function normalizeMediaType(raw, url) {{
    if (raw === 2 || raw === "2") return "video";
    const s = String(raw || "").trim().toLowerCase();
    if (s === "video" || s === "raven_video" || s === "ephemeral_video") return "video";
    if (s === "image" || s === "photo" || s === "raven_image" || s === "ephemeral_image" || raw === 1 || raw === "1") {{
      return "image";
    }}
    if (url && /\.(mp4|webm|m4v)(\?|$)/i.test(String(url))) return "video";
    return "image";
  }}

  function normalizeTimestampMs(raw) {{
    const n = Number(raw);
    if (!isFinite(n) || n <= 0) return Date.now();
    if (n > 1e14) return Math.floor(n / 1000);
    if (n < 1e11) return Math.floor(n * 1000);
    return Math.floor(n);
  }}

  function currentUrlThreadId() {{
    try {{
      const m = /\/direct\/t\/([^/?#]+)/i.exec((location && location.pathname) || "");
      return m && m[1] ? m[1] : null;
    }} catch (_) {{
      return null;
    }}
  }}

  function recordViewOnceItem(item) {{
    const hasMedia = Boolean(item && (item.mediaUrl || (typeof item.dashManifest === "string" && item.dashManifest.trim())));
    if (!item || (!hasMedia && !item.attachmentMissing)) return null;
    const rawTid = !isGenericThreadPlaceholder(item.threadId)
      ? String(item.threadId).trim()
      : (currentUrlThreadId() || "direct_unknown");
    const aliasInput = [rawTid];
    if (Array.isArray(item.threadAliases)) {{
      for (let i = 0; i < item.threadAliases.length; i++) aliasInput.push(item.threadAliases[i]);
    }}
    linkThreadAliases(aliasInput);
    const aliases = getThreadAliases(rawTid);
    const mid = String(item.messageId || item.itemId || ("vo_" + Date.now()));
    const tsMs = normalizeTimestampMs(item.timestampMs || item.timestamp);
    const mediaUrl = item.mediaUrl ? String(item.mediaUrl) : null;
    const fallbackUrl =
      item.fallbackUrl && String(item.fallbackUrl) !== mediaUrl
        ? String(item.fallbackUrl)
        : null;
    const dashManifest =
      typeof item.dashManifest === "string" && item.dashManifest.trim()
        ? item.dashManifest
        : null;
    const mediaType = normalizeMediaType(item.mediaType, mediaUrl || (dashManifest ? "video.mp4" : null));
    const viewMode = normalizeViewMode(item.viewMode);
    const sender = resolveSenderName(item.sender, item.senderObj);
    const attachmentMissing = Boolean(!mediaUrl && !dashManifest && item.attachmentMissing);

    let stored = viewOnceByMsgId.get(mid) || null;
    if (!stored) {{
      const bucket = viewOnceCache.get(rawTid) || [];
      for (let i = 0; i < bucket.length; i++) {{
        const x = bucket[i];
        if ((mid && x.messageId === mid) || (mediaUrl && x.mediaUrl && x.mediaUrl === mediaUrl)) {{
          stored = x;
          break;
        }}
      }}
    }}

    let changed = false;
    if (stored) {{
      if (mediaUrl && !stored.mediaUrl) {{
        stored.mediaUrl = mediaUrl;
        stored.attachmentMissing = false;
        changed = true;
      }}
      if (fallbackUrl && !stored.fallbackUrl) {{
        stored.fallbackUrl = fallbackUrl;
        changed = true;
      }}
      if (dashManifest && !stored.dashManifest) {{
        stored.dashManifest = dashManifest;
        stored.attachmentMissing = false;
        changed = true;
      }}
      if (sender && sender !== "unknown" && (stored.sender === "unknown" || /^\d+$/.test(stored.sender))) {{
        stored.sender = sender;
        changed = true;
      }}
      if (aliases.length > (stored.threadAliases ? stored.threadAliases.length : 0)) {{
        stored.threadAliases = aliases;
        changed = true;
      }}
      if (isGenericThreadPlaceholder(stored.threadId) && !isGenericThreadPlaceholder(rawTid)) {{
        stored.threadId = rawTid;
        changed = true;
      }}
    }} else {{
      stored = {{
        itemId: mid,
        messageId: mid,
        threadId: rawTid,
        threadAliases: aliases,
        sender: sender,
        mediaUrl: mediaUrl,
        fallbackUrl: fallbackUrl,
        dashManifest: dashManifest,
        mediaType: mediaType,
        viewMode: viewMode,
        timestamp: tsMs,
        timestampMs: tsMs,
        attachmentMissing: attachmentMissing,
        sentByViewer: Boolean(item.sentByViewer)
      }};
      const list = viewOnceCache.get(rawTid) || [];
      list.push(stored);
      if (list.length > 80) list.shift();
      viewOnceCache.set(rawTid, list);
      if (viewOnceCache.size > 100) {{
        const oldest = viewOnceCache.keys().next().value;
        if (oldest !== undefined) viewOnceCache.delete(oldest);
      }}
      viewOnceByMsgId.set(mid, stored);
      if (viewOnceByMsgId.size > 500) {{
        const oldestMid = viewOnceByMsgId.keys().next().value;
        if (oldestMid !== undefined) viewOnceByMsgId.delete(oldestMid);
      }}
      changed = true;
    }}

    if (changed) {{
      notify(state.viewOnceUpdateListeners, {{
        threadId: stored.threadId,
        threadAliases: getThreadAliases(stored.threadId),
        item: stored
      }});
    }}
    return stored;
  }}

  function getViewOnceForThread(threadId) {{
    const aliases = getThreadAliases(threadId);
    const tid = String(threadId || "").trim();
    if (tid && aliases.indexOf(tid) === -1) aliases.unshift(tid);
    const byKey = new Map();
    for (let i = 0; i < aliases.length; i++) {{
      const list = viewOnceCache.get(aliases[i]);
      if (!list) continue;
      for (let j = 0; j < list.length; j++) {{
        const it = list[j];
        const key = it.messageId || it.itemId || it.mediaUrl || ("idx_" + i + "_" + j);
        const prev = byKey.get(key);
        const prevReady = Boolean(prev && (prev.mediaUrl || prev.dashManifest));
        const nextReady = Boolean(it && (it.mediaUrl || it.dashManifest));
        if (!prev || (!prevReady && nextReady)) {{
          byKey.set(key, it);
        }}
      }}
    }}
    const result = Array.from(byKey.values());
    result.sort(function (a, b) {{
      return (a.timestampMs || a.timestamp || 0) - (b.timestampMs || b.timestamp || 0);
    }});
    return result;
  }}

  function getViewOnceByMessageId(messageId) {{
    if (!messageId) return null;
    return viewOnceByMsgId.get(String(messageId)) || null;
  }}

  function pickLargestCandidateUrl(candidates) {{
    if (!Array.isArray(candidates) || candidates.length === 0) return null;
    let best = null;
    let bestScore = -1;
    for (let i = 0; i < candidates.length; i++) {{
      const c = candidates[i];
      if (!c || !c.url) continue;
      const score = (Number(c.width) || 1) * (Number(c.height) || 1);
      if (score > bestScore) {{
        best = c;
        bestScore = score;
      }}
    }}
    return best && best.url ? String(best.url) : null;
  }}

  function registrySet(key, entry) {{
    if (!key) return;
    mediaRegistry.set(String(key), entry);
    if (mediaRegistry.size > 300) {{
      const oldest = mediaRegistry.keys().next().value;
      if (oldest !== undefined) mediaRegistry.delete(oldest);
    }}
  }}

  function friendshipSet(key, entry) {{
    if (!key) return;
    friendshipCache.set(String(key).toLowerCase(), entry);
    if (friendshipCache.size > 300) {{
      const oldest = friendshipCache.keys().next().value;
      if (oldest !== undefined) friendshipCache.delete(oldest);
    }}
  }}

  function cfg() {{
    return state.config || {{}};
  }}

  function hasRustHandler() {{
    try {{
      const handler =
        window.webkit &&
        window.webkit.messageHandlers &&
        window.webkit.messageHandlers.instafast;
      if (handler && typeof handler.postMessage === "function") return true;
      return Boolean(window.ipc && typeof window.ipc.postMessage === "function");
    }} catch (_) {{
      return false;
    }}
  }}

  function sendToRust(event) {{
    try {{
      const payload = JSON.stringify({{ nonce: NONCE, event }});
      const handler =
        window.webkit &&
        window.webkit.messageHandlers &&
        window.webkit.messageHandlers.instafast;
      if (handler && typeof handler.postMessage === "function") {{
        handler.postMessage(payload);
      }} else if (window.ipc && typeof window.ipc.postMessage === "function") {{
        window.ipc.postMessage("ifjs:" + payload);
      }}
    }} catch (_) {{}}
  }}

  function bumpStat(key, delta) {{
    const n = typeof delta === "number" && delta > 0 ? delta : 1;
    if (!Object.prototype.hasOwnProperty.call(state.stats, key)) return;
    state.stats[key] += n;
    if (!state.statsTimer) {{
      state.statsTimer = setTimeout(function () {{
        state.statsTimer = null;
        const p = {{
          ads_blocked: state.stats.ads_blocked,
          trackers_blocked: state.stats.trackers_blocked,
          ghost_blocks: state.stats.ghost_blocks
        }};
        if (p.ads_blocked + p.trackers_blocked + p.ghost_blocks <= 0) return;
        state.stats.ads_blocked = 0;
        state.stats.trackers_blocked = 0;
        state.stats.ghost_blocks = 0;
        sendToRust(Object.assign({{ type: "stats_increment" }}, p));
      }}, 450);
    }}
  }}

  function notify(set, payload) {{
    for (const fn of set) {{
      try {{ fn(payload); }} catch (_) {{}}
    }}
  }}

  // ── Nonce-authenticated Rust -> JS dispatch ─────────────────────────────
  Object.defineProperty(window, "__instafastDispatch", {{
    value: function (nonce, cmd) {{
      if (nonce !== NONCE || !cmd || typeof cmd !== "object") return;
      switch (cmd.type) {{
        case "update_config":
          if (cmd.config && typeof cmd.config === "object") {{
            state.config = cmd.config;
            applyMediaQualityGlobals();
            notify(state.configListeners, state.config);
          }}
          break;
        case "translation_result":
          notify(state.translationListeners, cmd);
          break;
        case "chat_unlocked":
          if (cmd.thread_id) {{
            state.unlockedChats.add(String(cmd.thread_id));
            notify(state.chatUnlockListeners, String(cmd.thread_id));
          }}
          break;
        case "download_status":
          notify(state.downloadStatusListeners, cmd);
          break;
        case "trigger_mark_read":
          if (cmd.thread_id && typeof window.__instafastMarkRead === "function") {{
            window.__instafastMarkRead(String(cmd.thread_id));
          }}
          break;
        case "navigate_tab":
          if (cmd.tab) {{
            notify(state.navigateListeners, String(cmd.tab));
            window.dispatchEvent(new CustomEvent("instafast:navigate", {{ detail: {{ tab: String(cmd.tab) }} }}));
          }}
          break;
        case "hydrate_anti_delete":
          if (Array.isArray(cmd.items)) {{
            const byId = new Map();
            for (let i = 0; i < state.antiDeleteItems.length; i++) {{
              const it = state.antiDeleteItems[i];
              if (it && it.message_id) byId.set(String(it.message_id), it);
            }}
            for (let i = 0; i < cmd.items.length; i++) {{
              const it = cmd.items[i];
              if (it && it.message_id) {{
                const mid = String(it.message_id);
                state.capturedDeletes.add(mid);
                if (!byId.has(mid)) byId.set(mid, it);
              }}
            }}
            let hydratedItems = Array.from(byId.values()).sort(function (a, b) {{
              return (Number(a.deleted_at) || 0) - (Number(b.deleted_at) || 0);
            }});
            // Keep only the newest 400 (sorted ascending by deleted_at).
            if (hydratedItems.length > 400) {{
              hydratedItems = hydratedItems.slice(-400);
            }}
            state.antiDeleteItems = hydratedItems;
            notify(state.antiDeleteListeners, state.antiDeleteItems);
          }}
          break;
        case "sync_followers_now":
          notify(state.syncFollowersListeners, {{ ts: Date.now() }});
          break;
        case "cancel_followers_sync":
          notify(state.cancelFollowersSyncListeners, {{ ts: Date.now() }});
          break;
        case "sync_target_followers":
          notify(state.syncTargetFollowersListeners, cmd);
          break;
        case "cancel_target_followers_sync":
          notify(state.cancelTargetFollowersSyncListeners, {{ ts: Date.now() }});
          break;
        case "unfollow_users":
          notify(state.unfollowUsersListeners, cmd);
          break;
        case "pause_auto_unfollow":
          notify(state.pauseAutoUnfollowListeners, {{ ts: Date.now() }});
          break;
        case "resume_auto_unfollow":
          notify(state.resumeAutoUnfollowListeners, {{ ts: Date.now() }});
          break;
        case "stop_auto_unfollow":
          notify(state.stopAutoUnfollowListeners, {{ ts: Date.now() }});
          break;
        case "view_once_resolve_result":
          if (cmd.request_id && state.pendingViewOnceResolves.has(cmd.request_id)) {{
            const pending = state.pendingViewOnceResolves.get(cmd.request_id);
            state.pendingViewOnceResolves.delete(cmd.request_id);
            clearTimeout(pending.timer);
            pending.resolve(cmd);
          }}
          break;
        case "view_once_status":
          if (cmd.thread_id) {{
            const tid = String(cmd.thread_id);
            const aliasArr = [tid].concat(
              Array.isArray(cmd.thread_aliases) ? cmd.thread_aliases.map(String) : []
            );
            linkThreadAliases(aliasArr);
            for (let i = 0; i < aliasArr.length; i++) {{
              if (!isGenericThreadPlaceholder(aliasArr[i])) {{
                state.viewOnceStatusByThread.set(aliasArr[i], cmd);
              }}
            }}
            while (state.viewOnceStatusByThread.size > 100) {{
              state.viewOnceStatusByThread.delete(state.viewOnceStatusByThread.keys().next().value);
            }}
            notify(state.viewOnceStatusListeners, cmd);
          }}
          break;
        case "open_stories":
          notify(state.openStoriesListeners, cmd);
          break;
        case "toggle_ig_search":
          notify(state.toggleIgSearchListeners, cmd);
          break;
        case "toggle_ig_notifications":
          notify(state.toggleIgNotificationsListeners, cmd);
          break;
        case "open_viewer_profile":
          notify(state.openViewerProfileListeners, cmd);
          break;
        case "search_ig_profiles":
          notify(state.searchIgProfilesListeners, cmd);
          break;
        case "check_user_block_status":
          notify(state.checkBlockStatusListeners, cmd);
          break;
      }}
    }},
    enumerable: false,
    configurable: false
  }});

  // ── Manual mark-as-read helper for Ghost Direct ─────────────────────────
  const nativeFetch = typeof window.fetch === "function" ? window.fetch.bind(window) : null;

  function cloneWsPayloadSafe(data) {{
    if (typeof data === "string") return data;
    try {{
      if (data instanceof ArrayBuffer) return data.slice(0);
      if (typeof ArrayBuffer !== "undefined" && ArrayBuffer.isView(data)) {{
        return new Uint8Array(data.buffer, data.byteOffset, data.byteLength).slice();
      }}
    }} catch (_) {{}}
    return data;
  }}

  function queueBlockedReadWs(ws, origSend, data, tid) {{
    const cloned = cloneWsPayloadSafe(data);
    const entry = {{ ws: ws, origSend: origSend, data: cloned }};
    state.lastBlockedReadWs = entry;
    const keys = new Set([tid || "active"]);
    try {{
      const pm = /^\/direct\/t\/([^/?#]+)/i.exec((typeof location !== "undefined" && location.pathname) || "");
      if (pm && pm[1]) keys.add(pm[1]);
    }} catch (_) {{}}
    for (const k of keys) {{
      const list = state.pendingReadWsFrames.get(k) || [];
      list.push(entry);
      if (list.length > 3) list.shift();
      state.pendingReadWsFrames.set(k, list);
    }}
  }}

  function markThreadRead(threadId) {{
    const tid = String(threadId || "active");
    // Open a short one-time 1.5s window for any immediate follow-up packet;
    // after 1.5s Ghost Direct automatically resumes blocking all future messages.
    state.allowReadReceiptsUntil = Date.now() + 1500;
    const keysToFlush = new Set([tid, "active"]);
    try {{
      const aliases = threadAliasMap.get(tid);
      if (aliases) {{
        for (const a of aliases) keysToFlush.add(String(a));
      }}
    }} catch (_) {{}}
    try {{
      const pm = /^\/direct\/t\/([^/?#]+)/i.exec((typeof location !== "undefined" && location.pathname) || "");
      if (pm && pm[1]) keysToFlush.add(pm[1]);
    }} catch (_) {{}}
    if (tid === "active") {{
      for (const k of state.pendingReadRequests.keys()) keysToFlush.add(k);
      for (const k of state.pendingReadWsFrames.keys()) keysToFlush.add(k);
    }}

    let lastItemId = null;
    let replayedCount = 0;
    const sentWsEntries = new Set();

    function replayWsEntry(frame) {{
      if (!frame || sentWsEntries.has(frame)) return;
      sentWsEntries.add(frame);
      try {{
        if (frame.ws && frame.ws.readyState === 1 && typeof frame.origSend === "function") {{
          frame.origSend(frame.data);
          replayedCount += 1;
        }} else if (
          state.activeDirectWs &&
          state.activeDirectWs.ws &&
          state.activeDirectWs.ws.readyState === 1 &&
          typeof state.activeDirectWs.origSend === "function"
        ) {{
          state.activeDirectWs.origSend(frame.data);
          replayedCount += 1;
        }}
      }} catch (_) {{}}
    }}

    for (const key of keysToFlush) {{
      const queued = state.pendingReadRequests.get(key) || [];
      state.pendingReadRequests.delete(key);
      for (const req of queued) {{
        if (req && req.itemId) lastItemId = req.itemId;
        if (nativeFetch && req && req.url) {{
          state.bypassReadUrls.add(req.url);
          replayedCount += 1;
          try {{
            nativeFetch(req.url, req.init || {{ method: "POST", credentials: "include" }})
              .catch(function () {{}})
              .finally(function () {{ state.bypassReadUrls.delete(req.url); }});
          }} catch (_) {{
            state.bypassReadUrls.delete(req.url);
          }}
        }}
      }}
      const queuedWs = state.pendingReadWsFrames.get(key) || [];
      state.pendingReadWsFrames.delete(key);
      for (const frame of queuedWs) {{
        replayWsEntry(frame);
      }}
    }}

    // Fallback when URL thread_v2_id differed from LightSpeed numeric thread_fbid
    if (replayedCount === 0) {{
      if (state.lastBlockedReadWs) {{
        replayWsEntry(state.lastBlockedReadWs);
      }}
      if (state.lastBlockedReadReq && nativeFetch && state.lastBlockedReadReq.url) {{
        const req = state.lastBlockedReadReq;
        state.bypassReadUrls.add(req.url);
        replayedCount += 1;
        try {{
          nativeFetch(req.url, req.init || {{ method: "POST", credentials: "include" }})
            .catch(function () {{}})
            .finally(function () {{ state.bypassReadUrls.delete(req.url); }});
        }} catch (_) {{
          state.bypassReadUrls.delete(req.url);
        }}
      }}
    }}
    state.lastBlockedReadWs = null;
    state.lastBlockedReadReq = null;

    try {{
      window.dispatchEvent(new Event("focus"));
    }} catch (_) {{}}

    sendToRust({{
      type: "manual_mark_read",
      thread_id: tid,
      item_id: lastItemId
    }});
    return true;
  }}

  Object.defineProperty(window, "__instafastMarkRead", {{
    value: markThreadRead,
    enumerable: false,
    configurable: false
  }});

  // ── Anti-Delete & Passive View-Once capture helpers ─────────────────────
  function isVideoMediaUrl(url, mimeHint) {{
    if (typeof mimeHint === "string" && /video/i.test(mimeHint)) return true;
    const u = String(url || "");
    if (!u) return false;
    return /\.mp4(\?|$|#)|\.webm(\?|$|#)|\.mov(\?|$|#)|\/o1\/v\/|\/v\/t(?:50|42)|\/v\/.*video|video-|mime_type=video|video_mp4|vts_vod|#if-video|^data:video\//i.test(u);
  }}

  function decodeXmlEntities(s) {{
    return String(s || "")
      .replace(/&amp;/g, "&")
      .replace(/&lt;/g, "<")
      .replace(/&gt;/g, ">")
      .replace(/&quot;/g, '"')
      .replace(/&#39;/g, "'")
      .trim();
  }}

  function extractDashBestStreams(mpdXml) {{
    const result = {{ videoUrl: null, audioUrl: null }};
    if (typeof mpdXml !== "string" || mpdXml.indexOf("<BaseURL") === -1) return result;
    try {{
      const setRe = /<AdaptationSet\b([^>]*)>([\s\S]*?)<\/AdaptationSet>/gi;
      let setMatch;
      let bestVideoScore = -1;
      let bestVideoNonAv1Score = -1;
      let bestVideoNonAv1Url = null;
      let bestVideoAnyUrl = null;
      let bestAudioBw = -1;

      while ((setMatch = setRe.exec(mpdXml)) !== null) {{
        const setAttrs = setMatch[1] || "";
        const setBody = setMatch[2] || "";
        const isAudio = /mimeType=["']audio\/|contentType=["']audio["']/i.test(setAttrs);
        const isVideo = /mimeType=["']video\/|contentType=["']video["']/i.test(setAttrs);

        const repRe = /<Representation\b([^>]*)>([\s\S]*?)<\/Representation>/gi;
        let repMatch;
        while ((repMatch = repRe.exec(setBody)) !== null) {{
          const repAttrs = repMatch[1] || "";
          const repBody = repMatch[2] || "";
          const baseMatch = /<BaseURL[^>]*>([^<]+)<\/BaseURL>/i.exec(repBody);
          if (!baseMatch || !baseMatch[1]) continue;
          const url = decodeXmlEntities(baseMatch[1]);
          if (!/^https?:\/\//i.test(url)) continue;

          const bw = Number((/bandwidth=["'](\d+)["']/i.exec(repAttrs) || [])[1] || 0);
          const w = Number((/width=["'](\d+)["']/i.exec(repAttrs) || [])[1] || 0);
          const h = Number((/height=["'](\d+)["']/i.exec(repAttrs) || [])[1] || 0);
          const codecs = String((/codecs=["']([^"']+)["']/i.exec(repAttrs) || [])[1] || "");
          const hasAudioCfg = /<AudioChannelConfiguration/i.test(repBody);
          const repIsAudio = isAudio || hasAudioCfg || /mimeType=["']audio\//i.test(repAttrs) || /mp4a|opus|vorbis/i.test(codecs);
          const repIsVideo = !hasAudioCfg && (isVideo || /mimeType=["']video\//i.test(repAttrs) || w > 0 || h > 0);

          if (repIsAudio && !repIsVideo) {{
            if (bw >= bestAudioBw) {{
              bestAudioBw = bw;
              result.audioUrl = url;
            }}
          }} else if (repIsVideo) {{
            const score = (w * h) * 1000000 + bw;
            const isAv1 = /av01/i.test(codecs);
            if (score > bestVideoScore) {{
              bestVideoScore = score;
              bestVideoAnyUrl = url;
            }}
            if (!isAv1 && score > bestVideoNonAv1Score) {{
              bestVideoNonAv1Score = score;
              bestVideoNonAv1Url = url;
            }}
          }}
        }}
      }}
      result.videoUrl = bestVideoNonAv1Url || bestVideoAnyUrl;
      if (!result.videoUrl) {{
        const fallback = /<BaseURL[^>]*>([^<]+)<\/BaseURL>/i.exec(mpdXml);
        if (fallback && fallback[1]) {{
          const u = decodeXmlEntities(fallback[1]);
          if (/^https?:\/\//i.test(u)) result.videoUrl = u;
        }}
      }}
    }} catch (_) {{}}
    return result;
  }}

  function appendAudioHashIfNeeded(videoUrl, audioUrl) {{
    if (!videoUrl || !audioUrl) return videoUrl;
    const base = String(videoUrl).split("#")[0];
    return base + "#if-video&if-audio=" + encodeURIComponent(String(audioUrl));
  }}

  function threadMatchesAlias(a, b) {{
    const sa = String(a || "").trim();
    const sb = String(b || "").trim();
    if (!sa || !sb || sa === "direct_unknown" || sb === "direct_unknown") return true;
    if (sa === sb) return true;
    const aliases = getThreadAliases(sa);
    return aliases.indexOf(sb) !== -1;
  }}

  function recordServerMediaForThread(tid, url, mediaType) {{
    if (!url || !/^https?:\/\//i.test(String(url))) return;
    const cleanTid = !isGenericThreadPlaceholder(tid) ? String(tid).trim() : (currentUrlThreadId() || "direct_unknown");
    const isVid = mediaType === "video" || isVideoMediaUrl(url, null);
    const prev = state.lastServerMediaByThread.get(cleanTid);
    // Do not let a JPEG thumbnail overwrite a recent real video URL within 30s
    if (!isVid && prev && prev.media_type === "video" && Date.now() - prev.ts < 30000) {{
      return;
    }}
    const entry = {{
      url: String(url),
      media_type: isVid ? "video" : (mediaType || "image"),
      ts: Date.now()
    }};
    state.lastServerMediaByThread.set(cleanTid, entry);
    const urlTid = currentUrlThreadId();
    if (urlTid && urlTid !== cleanTid && threadMatchesAlias(cleanTid, urlTid)) {{
      state.lastServerMediaByThread.set(urlTid, entry);
    }}
    if (state.lastServerMediaByThread.size > 60) {{
      const oldest = state.lastServerMediaByThread.keys().next().value;
      if (oldest !== undefined) state.lastServerMediaByThread.delete(oldest);
    }}
  }}

  function getLatestServerMediaForThread(rawTid, urlTid) {{
    const keys = [];
    if (rawTid && !isGenericThreadPlaceholder(rawTid)) {{
      getThreadAliases(rawTid).forEach(function (a) {{ keys.push(a); }});
      if (keys.indexOf(rawTid) === -1) keys.push(rawTid);
    }}
    if (urlTid && keys.indexOf(urlTid) === -1) {{
      getThreadAliases(urlTid).forEach(function (a) {{ if (keys.indexOf(a) === -1) keys.push(a); }});
      keys.push(urlTid);
    }}
    let best = null;
    const now = Date.now();
    for (let i = 0; i < keys.length; i++) {{
      const e = state.lastServerMediaByThread.get(keys[i]);
      if (!e || now - e.ts >= 180000) continue;
      if (!best || (e.media_type === "video" && best.media_type !== "video") || (e.media_type === best.media_type && e.ts > best.ts)) {{
        best = e;
      }}
    }}
    return best;
  }}

  function upsertMessageCache(ids, entry) {{
    if (!Array.isArray(ids) || ids.length === 0 || !entry) return;
    for (let i = 0; i < ids.length; i++) {{
      const k = String(ids[i] || "").trim();
      if (!k) continue;
      const existing = state.messageCache.get(k);
      if (existing) {{
        const existingIsVideo = existing.media_type === "video" || isVideoMediaUrl(existing.media_url, null);
        const nextIsVideo = entry.media_type === "video" || isVideoMediaUrl(entry.media_url, null);
        const merged = {{
          thread_id: (!isGenericThreadPlaceholder(entry.thread_id) ? entry.thread_id : existing.thread_id) || existing.thread_id,
          sender: (entry.sender && entry.sender !== "unknown") ? entry.sender : existing.sender,
          text: entry.text != null && String(entry.text).trim() !== "" ? entry.text : existing.text,
          media_url: existingIsVideo && !nextIsVideo ? existing.media_url : (entry.media_url || existing.media_url),
          media_type: existingIsVideo && !nextIsVideo ? "video" : (nextIsVideo ? "video" : (entry.media_type || existing.media_type))
        }};
        state.messageCache.set(k, merged);
      }} else {{
        state.messageCache.set(k, entry);
      }}
    }}
    while (state.messageCache.size > 1500) {{
      const oldest = state.messageCache.keys().next().value;
      if (oldest === undefined) break;
      state.messageCache.delete(oldest);
    }}
  }}

  function captureAntiDelete(threadId, messageId, sender, text, mediaUrl, mediaType) {{
    if (!cfg().anti_delete) return;
    const mid = String(messageId || ("msg_" + Date.now()));
    if (state.capturedDeletes.has(mid)) return;
    // Cap the dedupe Set: it only ever grew before.
    if (state.capturedDeletes.size > 4000) {{
      state.capturedDeletes = new Set(Array.from(state.capturedDeletes).slice(-2000));
    }}
    state.capturedDeletes.add(mid);
    const cached = state.messageCache.get(mid) || {{}};
    const urlTid = currentUrlThreadId();
    const rawTid = !isGenericThreadPlaceholder(threadId)
      ? String(threadId).trim()
      : (!isGenericThreadPlaceholder(cached.thread_id) ? String(cached.thread_id).trim() : (urlTid || "direct_unknown"));
    if (urlTid && rawTid && !isGenericThreadPlaceholder(rawTid)) {{
      linkThreadAliases([rawTid, urlTid]);
    }}
    let resolvedText = text != null && String(text).trim() !== "" ? String(text) : (cached.text || null);
    let resolvedMedia = mediaUrl != null && String(mediaUrl).trim() !== "" ? String(mediaUrl) : (cached.media_url || null);
    let resolvedMediaType = mediaType || cached.media_type || (isVideoMediaUrl(resolvedMedia, null) ? "video" : (resolvedMedia ? "image" : null));

    const recentServerMedia = getLatestServerMediaForThread(rawTid, urlTid);
    const recentOutMedia =
      state.lastOutgoingMedia &&
      Date.now() - state.lastOutgoingMedia.ts < 180000 &&
      (threadMatchesAlias(rawTid, state.lastOutgoingMedia.thread_id) || (urlTid && threadMatchesAlias(urlTid, state.lastOutgoingMedia.thread_id)))
        ? state.lastOutgoingMedia
        : null;

    // 1. If the user just sent a local video file, prefer it over a DASH-only/silent stream (keeps original HD + audio)
    const resolvedIsDashOnly = typeof resolvedMedia === "string" && /#if-audio=|dash_/i.test(resolvedMedia);
    if (recentOutMedia && recentOutMedia.media_type === "video" && (!resolvedMedia || resolvedMediaType !== "video" || resolvedIsDashOnly)) {{
      resolvedMedia = recentOutMedia.url;
      resolvedMediaType = "video";
    }}
    // 2. Otherwise prefer a real server-side video URL (works across reloads) over a thumbnail or missing media
    if (recentServerMedia && recentServerMedia.media_type === "video" && resolvedMediaType !== "video") {{
      resolvedMedia = recentServerMedia.url;
      resolvedMediaType = "video";
    }}
    // 3. Fallback to recent outgoing image if still empty
    if (recentOutMedia && !resolvedMedia) {{
      resolvedMedia = recentOutMedia.url;
      resolvedMediaType = recentOutMedia.media_type || resolvedMediaType;
    }}
    // 3. Fallback to any recent server media (photo/audio) if still empty
    if (!resolvedMedia && recentServerMedia) {{
      resolvedMedia = recentServerMedia.url;
      resolvedMediaType = recentServerMedia.media_type || resolvedMediaType;
    }}
    // 4. Last-resort fallback to DOM media snapshot
    if (!resolvedMedia) {{
      const domMedia =
        state.lastDomMediaByThread.get(rawTid) ||
        (urlTid ? state.lastDomMediaByThread.get(urlTid) : null);
      if (domMedia && Date.now() - domMedia.ts < 180000) {{
        resolvedMedia = domMedia.url;
        resolvedMediaType = domMedia.media_type || resolvedMediaType;
      }}
    }}
    if (!resolvedText && !resolvedMedia && state.lastOutgoingMessage && Date.now() - state.lastOutgoingMessage.ts < 120000) {{
      if (threadMatchesAlias(rawTid, state.lastOutgoingMessage.thread_id) || (urlTid && threadMatchesAlias(urlTid, state.lastOutgoingMessage.thread_id))) {{
        resolvedText = state.lastOutgoingMessage.text;
      }}
    }}
    if (resolvedMedia && !resolvedMediaType) {{
      resolvedMediaType = isVideoMediaUrl(resolvedMedia, null) ? "video" : "image";
    }}
    const record = {{
      type: "anti_delete_capture",
      thread_id: rawTid,
      message_id: mid,
      sender: String(sender && sender !== "unknown" ? sender : (cached.sender || "unknown")),
      text: resolvedText,
      media_url: resolvedMedia,
      media_type: resolvedMediaType,
      deleted_at: Math.floor(Date.now() / 1000)
    }};
    state.antiDeleteItems.push(record);
    // Hard cap: this array only ever grew before, and getAntiDeleteForThread()
    // filters it on every UI pass. Persistence lives in the Rust vault.
    if (state.antiDeleteItems.length > 400) {{
      state.antiDeleteItems.splice(0, state.antiDeleteItems.length - 400);
    }}
    sendToRust(record);
    notify(state.antiDeleteListeners, state.antiDeleteItems);
  }}

  function captureViewOnce(threadId, messageId, sender, mediaUrl, mediaType, extra) {{
    const opts = extra && typeof extra === "object" ? extra : {{}};
    const dash = typeof opts.dashManifest === "string" && opts.dashManifest.trim() ? opts.dashManifest : null;
    const urlStr = mediaUrl ? String(mediaUrl) : "";
    if (!urlStr && !dash) return;
    const tid = !isGenericThreadPlaceholder(threadId)
      ? String(threadId).trim()
      : (currentUrlThreadId() || "direct_unknown");
    const mid = String(messageId || urlStr || ("dash_" + Date.now()));
    if (state.capturedViewOnce.has(mid)) return;
    state.capturedViewOnce.add(mid);
    if (state.capturedViewOnce.size > 600) {{
      const oldest = state.capturedViewOnce.values().next().value;
      if (oldest !== undefined) state.capturedViewOnce.delete(oldest);
    }}
    const normType = normalizeMediaType(mediaType, urlStr || (dash ? "video.mp4" : null));
    const aliases = getThreadAliases(tid);
    sendToRust({{
      type: "anti_view_once_capture",
      thread_id: tid,
      message_id: mid,
      sender: resolveSenderName(sender, opts.senderObj),
      media_url: urlStr,
      media_type: normType,
      thread_aliases: aliases,
      fallback_url: opts.fallbackUrl ? String(opts.fallbackUrl) : null,
      dash_manifest: dash,
      view_mode: normalizeViewMode(opts.viewMode),
      timestamp_ms: normalizeTimestampMs(opts.timestampMs || opts.timestamp)
    }});
  }}

  function requestViewOnceOpen(payload) {{
    if (!payload || !payload.thread_id) return false;
    const tid = String(payload.thread_id);
    const aliases =
      Array.isArray(payload.thread_aliases) && payload.thread_aliases.length > 0
        ? payload.thread_aliases.map(String)
        : getThreadAliases(tid);
    sendToRust({{
      type: "view_once_open_request",
      thread_id: tid,
      thread_aliases: aliases,
      message_id: payload.message_id ? String(payload.message_id) : null,
      media_url: payload.media_url ? String(payload.media_url) : null,
      fallback_url: payload.fallback_url ? String(payload.fallback_url) : null,
      dash_manifest: payload.dash_manifest ? String(payload.dash_manifest) : null,
      media_type: payload.media_type ? normalizeMediaType(payload.media_type, payload.media_url) : null,
      sender: payload.sender ? String(payload.sender) : null,
      view_mode: payload.view_mode ? normalizeViewMode(payload.view_mode) : null,
      peer_hints: Array.isArray(payload.peer_hints) ? payload.peer_hints.map(String) : [],
      allow_mobile_fallback: Boolean(payload.allow_mobile_fallback),
      download_only: Boolean(payload.download_only)
    }});
    return true;
  }}

  function requestViewOnceResolve(payload) {{
    return new Promise(function (resolve) {{
      const tid = String((payload && payload.thread_id) || "");
      const reqId = "vor_" + Date.now() + "_" + Math.random().toString(36).slice(2, 8);
      const aliases =
        payload && Array.isArray(payload.thread_aliases) && payload.thread_aliases.length > 0
          ? payload.thread_aliases.map(String)
          : getThreadAliases(tid);
      if (!tid || !hasRustHandler()) {{
        resolve({{
          request_id: reqId,
          thread_id: tid,
          items: [],
          source: "unavailable",
          mobile_fallback_available: false,
          error: null
        }});
        return;
      }}
      const timer = setTimeout(function () {{
        state.pendingViewOnceResolves.delete(reqId);
        resolve({{
          request_id: reqId,
          thread_id: tid,
          items: [],
          source: "timeout",
          mobile_fallback_available: false,
          error: "timeout"
        }});
      }}, 15000);
      state.pendingViewOnceResolves.set(reqId, {{ resolve: resolve, timer: timer }});
      sendToRust({{
        type: "view_once_resolve_request",
        request_id: reqId,
        thread_id: tid,
        thread_aliases: aliases,
        peer_hints:
          payload && Array.isArray(payload.peer_hints) ? payload.peer_hints.map(String) : [],
        allow_mobile_fallback: Boolean(payload && payload.allow_mobile_fallback)
      }});
    }});
  }}

  function getViewOnceStatusForThread(threadId) {{
    const aliases = getThreadAliases(threadId);
    const tid = String(threadId || "").trim();
    if (tid && aliases.indexOf(tid) === -1) aliases.unshift(tid);
    for (let i = 0; i < aliases.length; i++) {{
      const st = state.viewOnceStatusByThread.get(aliases[i]);
      if (st) return st;
    }}
    return null;
  }}

  // ── JSON, NDJSON, Slide GraphQL, LightSpeed & DGW Binary Decoders ───────
  const DIRECT_FAST_KEYWORDS = [
    "SlideMessageRaven",
    "SlideUQPP",
    "slide_messages",
    "slide_delta_processor",
    "as_ig_direct_thread",
    "get_slide_thread",
    "get_slide_mailbox",
    "fetch__SlideThread",
    "LSInsertAttachment",
    "insertAttachment",
    "visual_media",
    "raven_media",
    "attachment_cdn_url",
    "playable_url",
    "replayable",
    "view_once",
    "view_mode",
    "expiring",
    "thread_fbid",
    "thread_v2_id",
    "thread_igid",
    "unsend",
    "delete",
    "direct"
  ];

  function hasDirectKeyword(raw) {{
    for (let i = 0; i < DIRECT_FAST_KEYWORDS.length; i++) {{
      if (raw.indexOf(DIRECT_FAST_KEYWORDS[i]) !== -1) return true;
    }}
    return false;
  }}

  function stripForLoopPrefix(text) {{
    return String(text || "").replace(/^\s*for\s*\(\s*;\s*;\s*\)\s*;\s*/, "").trim();
  }}

  function parseJsonObjectsFromRaw(raw) {{
    const out = [];
    const cleaned = stripForLoopPrefix(raw);
    if (!cleaned) return out;
    try {{
      out.push(JSON.parse(cleaned));
      return out;
    }} catch (_) {{}}

    // NDJSON (newline-delimited multiple JSON responses from Instagram GraphQL)
    const lines = cleaned.split(/\r?\n/);
    if (lines.length > 1) {{
      for (let i = 0; i < lines.length; i++) {{
        const line = stripForLoopPrefix(lines[i]);
        if (!line || (line[0] !== "{{" && line[0] !== "[")) continue;
        try {{
          out.push(JSON.parse(line));
        }} catch (_) {{}}
      }}
    }}
    return out;
  }}

  function unwrapLsVal(v) {{
    if (!Array.isArray(v)) return v;
    if (v.length === 1 && v[0] === 9) return undefined;
    if (v.length === 2 && v[0] === 19) return String(v[1]);
    return v;
  }}

  function pickFirstHttpUrl(urls, exclude) {{
    for (let i = 0; i < urls.length; i++) {{
      const u = urls[i];
      if (typeof u === "string" && /^(https?:\/\/|data:(?:image|video)\/)/i.test(u) && u !== exclude) {{
        return u;
      }}
    }}
    return null;
  }}

  function handleLsInsertAttachmentArgs(args, fallbackThread) {{
    if (!Array.isArray(args) || args.length < 36) return;
    const attType = Number(unwrapLsVal(args[34]));
    const ephState = unwrapLsVal(args[114]);
    const ephMode = unwrapLsVal(args[115]);
    const isEphemeral =
      attType === 8 ||
      attType === 9 ||
      ephMode === 0 ||
      ephMode === "0" ||
      ephMode === 1 ||
      ephMode === "1" ||
      (ephState !== undefined && ephState !== null && Number(ephState) >= 1);

    const playableUrl = unwrapLsVal(args[5]);
    const playableFallback = unwrapLsVal(args[6]);
    const dashManifest = unwrapLsVal(args[9]);
    const previewUrl = unwrapLsVal(args[10]);
    const previewFallback = unwrapLsVal(args[11]);
    const threadKey = unwrapLsVal(args[32]);
    const tsRaw = unwrapLsVal(args[36]);
    const msgId = unwrapLsVal(args[37]);
    const otid = unwrapLsVal(args[39]);

    const dashStr = typeof dashManifest === "string" && dashManifest.trim() ? dashManifest : null;
    const dashStreams = dashStr ? extractDashBestStreams(dashStr) : {{ videoUrl: null, audioUrl: null }};
    const dashVideoWithAudio = dashStreams.videoUrl
      ? appendAudioHashIfNeeded(dashStreams.videoUrl, dashStreams.audioUrl)
      : null;
    // Prefer progressive playableUrl (already has HD + muxed audio), then highest-res DASH video + audio
    const playableBest = pickFirstHttpUrl([playableUrl, playableFallback], null) || dashVideoWithAudio;
    const previewBest = pickFirstHttpUrl([previewUrl, previewFallback], null);
    const tid = String(threadKey || fallbackThread || currentUrlThreadId() || "direct_unknown");

    // Non-ephemeral Direct attachment (e.g. regular video attType=4, image attType=2, audio attType=5):
    // cache real playable video URLs for Anti-Delete so unsent videos preserve the video instead of the thumbnail.
    if (!isEphemeral) {{
      const isVid = attType === 4 || Boolean(dashStreams.videoUrl) || isVideoMediaUrl(playableBest, null);
      const bestUrl = isVid ? (playableBest || previewBest) : (previewBest || playableBest);
      if (bestUrl) {{
        const mType = isVid ? "video" : (attType === 5 ? "audio" : "image");
        const ids = [msgId, otid].filter(Boolean);
        if (ids.length > 0) {{
          upsertMessageCache(ids, {{
            thread_id: tid,
            sender: "unknown",
            text: null,
            media_url: bestUrl,
            media_type: mType
          }});
        }}
        if (isVid && playableBest) {{
          recordServerMediaForThread(tid, playableBest, "video");
        }} else if (!isVid && bestUrl) {{
          recordServerMediaForThread(tid, bestUrl, mType);
        }}
      }}
      return;
    }}

    const mediaUrl = pickFirstHttpUrl([playableUrl, playableFallback, previewUrl, previewFallback], null);
    const fallbackUrl = pickFirstHttpUrl([playableFallback, previewUrl, previewFallback], mediaUrl);
    const mid = String(msgId || otid || ("ls_vo_" + Date.now()));
    const mediaType = attType === 9 ? "video" : "image";
    const viewMode = normalizeViewMode(ephMode);
    const tsMs = normalizeTimestampMs(tsRaw);

    if (mediaUrl || dashStr) {{
      recordViewOnceItem({{
        itemId: mid,
        messageId: mid,
        threadId: tid,
        sender: "unknown",
        mediaUrl: mediaUrl,
        fallbackUrl: fallbackUrl,
        dashManifest: dashStr,
        mediaType: mediaType,
        viewMode: viewMode,
        timestampMs: tsMs
      }});
      captureViewOnce(tid, mid, "unknown", mediaUrl || "", mediaType, {{
        fallbackUrl: fallbackUrl,
        dashManifest: dashStr,
        viewMode: viewMode,
        timestampMs: tsMs
      }});
    }} else {{
      recordViewOnceItem({{
        itemId: mid,
        messageId: mid,
        threadId: tid,
        sender: "unknown",
        mediaUrl: null,
        mediaType: mediaType,
        viewMode: viewMode,
        timestampMs: tsMs,
        attachmentMissing: true
      }});
    }}
  }}

  function inspectPayloadForMessages(raw, contextThreadId) {{
    if (!raw || typeof raw !== "string" || raw.length > 6000000) return;
    if (!hasDirectKeyword(raw)) return;
    const objects = parseJsonObjectsFromRaw(raw);
    const fallback = contextThreadId || currentUrlThreadId() || "direct_thread";
    for (let i = 0; i < objects.length; i++) {{
      const budget = {{ visited: 0, maxVisited: 25000 }};
      const processedRaven = typeof WeakSet === "function" ? new WeakSet() : null;
      walkJsonForDirectEvents(objects[i], fallback, 0, budget, processedRaven);
    }}
  }}

  function handleSlideRavenMessage(node, content, fallbackThread) {{
    const isVideo = content.__typename === "SlideMessageRavenVideoContent";
    const att = content.attachment && typeof content.attachment === "object" ? content.attachment : null;
    const primaryUrl = att
      ? pickFirstHttpUrl(
          [
            att.attachment_cdn_url,
            att.attachment_cdn_fallback_url,
            att.preview_cdn_url,
            att.preview_cdn_fallback_url
          ],
          null
        )
      : null;
    const fallbackUrl = att
      ? pickFirstHttpUrl(
          [
            att.attachment_cdn_fallback_url,
            att.preview_cdn_url,
            att.preview_cdn_fallback_url
          ],
          primaryUrl
        )
      : null;
    const dashManifest =
      att && typeof att.dash_manifest === "string" && att.dash_manifest.trim()
        ? att.dash_manifest
        : null;
    const tid = String(
      (node && (node.thread_fbid || node.thread_id || node.threadId)) ||
        fallbackThread ||
        currentUrlThreadId() ||
        "direct_unknown"
    );
    const mid = String(
      (node && (node.message_id || node.id)) ||
        (att && att.attachment_fbid) ||
        ("slide_vo_" + Date.now())
    );
    const sender = resolveSenderName(
      node ? (node.sender_fbid || node.user_id || node.sender) : null,
      node ? node.sender : null
    );
    const viewMode = normalizeViewMode(content.view_mode);
    const tsMs = normalizeTimestampMs(node ? (node.timestamp_ms || node.timestamp) : Date.now());
    const mediaType = isVideo ? "video" : "image";

    if (primaryUrl || dashManifest) {{
      recordViewOnceItem({{
        itemId: mid,
        messageId: mid,
        threadId: tid,
        sender: sender,
        senderObj: node ? node.sender : null,
        mediaUrl: primaryUrl,
        fallbackUrl: fallbackUrl,
        dashManifest: dashManifest,
        mediaType: mediaType,
        viewMode: viewMode,
        timestampMs: tsMs
      }});
      captureViewOnce(tid, mid, sender, primaryUrl || "", mediaType, {{
        senderObj: node ? node.sender : null,
        fallbackUrl: fallbackUrl,
        dashManifest: dashManifest,
        viewMode: viewMode,
        timestampMs: tsMs
      }});
    }} else {{
      recordViewOnceItem({{
        itemId: mid,
        messageId: mid,
        threadId: tid,
        sender: sender,
        senderObj: node ? node.sender : null,
        mediaUrl: null,
        mediaType: mediaType,
        viewMode: viewMode,
        timestampMs: tsMs,
        attachmentMissing: true
      }});
    }}
  }}

  function walkJsonForDirectEvents(node, fallbackThread, depth, budget, processedRaven) {{
    if (!node || typeof node !== "object") return;
    if (depth > 24 || budget.visited >= budget.maxVisited) return;
    budget.visited += 1;

    if (Array.isArray(node)) {{
      // Detect LightSpeed LSInsertAttachment positional step arrays
      if (node.length >= 38 && node[0] === 5 && (node[1] === "insertAttachment" || node[1] === "LSInsertAttachment")) {{
        handleLsInsertAttachmentArgs(node.slice(2), fallbackThread);
      }} else if (node.length >= 37 && (node[0] === "insertAttachment" || node[0] === "LSInsertAttachment")) {{
        handleLsInsertAttachmentArgs(node.slice(1), fallbackThread);
      }}
      for (let i = 0; i < node.length; i++) {{
        if (budget.visited >= budget.maxVisited) break;
        walkJsonForDirectEvents(node[i], fallbackThread, depth + 1, budget, processedRaven);
      }}
      return;
    }}

    // Register thread ID aliases across Slide, direct_v2, LightSpeed, and /ajax/navigation/
    const isThreadContainer =
      Boolean(
        node.slide_messages ||
          node.thread_subtype ||
          node.as_ig_direct_thread ||
          node.users ||
          node.usersWithoutViewer ||
          node.participants
      ) &&
      !node.message_id &&
      !node.item_id &&
      !node.content &&
      !node.sender_fbid &&
      !(node.id && /^mid\./i.test(String(node.id)));

    const aliasCandidates = [];
    if (node.thread_fbid) aliasCandidates.push(node.thread_fbid);
    if (node.thread_v2_id) aliasCandidates.push(node.thread_v2_id);
    if (node.thread_id) aliasCandidates.push(node.thread_id);
    if (node.thread_igid) aliasCandidates.push(node.thread_igid);
    if (node.thread_key) aliasCandidates.push(node.thread_key);
    if (node.threadId) aliasCandidates.push(node.threadId);
    if (isThreadContainer && node.id) {{
      aliasCandidates.push(node.id);
    }}
    if (aliasCandidates.length >= 2) {{
      linkThreadAliases(aliasCandidates);
    }}

    collectUsersFromContainer(node);

    const threadId =
      node.thread_fbid ||
      node.thread_v2_id ||
      node.thread_id ||
      node.threadId ||
      (node.thread_key ? String(node.thread_key) : null) ||
      (isThreadContainer && node.id ? String(node.id) : null) ||
      fallbackThread;
    const msgId = node.message_id || node.item_id || node.id;
    const sender = resolveSenderName(
      node.sender_fbid || node.user_id || node.sender || node.username,
      node.sender
    );

    // Track SlideUQPPNotYetImplementedMutation (EU/withheld raven delta signal)
    if (node.__typename === "SlideUQPPNotYetImplementedMutation") {{
      state.lastUnimplementedDeltaAt = Date.now();
    }}

    // Cache regular messages & media (Slide + legacy) for Anti-Delete
    const slideAttList =
      (node.content && typeof node.content === "object" && Array.isArray(node.content.attachments) && node.content.attachments) ||
      (Array.isArray(node.attachments) && node.attachments) ||
      (Array.isArray(node.slide_attachments) && node.slide_attachments) ||
      null;
    const slideAtt =
      (node.content && typeof node.content === "object" && node.content.attachment && typeof node.content.attachment === "object"
        ? node.content.attachment
        : null) ||
      (slideAttList && slideAttList.length > 0 && slideAttList[0] && typeof slideAttList[0] === "object"
        ? slideAttList[0]
        : null);
    const textBody =
      typeof node.text === "string"
        ? node.text
        : (typeof node.text_body === "string"
            ? node.text_body
            : (typeof node.message_text === "string"
                ? node.message_text
                : (node.content && typeof node.content.text === "string"
                    ? node.content.text
                    : (node.content && typeof node.content.text_body === "string"
                        ? node.content.text_body
                        : (node.content && typeof node.content.body === "string" ? node.content.body : null)))));
    const directMediaNode =
      (node.media && typeof node.media === "object" && node.media) ||
      (node.content && typeof node.content === "object" && node.content.media && typeof node.content.media === "object" && node.content.media) ||
      null;
    const slideCdnUrl =
      (slideAtt && (slideAtt.attachment_cdn_url || slideAtt.attachment_cdn_fallback_url)) || null;
    const nodeDashXml =
      (slideAtt && typeof slideAtt.dash_manifest === "string" && slideAtt.dash_manifest) ||
      (directMediaNode && typeof directMediaNode.video_dash_manifest === "string" && directMediaNode.video_dash_manifest) ||
      (typeof node.video_dash_manifest === "string" && node.video_dash_manifest) ||
      (typeof node.dash_manifest === "string" && node.dash_manifest) ||
      null;
    const dashStreams = nodeDashXml ? extractDashBestStreams(nodeDashXml) : {{ videoUrl: null, audioUrl: null }};
    const dashVideoUrl = dashStreams.videoUrl
      ? appendAudioHashIfNeeded(dashStreams.videoUrl, dashStreams.audioUrl)
      : null;
    const slideLooksVideo = Boolean(
      slideAtt &&
        (slideAtt.playable_url ||
          slideAtt.playable_url_quality_hd ||
          slideAtt.video_url ||
          slideAtt.dash_manifest ||
          isVideoMediaUrl(slideCdnUrl, slideAtt.attachment_mime_type))
    );
    const directVideoUrl =
      (Array.isArray(node.video_versions) && node.video_versions.length > 0 && pickLargestCandidateUrl(node.video_versions)) ||
      (directMediaNode && Array.isArray(directMediaNode.video_versions) && directMediaNode.video_versions.length > 0 && pickLargestCandidateUrl(directMediaNode.video_versions)) ||
      (slideAtt && Array.isArray(slideAtt.video_versions) && slideAtt.video_versions.length > 0 && pickLargestCandidateUrl(slideAtt.video_versions)) ||
      (slideAtt && (slideAtt.playable_url_quality_hd || slideAtt.playable_url || slideAtt.video_url)) ||
      node.playable_url_quality_hd ||
      node.playable_url ||
      node.video_url ||
      (slideLooksVideo ? slideCdnUrl : null) ||
      dashVideoUrl ||
      null;
    const directMediaUrl =
      directVideoUrl ||
      node.media_url ||
      slideCdnUrl ||
      (slideAtt && slideAtt.preview_cdn_url) ||
      (directMediaNode && directMediaNode.image_versions2 && pickLargestCandidateUrl(directMediaNode.image_versions2.candidates)) ||
      (node.image_versions2 && pickLargestCandidateUrl(node.image_versions2.candidates)) ||
      null;
    const directMediaType =
      directVideoUrl ||
      slideLooksVideo ||
      isVideoMediaUrl(directMediaUrl, slideAtt && slideAtt.attachment_mime_type) ||
      (node.content && typeof node.content.__typename === "string" && /video/i.test(node.content.__typename)) ||
      (directMediaNode && Number(directMediaNode.media_type) === 2)
        ? "video"
        : (directMediaUrl ? "image" : null);
    const altIds = [msgId, node.offline_threading_id, node.client_context, node.otid].filter(Boolean);
    if (altIds.length > 0 && (textBody !== null || directMediaUrl)) {{
      upsertMessageCache(altIds, {{
        thread_id: String(threadId),
        sender: String(sender),
        text: textBody,
        media_url: directMediaUrl,
        media_type: directMediaType
      }});
    }}
    if (directVideoUrl) {{
      recordServerMediaForThread(threadId, directVideoUrl, "video");
    }} else if (directMediaUrl && directMediaType === "video") {{
      recordServerMediaForThread(threadId, directMediaUrl, "video");
    }}

    // 2026 Slide Raven schema on Message wrapper
    if (
      node.content &&
      typeof node.content === "object" &&
      (node.content.__typename === "SlideMessageRavenImageContent" ||
        node.content.__typename === "SlideMessageRavenVideoContent")
    ) {{
      if (processedRaven) processedRaven.add(node.content);
      handleSlideRavenMessage(node, node.content, threadId);
    }} else if (
      (node.__typename === "SlideMessageRavenImageContent" ||
        node.__typename === "SlideMessageRavenVideoContent") &&
      (!processedRaven || !processedRaven.has(node))
    ) {{
      if (processedRaven) processedRaven.add(node);
      handleSlideRavenMessage(null, node, threadId);
    }}

    // Legacy direct_v2 visual_media / raven_media schema
    const vm = node.visual_media || node.raven_media || null;
    const isLegacyEphemeral =
      Boolean(vm) ||
      node.item_type === "raven_media" ||
      node.item_type === "visual_media" ||
      node.view_mode === "once" ||
      node.view_mode === "replayable" ||
      node.is_view_once === true ||
      Boolean(node.replay_expiring_at_us);
    if (
      isLegacyEphemeral &&
      node.__typename !== "SlideMessageRavenImageContent" &&
      node.__typename !== "SlideMessageRavenVideoContent"
    ) {{
      const container = vm || node;
      const media = (container && container.media) || container || {{}};
      const videoUrl = pickLargestCandidateUrl(media.video_versions);
      const photoUrl =
        media.media_url ||
        (media.image_versions2 && pickLargestCandidateUrl(media.image_versions2.candidates)) ||
        null;
      const mediaUrl = videoUrl || photoUrl;
      const fallbackUrl = videoUrl && photoUrl ? photoUrl : null;
      const dashManifest =
        typeof media.video_dash_manifest === "string" && media.video_dash_manifest.trim()
          ? media.video_dash_manifest
          : null;
      const mediaType = videoUrl || media.media_type === 2 ? "video" : "image";
      const resolvedSender = resolveSenderName(
        node.user_id || node.sender_fbid || node.sender || node.username,
        media.user || node.sender
      );
      const itemId = String(node.message_id || node.item_id || node.id || ("vo_" + Date.now()));
      const viewMode = normalizeViewMode(container.view_mode || node.view_mode);
      const tsMs = normalizeTimestampMs(node.timestamp_ms || node.timestamp);

      if (mediaUrl || dashManifest) {{
        recordViewOnceItem({{
          itemId: itemId,
          messageId: itemId,
          threadId: String(threadId),
          sender: resolvedSender,
          mediaUrl: mediaUrl,
          fallbackUrl: fallbackUrl,
          dashManifest: dashManifest,
          mediaType: mediaType,
          viewMode: viewMode,
          timestampMs: tsMs
        }});
        captureViewOnce(threadId, itemId, resolvedSender, mediaUrl || "", mediaType, {{
          fallbackUrl: fallbackUrl,
          dashManifest: dashManifest,
          viewMode: viewMode,
          timestampMs: tsMs
        }});
      }} else {{
        recordViewOnceItem({{
          itemId: itemId,
          messageId: itemId,
          threadId: String(threadId),
          sender: resolvedSender,
          mediaUrl: null,
          mediaType: mediaType,
          viewMode: viewMode,
          timestampMs: tsMs,
          attachmentMissing: true,
          sentByViewer: Boolean(node.is_sent_by_viewer)
        }});
      }}
    }}

    // Anti-Delete detection (legacy + SlideUQPPDeleteMessage / SlideUQPPUnsendMessage)
    const op = String(node.op || node.action || node.mutation_type || "").toLowerCase();
    if (
      cfg().anti_delete &&
      (node.__typename === "SlideUQPPDeleteMessage" ||
        node.__typename === "SlideUQPPUnsendMessage" ||
        node.__typename === "SlideUQPPDeleteMessages" ||
        op.indexOf("remove") !== -1 ||
        op.indexOf("unsend") !== -1 ||
        op.indexOf("delete") !== -1 ||
        node.is_unsent === true)
    ) {{
      captureAntiDelete(threadId, msgId, sender, textBody, directMediaUrl, directMediaType);
    }}

    const keys = Object.keys(node);
    for (let i = 0; i < keys.length; i++) {{
      if (budget.visited >= budget.maxVisited) break;
      const val = node[keys[i]];
      if (val && typeof val === "object") {{
        walkJsonForDirectEvents(val, threadId, depth + 1, budget, processedRaven);
      }}
    }}
  }}

  // ── DGW Binary Frame + Minimal Proto2 Wire Decoder ──────────────────────
  function decodeUtf8(u8) {{
    if (utf8Decoder) {{
      try {{ return utf8Decoder.decode(u8); }} catch (_) {{}}
    }}
    let out = "";
    for (let i = 0; i < u8.length; i++) out += String.fromCharCode(u8[i]);
    return out;
  }}

  function decodeBase64ToBytes(b64) {{
    if (!b64 || typeof b64 !== "string") return null;
    try {{
      let norm = b64.replace(/-/g, "+").replace(/_/g, "/").replace(/\s+/g, "");
      const mod = norm.length % 4;
      if (mod === 2) norm += "==";
      else if (mod === 3) norm += "=";
      const bin = atob(norm);
      const bytes = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
      return bytes;
    }} catch (_) {{
      return null;
    }}
  }}

  function readProtoVarint(u8, pos) {{
    let val = 0;
    let mult = 1;
    let count = 0;
    while (pos < u8.length && count < 10) {{
      const b = u8[pos++];
      if (count < 7) {{
        val += (b & 0x7f) * mult;
        mult *= 128;
      }}
      count += 1;
      if ((b & 0x80) === 0) {{
        return {{ value: val, pos: pos }};
      }}
    }}
    return null;
  }}

  function skipProtoField(u8, pos, wireType) {{
    if (wireType === 0) {{
      const r = readProtoVarint(u8, pos);
      return r ? r.pos : -1;
    }}
    if (wireType === 1) return pos + 8 <= u8.length ? pos + 8 : -1;
    if (wireType === 2) {{
      const r = readProtoVarint(u8, pos);
      if (!r || r.value < 0 || r.pos + r.value > u8.length) return -1;
      return r.pos + r.value;
    }}
    if (wireType === 5) return pos + 4 <= u8.length ? pos + 4 : -1;
    return -1;
  }}

  function extractDeltaStringsFromMailboxDelta(u8) {{
    const out = [];
    let pos = 0;
    while (pos < u8.length) {{
      const tagRes = readProtoVarint(u8, pos);
      if (!tagRes) break;
      pos = tagRes.pos;
      const fieldNum = Math.floor(tagRes.value / 8);
      const wireType = tagRes.value & 7;
      if (fieldNum === 2 && wireType === 2) {{
        const lenRes = readProtoVarint(u8, pos);
        if (!lenRes || lenRes.value < 0 || lenRes.pos + lenRes.value > u8.length) break;
        const slice = u8.subarray(lenRes.pos, lenRes.pos + lenRes.value);
        out.push(decodeUtf8(slice));
        pos = lenRes.pos + lenRes.value;
      }} else {{
        pos = skipProtoField(u8, pos, wireType);
        if (pos < 0) break;
      }}
    }}
    return out;
  }}

  function extractDeltasFromOperation(u8) {{
    const out = [];
    let pos = 0;
    while (pos < u8.length) {{
      const tagRes = readProtoVarint(u8, pos);
      if (!tagRes) break;
      pos = tagRes.pos;
      const fieldNum = Math.floor(tagRes.value / 8);
      const wireType = tagRes.value & 7;
      if (fieldNum === 3 && wireType === 2) {{
        const lenRes = readProtoVarint(u8, pos);
        if (!lenRes || lenRes.value < 0 || lenRes.pos + lenRes.value > u8.length) break;
        const slice = u8.subarray(lenRes.pos, lenRes.pos + lenRes.value);
        const found = extractDeltaStringsFromMailboxDelta(slice);
        for (let i = 0; i < found.length; i++) out.push(found[i]);
        pos = lenRes.pos + lenRes.value;
      }} else {{
        pos = skipProtoField(u8, pos, wireType);
        if (pos < 0) break;
      }}
    }}
    return out;
  }}

  function extractDeltasFromLSResponse(protoBytes) {{
    const out = [];
    if (!protoBytes || protoBytes.length === 0) return out;
    let pos = 0;
    while (pos < protoBytes.length) {{
      const tagRes = readProtoVarint(protoBytes, pos);
      if (!tagRes) break;
      pos = tagRes.pos;
      const fieldNum = Math.floor(tagRes.value / 8);
      const wireType = tagRes.value & 7;
      if (fieldNum === 2 && wireType === 2) {{
        const lenRes = readProtoVarint(protoBytes, pos);
        if (!lenRes || lenRes.value < 0 || lenRes.pos + lenRes.value > protoBytes.length) break;
        const slice = protoBytes.subarray(lenRes.pos, lenRes.pos + lenRes.value);
        const found = extractDeltasFromOperation(slice);
        for (let i = 0; i < found.length; i++) out.push(found[i]);
        pos = lenRes.pos + lenRes.value;
      }} else {{
        pos = skipProtoField(protoBytes, pos, wireType);
        if (pos < 0) break;
      }}
    }}
    return out;
  }}

  function parseDgwFrameBytes(input) {{
    const u8 =
      input instanceof Uint8Array
        ? input
        : (input instanceof ArrayBuffer ? new Uint8Array(input) : null);
    const deltas = [];
    let framesCount = 0;
    if (!u8 || u8.length === 0) return {{ framesCount: 0, deltas: deltas }};

    let off = 0;
    while (off < u8.length) {{
      const ft = u8[off];
      if (ft === 13 || ft === 17) {{
        if (off + 8 > u8.length) break;
        const len = u8[off + 3] | (u8[off + 4] << 8) | (u8[off + 5] << 16);
        const hdrSize = ft === 17 ? 9 : 8;
        if (len < hdrSize - 6 || off + 6 + len > u8.length) break;
        const payload = u8.subarray(off + hdrSize, off + 6 + len);
        off += 6 + len;
        framesCount += 1;

        const text = decodeUtf8(payload).trim();
        if (text && text[0] === "{{") {{
          try {{
            const igFrame = JSON.parse(text);
            if (igFrame && typeof igFrame.payload === "string" && igFrame.payload.length > 0) {{
              const protoBytes = decodeBase64ToBytes(igFrame.payload);
              if (protoBytes) {{
                const decoded = extractDeltasFromLSResponse(protoBytes);
                for (let i = 0; i < decoded.length; i++) deltas.push(decoded[i]);
              }}
            }} else if (igFrame && (igFrame.data || igFrame.slide_delta_processor)) {{
              deltas.push(text);
            }}
          }} catch (_) {{}}
        }}
      }} else if (ft === 12 || ft === 15 || ft === 16) {{
        if (off + 6 > u8.length) break;
        const len = u8[off + 3] | (u8[off + 4] << 8) | (u8[off + 5] << 16);
        if (off + 6 + len > u8.length) break;
        off += 6 + len;
        framesCount += 1;
      }} else if (ft === 3) {{
        if (off + 4 > u8.length) break;
        const len = u8[off + 1] | (u8[off + 2] << 8) | (u8[off + 3] << 16);
        if (off + 4 + len > u8.length) break;
        off += 4 + len;
        framesCount += 1;
      }} else if (ft === 14) {{
        if (off + 3 > u8.length) break;
        off += 3;
        framesCount += 1;
      }} else if (ft === 2 || ft === 4 || ft === 9 || ft === 10) {{
        off += 1;
        framesCount += 1;
      }} else {{
        break;
      }}
    }}
    return {{ framesCount: framesCount, deltas: deltas }};
  }}

  function extractBalancedJsonSlices(text) {{
    const slices = [];
    let i = 0;
    const n = text.length;
    while (i < n && slices.length < 16) {{
      const ch = text[i];
      if (ch !== "{{" && ch !== "[") {{
        i += 1;
        continue;
      }}
      const open = ch;
      const close = ch === "{{" ? "}}" : "]";
      let depth = 0;
      let inStr = false;
      let esc = false;
      let end = -1;
      for (let j = i; j < n && j - i < 1500000; j++) {{
        const c = text[j];
        if (inStr) {{
          if (esc) esc = false;
          else if (c === "\\") esc = true;
          else if (c === '"') inStr = false;
        }} else {{
          if (c === '"') inStr = true;
          else if (c === open) depth += 1;
          else if (c === close) {{
            depth -= 1;
            if (depth === 0) {{
              end = j + 1;
              break;
            }}
          }}
        }}
      }}
      if (end > i) {{
        const candidate = text.slice(i, end);
        if (candidate.length >= 20 && hasDirectKeyword(candidate)) {{
          slices.push(candidate);
        }}
        i = end;
      }} else {{
        i += 1;
      }}
    }}
    return slices;
  }}

  function inspectBinaryWsFrame(wsUrl, u8) {{
    if (!u8 || u8.length === 0) return;
    const lowerUrl = String(wsUrl || "").toLowerCase();
    const looksDgw =
      lowerUrl.indexOf("gateway.instagram.com") !== -1 ||
      u8[0] === 13 ||
      u8[0] === 17 ||
      u8[0] === 12 ||
      u8[0] === 9 ||
      u8[0] === 10;

    if (looksDgw) {{
      const parsed = parseDgwFrameBytes(u8);
      if (parsed.deltas.length > 0) {{
        for (let i = 0; i < parsed.deltas.length; i++) {{
          inspectPayloadForMessages(parsed.deltas[i]);
        }}
        return;
      }}
    }}

    // Legacy edge-chat MQTT PUBLISH frames (UTF-8 JSON inside binary MQTT payload)
    if (lowerUrl.indexOf("edge-chat") !== -1 || lowerUrl.indexOf("chat") !== -1 || (u8[0] & 0xf0) === 0x30) {{
      const decoded = decodeUtf8(u8);
      if (decoded && hasDirectKeyword(decoded)) {{
        const slices = extractBalancedJsonSlices(decoded);
        for (let i = 0; i < slices.length; i++) {{
          inspectPayloadForMessages(slices[i]);
        }}
      }}
    }}
  }}

  // ── Live Polaris Session Metadata Capture (In-Memory Only) ──────────────
  function updateWwwClaim(claim) {{
    if (!claim || typeof claim !== "string") return;
    const trimmed = claim.trim();
    if (!trimmed) return;
    state.polarisMeta.wwwClaim = trimmed;
    try {{
      if (
        typeof sessionStorage !== "undefined" &&
        sessionStorage &&
        typeof sessionStorage.setItem === "function"
      ) {{
        sessionStorage.setItem("www-claim-v2", trimmed);
      }}
    }} catch (_) {{}}
  }}

  function extractPolarisMetaFromText(txt) {{
    if (!txt || typeof txt !== "string" || txt.length > 6000000) return;
    const m = state.polarisMeta;
    if (txt.indexOf("DTSG") !== -1 || txt.indexOf("dtsg") !== -1) {{
      const dtsgMatch =
        /"DTSGInitialData"\s*,\s*\[\s*\]\s*,\s*\{{[^}}]*?"token"\s*:\s*"([^"]+)"/.exec(txt) ||
        /"DTSGInitData"\s*,\s*\[\s*\]\s*,\s*\{{[^}}]*?"token"\s*:\s*"([^"]+)"/.exec(txt) ||
        /"dtsg"\s*:\s*\{{[^}}]*?"token"\s*:\s*"([^"]+)"/.exec(txt);
      if (dtsgMatch && dtsgMatch[1]) m.fbDtsg = dtsgMatch[1];
    }}
    if (txt.indexOf("rollout_hash") !== -1 || txt.indexOf("client_revision") !== -1) {{
      const rollMatch =
        /"rollout_hash"\s*:\s*"([^"]+)"/.exec(txt) ||
        /"client_revision"\s*:\s*(\d{{6,}})/.exec(txt);
      if (rollMatch && rollMatch[1]) m.rolloutHash = String(rollMatch[1]);
    }}
    if (txt.indexOf('"LSD"') !== -1) {{
      const lsdMatch = /"LSD"\s*,\s*\[\s*\]\s*,\s*\{{[^}}]*?"token"\s*:\s*"([^"]+)"/.exec(txt);
      if (lsdMatch && lsdMatch[1]) m.lsd = lsdMatch[1];
    }}
    if (txt.indexOf("csrf_token") !== -1) {{
      const csrfMatch = /"csrf_token"\s*:\s*"([^"]+)"/.exec(txt);
      if (csrfMatch && csrfMatch[1] && !m.csrfToken) m.csrfToken = csrfMatch[1];
    }}
    if (txt.indexOf("ASBD_ID") !== -1) {{
      const asbdMatch = /"ASBD_ID"\s*:\s*"(\d+)"/.exec(txt);
      if (asbdMatch && asbdMatch[1]) m.asbdId = asbdMatch[1];
    }}
    if (txt.indexOf("hmac.") !== -1) {{
      const claimMatch = /"(?:www_claim|claim)"\s*:\s*"(hmac\.[^"]+)"/.exec(txt);
      if (claimMatch && claimMatch[1] && (!m.wwwClaim || m.wwwClaim === "0")) {{
        m.wwwClaim = claimMatch[1];
      }}
    }}
  }}

  function refreshPolarisMetaFromDom() {{
    const m = state.polarisMeta;
    try {{
      if (typeof document !== "undefined" && document) {{
        const cookieStr = document.cookie || "";
        const cm = /(?:^|;\s*)csrftoken=([^;]*)/.exec(cookieStr);
        if (cm && cm[1]) m.csrfToken = decodeURIComponent(cm[1]);

        if (typeof document.querySelector === "function") {{
          if (!m.fbDtsg) {{
            const dtsgInput = document.querySelector('input[name="fb_dtsg"]');
            if (dtsgInput && dtsgInput.value) m.fbDtsg = String(dtsgInput.value);
          }}
          if (!m.lsd) {{
            const lsdInput = document.querySelector('input[name="lsd"]');
            if (lsdInput && lsdInput.value) m.lsd = String(lsdInput.value);
          }}
          if (!m.csrfToken) {{
            const csrfMeta = document.querySelector('meta[name="csrf-token"]');
            if (csrfMeta && typeof csrfMeta.getAttribute === "function") {{
              const cv = csrfMeta.getAttribute("content");
              if (cv) m.csrfToken = String(cv);
            }}
          }}
        }}

        if (typeof document.querySelectorAll === "function") {{
          const scripts = document.querySelectorAll('script[type="application/json"][data-sjs], script[type="application/json"]');
          for (let i = 0; i < scripts.length; i++) {{
            const el = scripts[i];
            const txt = el.textContent || "";
            if (!txt || txt.length < 20) continue;
            if (state.scannedPolarisScripts && state.scannedPolarisScripts.get(el) === txt.length) continue;
            if (state.scannedPolarisScripts) state.scannedPolarisScripts.set(el, txt.length);
            extractPolarisMetaFromText(txt);
          }}
        }}
      }}
    }} catch (_) {{}}

    try {{
      if (
        (!m.wwwClaim || m.wwwClaim === "0") &&
        typeof sessionStorage !== "undefined" &&
        sessionStorage &&
        typeof sessionStorage.getItem === "function"
      ) {{
        const sc = sessionStorage.getItem("www-claim-v2");
        if (sc) m.wwwClaim = String(sc);
      }}
    }} catch (_) {{}}
    try {{
      if (
        (!m.wwwClaim || m.wwwClaim === "0") &&
        typeof localStorage !== "undefined" &&
        localStorage &&
        typeof localStorage.getItem === "function"
      ) {{
        const lc = localStorage.getItem("www-claim-v2");
        if (lc) m.wwwClaim = String(lc);
      }}
    }} catch (_) {{}}
  }}

  function getPolarisSessionMeta() {{
    refreshPolarisMetaFromDom();
    const m = state.polarisMeta;
    return {{
      fbDtsg: m.fbDtsg || "",
      lsd: m.lsd || "",
      rolloutHash: m.rolloutHash || "",
      wwwClaim: m.wwwClaim || "",
      asbdId: m.asbdId || "359341",
      csrfToken: m.csrfToken || "",
      navChain: m.navChain || "",
      webSessionId: m.webSessionId || "",
      unfollowDocId: m.unfollowDocId || "",
      unfollowFriendlyName: m.unfollowFriendlyName || "",
      unfollowBaseParams: m.unfollowBaseParams ? Object.assign({{}}, m.unfollowBaseParams) : null,
      searchDocId: m.searchDocId || "",
      searchFriendlyName: m.searchFriendlyName || "",
      graphqlBaseParams: m.graphqlBaseParams ? Object.assign({{}}, m.graphqlBaseParams) : null
    }};
  }}

  // ── SSR <script type="application/json" data-sjs> Scanner ───────────────
  function scanSjsScripts() {{
    let scanned = 0;
    try {{
      if (typeof document === "undefined" || !document.querySelectorAll) return 0;
      const scripts = document.querySelectorAll('script[type="application/json"][data-sjs], script[type="application/json"]');
      const tid = currentUrlThreadId();
      for (let i = 0; i < scripts.length; i++) {{
        const el = scripts[i];
        const txt = el.textContent || "";
        if (!txt || txt.length < 30) continue;
        if (!state.scannedPolarisScripts || state.scannedPolarisScripts.get(el) !== txt.length) {{
          if (state.scannedPolarisScripts) state.scannedPolarisScripts.set(el, txt.length);
          extractPolarisMetaFromText(txt);
        }}
        if (state.scannedSjsScripts && state.scannedSjsScripts.get(el) === txt.length) continue;
        if (state.scannedSjsScripts) state.scannedSjsScripts.set(el, txt.length);
        if (!hasDirectKeyword(txt)) continue;
        inspectPayloadForMessages(txt, tid);
        scanned += 1;
      }}
    }} catch (_) {{}}
    return scanned;
  }}

  if (typeof document !== "undefined") {{
    if (document.readyState === "loading") {{
      document.addEventListener("DOMContentLoaded", function () {{
        setTimeout(scanSjsScripts, 0);
      }});
    }} else {{
      setTimeout(scanSjsScripts, 0);
    }}
  }}

  // ── Live Relay GraphQL Template Capture & Safe Same-Origin Replay ───────
  const SAFE_RELAY_HEADER_KEYS = [
    "content-type",
    "x-fb-friendly-name",
    "x-fb-lsd",
    "x-ig-app-id",
    "x-asbd-id",
    "x-csrftoken",
    "x-requested-with",
    "x-instagram-ajax",
    "x-ig-www-claim",
    "x-web-session-id"
  ];

  const SAFE_UNFOLLOW_BASE_PARAMS = [
    "av",
    "__user",
    "__a",
    "__req",
    "__hs",
    "dpr",
    "__ccg",
    "__rev",
    "__s",
    "__hsi",
    "__comet_req",
    "fb_api_caller_class",
    "server_timestamps"
  ];

  function readSafeHeaders(headersLike) {{
    const out = {{}};
    if (!headersLike) return out;
    try {{
      if (typeof Headers === "function") {{
        const hdrs = new Headers(headersLike);
        for (let i = 0; i < SAFE_RELAY_HEADER_KEYS.length; i++) {{
          const k = SAFE_RELAY_HEADER_KEYS[i];
          const v = hdrs.get(k);
          if (v) out[k] = v;
        }}
        return out;
      }}
    }} catch (_) {{}}
    if (typeof headersLike === "object") {{
      const keys = Object.keys(headersLike);
      for (let i = 0; i < keys.length; i++) {{
        const lower = String(keys[i]).toLowerCase();
        if (SAFE_RELAY_HEADER_KEYS.indexOf(lower) !== -1 && headersLike[keys[i]]) {{
          out[lower] = String(headersLike[keys[i]]);
        }}
      }}
    }}
    return out;
  }}

  function capturePolarisMetaFromRequest(url, init, bodyStr) {{
    const u = String(url || "").toLowerCase();
    if (u.indexOf("/api/v1/") === -1 && u.indexOf("/api/graphql") === -1 && u.indexOf("/graphql") === -1) {{
      return;
    }}
    const m = state.polarisMeta;
    try {{
      const hdrs = readSafeHeaders(init && init.headers);
      if (hdrs["x-instagram-ajax"] && hdrs["x-instagram-ajax"] !== "0") {{
        m.rolloutHash = hdrs["x-instagram-ajax"];
      }}
      if (hdrs["x-ig-www-claim"] && (hdrs["x-ig-www-claim"] !== "0" || !m.wwwClaim)) {{
        m.wwwClaim = hdrs["x-ig-www-claim"];
      }}
      if (hdrs["x-asbd-id"]) {{
        m.asbdId = hdrs["x-asbd-id"];
      }}
      if (hdrs["x-fb-lsd"]) {{
        m.lsd = hdrs["x-fb-lsd"];
      }}
      if (hdrs["x-csrftoken"]) {{
        m.csrfToken = hdrs["x-csrftoken"];
      }}
      if (hdrs["x-web-session-id"]) {{
        m.webSessionId = hdrs["x-web-session-id"];
      }}
    }} catch (_) {{}}

    if (bodyStr && typeof bodyStr === "string" && bodyStr.indexOf("=") !== -1 && bodyStr[0] !== "{{" && bodyStr[0] !== "[") {{
      try {{
        const params = new URLSearchParams(bodyStr);
        const dtsg = params.get("fb_dtsg");
        if (dtsg) m.fbDtsg = dtsg;
        const lsd = params.get("lsd");
        if (lsd) m.lsd = lsd;
        const nav = params.get("nav_chain");
        if (nav) m.navChain = nav;

        if (u.indexOf("/api/graphql") !== -1) {{
          const base = {{}};
          let baseCount = 0;
          for (let i = 0; i < SAFE_UNFOLLOW_BASE_PARAMS.length; i++) {{
            const k = SAFE_UNFOLLOW_BASE_PARAMS[i];
            const v = params.get(k);
            if (v !== null && v !== "") {{
              base[k] = v;
              baseCount += 1;
            }}
          }}
          if (baseCount > 0) {{
            m.graphqlBaseParams = base;
          }}
          const friendly = params.get("fb_api_req_friendly_name") || "";
          const docId = params.get("doc_id") || "";
          const isUnfollowMut =
            friendly === "usePolarisToggleFollowUserUnfollowMutation" ||
            friendly === "usePolarisFollowUserUnfollowMutation" ||
            friendly.indexOf("UnfollowMutation") !== -1 ||
            bodyStr.indexOf("xdt_destroy_friendship") !== -1;
          if (isUnfollowMut && docId && /^\d+$/.test(docId)) {{
            m.unfollowDocId = docId;
            m.unfollowFriendlyName = friendly || "usePolarisToggleFollowUserUnfollowMutation";
            m.unfollowBaseParams = base;
          }}
          const isSearchQuery =
            friendly.indexOf("SearchBox") !== -1 ||
            friendly.indexOf("TopSearch") !== -1 ||
            bodyStr.indexOf("web_top_search") !== -1;
          if (isSearchQuery && docId && /^\d+$/.test(docId)) {{
            m.searchDocId = docId;
            m.searchFriendlyName = friendly || "PolarisSearchBoxRefetchableQuery";
          }}
        }}
      }} catch (_) {{}}
    }}
  }}

  function decodeBytesSafe(buf, maxBytes) {{
    try {{
      let bytes = null;
      if (buf instanceof ArrayBuffer) {{
        bytes = new Uint8Array(buf, 0, Math.min(buf.byteLength, maxBytes || 65536));
      }} else if (typeof ArrayBuffer !== "undefined" && ArrayBuffer.isView(buf)) {{
        bytes = new Uint8Array(buf.buffer, buf.byteOffset, Math.min(buf.byteLength, maxBytes || 65536));
      }}
      if (!bytes || bytes.length === 0) return "";
      if (typeof TextDecoder === "function") {{
        return new TextDecoder("utf-8", {{ fatal: false }}).decode(bytes);
      }}
      let out = "";
      for (let i = 0; i < bytes.length; i++) {{
        out += String.fromCharCode(bytes[i]);
      }}
      return out;
    }} catch (_) {{
      return "";
    }}
  }}

  function bodyToStringSafe(body) {{
    if (!body) return "";
    if (typeof body === "string") return body;
    try {{
      if (typeof URLSearchParams === "function" && body instanceof URLSearchParams) {{
        return body.toString();
      }}
    }} catch (_) {{}}
    try {{
      if (typeof FormData === "function" && body instanceof FormData && typeof body.forEach === "function") {{
        const parts = [];
        body.forEach(function (val, key) {{
          if (typeof val === "string") {{
            parts.push(String(key) + "=" + val);
          }} else {{
            parts.push(String(key) + "=[binary]");
          }}
        }});
        return parts.join("&");
      }}
    }} catch (_) {{}}
    if (body instanceof ArrayBuffer || (typeof ArrayBuffer !== "undefined" && ArrayBuffer.isView(body))) {{
      return decodeBytesSafe(body, 65536);
    }}
    return "";
  }}

  function extractHeaderValue(headers, targetLower) {{
    if (!headers || !targetLower) return "";
    try {{
      if (typeof Headers === "function" && headers instanceof Headers) {{
        return String(headers.get(targetLower) || "");
      }}
      if (Array.isArray(headers)) {{
        for (let i = 0; i < headers.length; i++) {{
          if (headers[i] && String(headers[i][0] || "").toLowerCase() === targetLower) {{
            return String(headers[i][1] || "");
          }}
        }}
      }} else if (typeof headers === "object") {{
        const keys = Object.keys(headers);
        for (let i = 0; i < keys.length; i++) {{
          if (keys[i].toLowerCase() === targetLower) {{
            return String(headers[keys[i]] || "");
          }}
        }}
      }}
    }} catch (_) {{}}
    return "";
  }}

  function maybeCaptureRelayTemplate(url, init, bodyStr) {{
    if (!bodyStr || String(url || "").toLowerCase().indexOf("/api/graphql") === -1) return;
    if (
      bodyStr.indexOf("IGDThreadDetailQuery") === -1 &&
      bodyStr.indexOf("IGDMessageListOffMsysQuery") === -1
    ) {{
      return;
    }}
    try {{
      const params = new URLSearchParams(bodyStr);
      const friendly = params.get("fb_api_req_friendly_name");
      if (friendly !== "IGDThreadDetailQuery" && friendly !== "IGDMessageListOffMsysQuery") return;
      const docId = params.get("doc_id");
      if (!docId) return;

      const paramEntries = [];
      params.forEach(function (val, key) {{
        paramEntries.push([key, val]);
      }});

      const headersObj = {{}};
      if (init && init.headers) {{
        try {{
          const hdrs = new Headers(init.headers);
          for (let i = 0; i < SAFE_RELAY_HEADER_KEYS.length; i++) {{
            const k = SAFE_RELAY_HEADER_KEYS[i];
            const v = hdrs.get(k);
            if (v) headersObj[k] = v;
          }}
        }} catch (_) {{}}
      }}
      if (!headersObj["content-type"]) {{
        headersObj["content-type"] = "application/x-www-form-urlencoded";
      }}
      headersObj["x-fb-friendly-name"] = friendly;

      state.liveRelayTemplates.set(friendly, {{
        friendlyName: friendly,
        url: String(url),
        entries: paramEntries,
        headers: headersObj,
        capturedAt: Date.now()
      }});
    }} catch (_) {{}}
  }}

  async function replayLiveThreadQuery(threadId) {{
    if (!nativeFetch || !threadId) {{
      return {{ ok: false, reason: "unavailable" }};
    }}
    const tpl =
      state.liveRelayTemplates.get("IGDThreadDetailQuery") ||
      state.liveRelayTemplates.get("IGDMessageListOffMsysQuery") ||
      null;
    if (!tpl) {{
      return {{ ok: false, reason: "no_template" }};
    }}

    const targetFbid = pickShortThreadFbid(threadId);
    const now = Date.now();
    const last = state.relayRefreshCooldown.get(targetFbid) || 0;
    if (now - last < 4000) {{
      return {{ ok: false, reason: "cooldown" }};
    }}
    state.relayRefreshCooldown.set(targetFbid, now);
    while (state.relayRefreshCooldown.size > 100) {{
      state.relayRefreshCooldown.delete(state.relayRefreshCooldown.keys().next().value);
    }}

    try {{
      const form = new URLSearchParams();
      for (let i = 0; i < tpl.entries.length; i++) {{
        form.append(tpl.entries[i][0], tpl.entries[i][1]);
      }}
      let vars = {{}};
      try {{
        vars = JSON.parse(form.get("variables") || "{{}}");
      }} catch (_) {{}}
      if (tpl.friendlyName === "IGDThreadDetailQuery") {{
        vars.thread_fbid = targetFbid;
      }} else {{
        vars.id = targetFbid;
      }}
      form.set("variables", JSON.stringify(vars));

      const headers = Object.assign({{}}, tpl.headers);
      const csrfMatch = (document.cookie || "").match(/(?:^|;\s*)csrftoken=([^;]*)/);
      if (csrfMatch && csrfMatch[1]) {{
        headers["x-csrftoken"] = decodeURIComponent(csrfMatch[1]);
      }}

      const resp = await nativeFetch(tpl.url, {{
        method: "POST",
        credentials: "include",
        headers: headers,
        body: form.toString()
      }});
      if (!resp || !resp.ok) {{
        return {{ ok: false, reason: "http_" + (resp ? resp.status : 0) }};
      }}
      const txt = await resp.text();
      inspectPayloadForMessages(txt, String(threadId));
      return {{ ok: true, friendlyName: tpl.friendlyName }};
    }} catch (_) {{
      return {{ ok: false, reason: "network_error" }};
    }}
  }}

  // ── Network & Telemetry Interception ────────────────────────────────────
  function isDirectInspectableUrl(url) {{
    const u = String(url || "").toLowerCase();
    return (
      u.indexOf("/api/graphql") !== -1 ||
      u.indexOf("/graphql") !== -1 ||
      u.indexOf("/direct/t/") !== -1 ||
      u.indexOf("/direct_v2/") !== -1 ||
      u.indexOf("/direct/") !== -1 ||
      u.indexOf("direct_inbox") !== -1 ||
      u.indexOf("ephemeral") !== -1 ||
      u.indexOf("visual_media") !== -1 ||
      u.indexOf("/ajax/navigation") !== -1 ||
      u.indexOf("/ajax/route-definition") !== -1 ||
      u.indexOf("/ajax/bulk-route-definition") !== -1
    );
  }}

  function isInspectableResponseContentType(ct) {{
    const s = String(ct || "").toLowerCase();
    return (
      !s ||
      s.indexOf("json") !== -1 ||
      s.indexOf("javascript") !== -1 ||
      s.indexOf("text/plain") !== -1 ||
      s.indexOf("text/html") !== -1
    );
  }}

  function isMediaRegistryUrl(url) {{
    const u = String(url || "").toLowerCase();
    return (
      u.indexOf("/api/v1/feed/") !== -1 ||
      u.indexOf("/api/v1/clips/") !== -1 ||
      u.indexOf("/api/v1/stories/") !== -1 ||
      u.indexOf("/api/v1/media/") !== -1 ||
      u.indexOf("/graphql") !== -1
    );
  }}

  function isFriendshipShowUrl(url) {{
    const u = String(url || "").toLowerCase();
    return u.indexOf("/api/v1/friendships/") !== -1 && u.indexOf("/show") !== -1;
  }}

  function scheduleMediaRegistryInspect(url, rawText) {{
    // Story trays embed every user's full reel and can exceed 900 KB; keep the
    // cap generous so their story items still land in the media registry.
    if (!rawText || typeof rawText !== "string" || rawText.length > 3000000) return;
    if (
      rawText.indexOf("video_versions") === -1 &&
      rawText.indexOf("reels_media") === -1 &&
      rawText.indexOf("image_versions2") === -1 &&
      rawText.indexOf("followed_by") === -1
    ) {{
      return;
    }}
    setTimeout(function () {{
      try {{
        const objs = parseJsonObjectsFromRaw(rawText);
        for (let i = 0; i < objs.length; i++) {{
          const parsed = objs[i];
          if (isFriendshipShowUrl(url) && parsed && typeof parsed.followed_by === "boolean") {{
            const m = /friendships\/show\/([^/?]+)/i.exec(url || "");
            if (m && m[1]) {{
              friendshipSet(m[1], {{ followed_by: !!parsed.followed_by, following: !!parsed.following }});
            }}
            continue;
          }}
          walkJsonForMediaRegistry(parsed, "", 0);
        }}
      }} catch (_) {{}}
    }}, 0);
  }}

  function walkJsonForMediaRegistry(node, fallbackUser, depth) {{
    if (!node || typeof node !== "object" || depth > 9) return;
    if (Array.isArray(node)) {{
      for (let i = 0; i < node.length && i < 40; i++) {{
        walkJsonForMediaRegistry(node[i], fallbackUser, depth + 1);
      }}
      return;
    }}

    const userObj = node.user || node.owner || null;
    const username =
      (userObj && typeof userObj.username === "string" && userObj.username) ||
      (typeof node.username === "string" ? node.username : fallbackUser);

    if (typeof node.followed_by === "boolean" && username) {{
      friendshipSet(username, {{ followed_by: !!node.followed_by, following: !!node.following }});
    }}

    // Reel containers (tray items / reels_media) carry the last seen timestamp;
    // the viewer opens a user's reel on the oldest item newer than it.
    const seenTs = Number(node.seen);
    if (username && seenTs > 0 && Array.isArray(node.items)) {{
      registrySet(String(username).toLowerCase() + ":reel_seen", seenTs);
    }}

    const videoVersions = Array.isArray(node.video_versions) ? node.video_versions : null;
    const imageCandidates =
      node.image_versions2 && Array.isArray(node.image_versions2.candidates)
        ? node.image_versions2.candidates
        : null;

    if (videoVersions || imageCandidates) {{
      const videoUrl =
        videoVersions && videoVersions[0] && videoVersions[0].url
          ? String(videoVersions[0].url)
          : null;
      const imageUrl =
        imageCandidates && imageCandidates[0] && imageCandidates[0].url
          ? String(imageCandidates[0].url)
          : null;
      const musicInfo =
        node.clips_metadata && node.clips_metadata.music_info && node.clips_metadata.music_info.music_asset_info
          ? node.clips_metadata.music_info.music_asset_info
          : (node.story_music_stickers && node.story_music_stickers[0] && node.story_music_stickers[0].music_asset_info) || null;
      const audioUrl =
        (musicInfo && (musicInfo.progressive_download_url || musicInfo.fast_start_progressive_download_url)) || null;
      const isStory = Boolean(node.expiring_at || node.story_cta || node.is_reel_media);
      const isReel = Boolean(node.clips_metadata || node.product_type === "clips");
      const entry = {{
        videoUrl: videoUrl,
        imageUrl: imageUrl,
        audioUrl: audioUrl,
        username: username || null,
        mediaType: isStory ? (audioUrl ? "story_music" : "story") : isReel ? "reel" : (videoUrl ? "feed_video" : "feed_photo")
      }};
      // Keep the media ids on the entry: JSON-number pks lose precision above
      // 2^53, so the resolver may need to compare them leniently.
      if (node.pk !== undefined && node.pk !== null) entry.pk = String(node.pk);
      const entryIdPk = String(node.id === undefined || node.id === null ? "" : node.id).split("_")[0];
      if (/^\d{{5,}}$/.test(entryIdPk)) entry.idPk = entryIdPk;
      // taken_at orders a user's story items chronologically for the resolver.
      const entryTakenAt = Number(node.taken_at);
      if (entryTakenAt > 0) entry.takenAt = entryTakenAt;
      if (node.code) registrySet(String(node.code), entry);
      if (node.pk) registrySet(String(node.pk), entry);
      if (isStory && username) registrySet(String(username).toLowerCase() + ":story", entry);
      // Stories are keyed per media id so the resolver can pick the exact story
      // currently being viewed instead of the last item registered for the user.
      if (isStory && node.pk) registrySet("story:" + String(node.pk), entry);
      if (isStory && /^\d{{5,}}$/.test(entryIdPk)) registrySet("story:" + entryIdPk, entry);
    }}

    for (const key of Object.keys(node)) {{
      const val = node[key];
      if (val && typeof val === "object") {{
        walkJsonForMediaRegistry(val, username, depth + 1);
      }}
    }}
  }}

  function extractThreadId(url, bodyStr) {{
    const m = /threads\/([^/?]+)/i.exec(url || "");
    if (m && m[1]) return m[1];
    const dm = /\/direct\/t\/([^/?#]+)/i.exec(url || "");
    if (dm && dm[1]) return dm[1];
    const b = /thread_(?:id|fbid|key)[\\"'=:\s]+([a-zA-Z0-9_-]+)/i.exec(bodyStr || "");
    if (b && b[1]) return b[1];
    try {{
      const pm = /^\/direct\/t\/([^/?#]+)/i.exec((typeof location !== "undefined" && location.pathname) || "");
      if (pm && pm[1]) return pm[1];
    }} catch (_) {{}}
    return "active";
  }}

{privacy_rules}
  function shouldBlockRequest(url, bodyStr, friendlyName) {{
    if (state.bypassReadUrls.has(url)) return null;
    const reason = classifyHttp(cfg(), url, bodyStr, friendlyName);
    if (reason === "ghost_direct" && Date.now() < state.allowReadReceiptsUntil) return null;
    if (reason) bumpStat(reason === "ad_telemetry" ? "trackers_blocked" : "ghost_blocks", 1);
    return reason;
  }}

  function syntheticOkResponse() {{
    return new Response(
      JSON.stringify({{
        data: {{
          xdt_api__v1__stories__reel__seen: {{ status: "ok" }}
        }},
        status: "ok",
        instafast_ghost: true
      }}),
      {{
        status: 200,
        headers: {{ "Content-Type": "application/json" }}
      }}
    );
  }}

  function inspectHtmlForSjsScripts(html, contextThreadId) {{
    if (!html || typeof html !== "string" || !hasDirectKeyword(html)) return 0;
    const re = /<script\b[^>]*type=["']application\/json["'][^>]*>([\s\S]*?)<\/script>/gi;
    let m;
    let count = 0;
    while ((m = re.exec(html)) !== null) {{
      const content = m[1];
      if (content && content.length >= 30 && hasDirectKeyword(content)) {{
        inspectPayloadForMessages(content, contextThreadId);
        count += 1;
      }}
    }}
    return count;
  }}

  if (nativeFetch) {{
    window.fetch = function (input, init) {{
      const url = typeof input === "string" ? input : (input && input.url) || "";
      const bodyStr = bodyToStringSafe(init && init.body);
      const reqHeaders = (init && init.headers) || (input && input.headers) || null;
      const friendlyName = extractHeaderValue(reqHeaders, "x-fb-friendly-name");

      if (
        !bodyStr &&
        (!init || !init.body) &&
        input &&
        typeof input === "object" &&
        input.method &&
        String(input.method).toUpperCase() === "POST" &&
        typeof input.clone === "function" &&
        (cfg().ghost_story || cfg().ghost_direct || cfg().anti_typing || cfg().ghost_live)
      ) {{
        return input.clone().text().then(function (clonedBody) {{
          const r2 = shouldBlockRequest(url, clonedBody || "", friendlyName);
          if (r2) {{
            if (r2 === "ghost_direct" && cfg().manual_mark_read) {{
              const tid = extractThreadId(url, clonedBody || "");
              const reqEntry = {{ url, init: {{ method: "POST", credentials: "include", body: clonedBody }}, itemId: null }};
              state.lastBlockedReadReq = reqEntry;
              const list = state.pendingReadRequests.get(tid) || [];
              list.push(reqEntry);
              if (list.length > 3) list.shift();
              state.pendingReadRequests.set(tid, list);
            }}
            return syntheticOkResponse();
          }}
          return nativeFetch(input, init);
        }}).catch(function () {{
          return nativeFetch(input, init);
        }});
      }}

      const reason = shouldBlockRequest(url, bodyStr, friendlyName);
      if (reason) {{
        if (reason === "ghost_direct" && cfg().manual_mark_read) {{
          const tid = extractThreadId(url, bodyStr);
          const reqEntry = {{ url, init, itemId: null }};
          state.lastBlockedReadReq = reqEntry;
          const list = state.pendingReadRequests.get(tid) || [];
          list.push(reqEntry);
          if (list.length > 3) list.shift();
          state.pendingReadRequests.set(tid, list);
        }}
        return Promise.resolve(syntheticOkResponse());
      }}

      maybeCaptureRelayTemplate(url, init, bodyStr);
      capturePolarisMetaFromRequest(
        url,
        (init && init.headers) ? init : ((input && input.headers) ? {{ headers: input.headers }} : init),
        bodyStr
      );

      // Patch upload quality headers/flags when HQ upload is enabled
      let nextInit = init;
      if (
        (cfg().hq_photo_upload || cfg().hq_story_upload || cfg().hq_reels_upload) &&
        /rupload_ig(photo|video)|media\/configure/i.test(url) &&
        init &&
        init.headers
      ) {{
        try {{
          const headers = new Headers(init.headers);
          headers.set("X-Instagram-Rupload-Quality", "100");
          nextInit = Object.assign({{}}, init, {{ headers }});
        }} catch (_) {{}}
      }}

      return nativeFetch(input, nextInit).then(function (resp) {{
        try {{
          if (resp && resp.headers && typeof resp.headers.get === "function") {{
            const setClaim = resp.headers.get("x-ig-set-www-claim");
            if (setClaim) updateWwwClaim(setClaim);
          }}
        }} catch (_) {{}}
        if (resp && resp.clone) {{
          const wantDirect = isDirectInspectableUrl(url);
          const wantMedia = isMediaRegistryUrl(url) || isFriendshipShowUrl(url);
          if (wantDirect || wantMedia) {{
            const ct = (resp.headers && resp.headers.get("content-type")) || "";
            if (isInspectableResponseContentType(ct)) {{
              resp.clone().text().then(function (txt) {{
                if (wantDirect) {{
                  if (ct.toLowerCase().indexOf("text/html") !== -1 || txt.trimStart().indexOf("<") === 0) {{
                    inspectHtmlForSjsScripts(txt, extractThreadId(url, bodyStr));
                  }} else {{
                    inspectPayloadForMessages(txt);
                  }}
                }}
                if (wantMedia && ct.toLowerCase().indexOf("text/html") === -1) {{
                  scheduleMediaRegistryInspect(url, txt);
                }}
              }}).catch(function () {{}});
            }}
          }}
        }}
        return resp;
      }});
    }};
  }}

  // XMLHttpRequest interception
  if (typeof XMLHttpRequest === "function") {{
    const origOpen = XMLHttpRequest.prototype.open;
    const origSetHeader = XMLHttpRequest.prototype.setRequestHeader;
    const origSend = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.open = function (method, url) {{
      this.__ifMethod = method;
      this.__ifUrl = String(url || "");
      this.__ifHeaders = {{}};
      return origOpen.apply(this, arguments);
    }};
    if (typeof origSetHeader === "function") {{
      XMLHttpRequest.prototype.setRequestHeader = function (name, value) {{
        try {{
          const lower = String(name || "").toLowerCase();
          if (SAFE_RELAY_HEADER_KEYS.indexOf(lower) !== -1) {{
            if (!this.__ifHeaders) this.__ifHeaders = {{}};
            this.__ifHeaders[lower] = String(value || "");
          }}
        }} catch (_) {{}}
        return origSetHeader.apply(this, arguments);
      }};
    }}
    XMLHttpRequest.prototype.send = function (body) {{
      const bodyStr = bodyToStringSafe(body);
      const friendlyName = extractHeaderValue(this.__ifHeaders, "x-fb-friendly-name");
      const reason = shouldBlockRequest(this.__ifUrl, bodyStr, friendlyName);
      if (reason) {{
        if (reason === "ghost_direct" && cfg().manual_mark_read) {{
          const tid = extractThreadId(this.__ifUrl, bodyStr);
          const reqEntry = {{
            url: this.__ifUrl,
            init: {{
              method: this.__ifMethod || "POST",
              credentials: "include",
              headers: this.__ifHeaders || {{}},
              body
            }},
            itemId: null
          }};
          state.lastBlockedReadReq = reqEntry;
          const list = state.pendingReadRequests.get(tid) || [];
          list.push(reqEntry);
          if (list.length > 3) list.shift();
          state.pendingReadRequests.set(tid, list);
        }}
        Object.defineProperty(this, "readyState", {{ value: 4, configurable: true }});
        Object.defineProperty(this, "status", {{ value: 200, configurable: true }});
        Object.defineProperty(this, "responseText", {{ value: '{{"status":"ok"}}', configurable: true }});
        if (typeof this.onreadystatechange === "function") this.onreadystatechange();
        if (typeof this.onload === "function") this.onload();
        return;
      }}
      maybeCaptureRelayTemplate(this.__ifUrl, {{ headers: this.__ifHeaders || {{}} }}, bodyStr);
      capturePolarisMetaFromRequest(this.__ifUrl, {{ headers: this.__ifHeaders || {{}} }}, bodyStr);
      const lowerXhrUrl = String(this.__ifUrl || "").toLowerCase();
      const wantClaim = lowerXhrUrl.indexOf("/api/v1/") !== -1 || lowerXhrUrl.indexOf("/api/graphql") !== -1;
      const wantDirect = isDirectInspectableUrl(this.__ifUrl);
      const wantMedia = isMediaRegistryUrl(this.__ifUrl) || isFriendshipShowUrl(this.__ifUrl);
      if (wantDirect || wantMedia || wantClaim) {{
        const reqUrl = this.__ifUrl;
        this.addEventListener("load", function () {{
          if (wantClaim) {{
            try {{
              if (typeof this.getResponseHeader === "function") {{
                const setClaim = this.getResponseHeader("x-ig-set-www-claim");
                if (setClaim) updateWwwClaim(setClaim);
              }}
            }} catch (_) {{}}
          }}
          if (!wantDirect && !wantMedia) return;
          let txt = "";
          try {{
            if (!this.responseType || this.responseType === "text") {{
              txt = this.responseText || "";
            }}
          }} catch (_) {{}}
          if (!txt) return;
          if (wantDirect) {{
            if (txt.trimStart().indexOf("<") === 0) {{
              inspectHtmlForSjsScripts(txt, extractThreadId(reqUrl, bodyStr));
            }} else {{
              inspectPayloadForMessages(txt);
            }}
          }}
          if (wantMedia) {{
            scheduleMediaRegistryInspect(reqUrl, txt);
          }}
        }});
      }}
      return origSend.apply(this, arguments);
    }};
  }}

  // navigator.sendBeacon interception
  if (navigator && typeof navigator.sendBeacon === "function") {{
    const origBeacon = navigator.sendBeacon.bind(navigator);
    navigator.sendBeacon = function (url, data) {{
      const bodyStr = bodyToStringSafe(data);
      if (shouldBlockRequest(url, bodyStr, "")) {{
        return true;
      }}
      return origBeacon(url, data);
    }};
  }}

  function classifyOutgoingWsGhostReason(text) {{
    const reason = classifyWs(cfg(), text);
    if (reason === "ghost_direct" && Date.now() < state.allowReadReceiptsUntil) return null;
    return reason;
  }}

  // WebSocket interception for Direct typing / read / presence / anti-delete / DGW & MQTT binary frames
  if (typeof window.WebSocket === "function") {{
    const OrigWebSocket = window.WebSocket;
    function WrappedWebSocket(url, protocols) {{
      const ws = protocols ? new OrigWebSocket(url, protocols) : new OrigWebSocket(url);
      const wsUrl = String(url || "");
      const origSend = ws.send.bind(ws);
      if (/edge-chat\.instagram\.com|gateway\.instagram\.com/i.test(wsUrl)) {{
        state.activeDirectWs = {{ ws: ws, origSend: origSend }};
      }}
      ws.send = function (data) {{
        if (typeof Blob === "function" && data instanceof Blob && typeof data.arrayBuffer === "function") {{
          data.arrayBuffer().then(function (buf) {{
            const blobText = decodeBytesSafe(buf, 65536);
            const wsReason = classifyOutgoingWsGhostReason(blobText);
            if (wsReason) {{
              if (wsReason === "ghost_direct" && cfg().manual_mark_read) {{
                const tid = extractThreadId(wsUrl, blobText);
                queueBlockedReadWs(ws, origSend, buf, tid);
              }}
              bumpStat("ghost_blocks", 1);
              return;
            }}
            if (ws.readyState === 1) origSend(buf);
          }}).catch(function () {{
            if (ws.readyState === 1) origSend(data);
          }});
          return;
        }}
        let text = "";
        if (typeof data === "string") {{
          text = data;
        }} else if (data instanceof ArrayBuffer || (typeof ArrayBuffer !== "undefined" && ArrayBuffer.isView(data))) {{
          text = decodeBytesSafe(data, 65536);
        }}
        if (text) {{
          const wsReason = classifyOutgoingWsGhostReason(text);
          if (wsReason) {{
            if (wsReason === "ghost_direct" && cfg().manual_mark_read) {{
              const tid = extractThreadId(wsUrl, text);
              queueBlockedReadWs(ws, origSend, data, tid);
            }}
            bumpStat("ghost_blocks", 1);
            return;
          }}
        }}
        return origSend(data);
      }};
      ws.addEventListener("message", function (evt) {{
        const data = evt && evt.data;
        if (typeof data === "string") {{
          inspectPayloadForMessages(data);
        }} else if (data instanceof ArrayBuffer) {{
          inspectBinaryWsFrame(wsUrl, new Uint8Array(data));
        }} else if (typeof Blob === "function" && data instanceof Blob && typeof data.arrayBuffer === "function") {{
          data.arrayBuffer().then(function (buf) {{
            inspectBinaryWsFrame(wsUrl, new Uint8Array(buf));
          }}).catch(function () {{}});
        }}
      }});
      return ws;
    }}
    WrappedWebSocket.prototype = OrigWebSocket.prototype;
    WrappedWebSocket.CONNECTING = OrigWebSocket.CONNECTING;
    WrappedWebSocket.OPEN = OrigWebSocket.OPEN;
    WrappedWebSocket.CLOSING = OrigWebSocket.CLOSING;
    WrappedWebSocket.CLOSED = OrigWebSocket.CLOSED;
    window.WebSocket = WrappedWebSocket;
  }}

  // ── Media Quality Hooks (HQ upload, camera, auto-crop, story duration, H.264/VP9 preference) ──
  // Disable Safari's ManagedMediaSource on Linux WebKitGTK so Instagram OzPlayer uses standard
  // Chrome-style MediaSource, and steer MediaCapabilities toward smooth H.264/VP9 over slow libaom AV1.
  const AV1_CODEC_RE = /(?:^|[^a-z0-9])(?:av01|av1)(?:$|[^a-z0-9])/i;
  const H264_VP9_CODEC_RE = /(?:^|[^a-z0-9])(?:avc1|vp09|vp9|vp8|mp4a|opus)(?:$|[^a-z0-9])/i;
  try {{
    if (typeof window.ManagedMediaSource !== "undefined") {{
      Object.defineProperty(window, "ManagedMediaSource", {{
        value: undefined,
        configurable: true,
        writable: true
      }});
    }}
  }} catch (_) {{}}
  try {{
    if (navigator.mediaCapabilities && typeof navigator.mediaCapabilities.decodingInfo === "function") {{
      const origDecodingInfo = navigator.mediaCapabilities.decodingInfo.bind(navigator.mediaCapabilities);
      navigator.mediaCapabilities.decodingInfo = function (mediaConfig) {{
        const ct = mediaConfig && mediaConfig.video && typeof mediaConfig.video.contentType === "string"
          ? mediaConfig.video.contentType
          : "";
        if (ct && AV1_CODEC_RE.test(ct)) {{
          return Promise.resolve({{ supported: false, smooth: false, powerEfficient: false }});
        }}
        if (ct && H264_VP9_CODEC_RE.test(ct)) {{
          return origDecodingInfo(mediaConfig).then(function (info) {{
            return {{
              supported: info ? Boolean(info.supported) : true,
              smooth: true,
              powerEfficient: true
            }};
          }}).catch(function () {{
            return {{ supported: true, smooth: true, powerEfficient: true }};
          }});
        }}
        return origDecodingInfo(mediaConfig);
      }};
    }}
  }} catch (_) {{}}

  function getViewOnceBySender(senderHints) {{
    if (!Array.isArray(senderHints) || senderHints.length === 0) return [];
    const wanted = new Set(
      senderHints
        .map(function (s) {{ return String(s || "").trim().replace(/^@/, "").toLowerCase(); }})
        .filter(Boolean)
    );
    if (wanted.size === 0) return [];
    const out = [];
    const seen = new Set();
    viewOnceCache.forEach(function (list) {{
      if (!Array.isArray(list)) return;
      for (let i = 0; i < list.length; i++) {{
        const item = list[i];
        if (!item) continue;
        const sender = String(item.sender || "").trim().replace(/^@/, "").toLowerCase();
        if (!sender || !wanted.has(sender)) continue;
        const key = String(item.messageId || item.url || "");
        if (key && seen.has(key)) continue;
        if (key) seen.add(key);
        out.push(item);
      }}
    }});
    return out;
  }}

  function applyMediaQualityGlobals() {{
    const c = cfg();
    window.__instafastStoryMaxDurationMs = c.extend_story_duration ? 60000 : 15000;
    window.__instafastUploadFlags = {{
      hqPhoto: !!c.hq_photo_upload,
      hqStory: !!c.hq_story_upload,
      hqReels: !!c.hq_reels_upload,
      disableAutoCrop: !!c.disable_auto_crop
    }};
  }}
  applyMediaQualityGlobals();

  if (typeof HTMLCanvasElement === "function") {{
    const origToDataURL = HTMLCanvasElement.prototype.toDataURL;
    HTMLCanvasElement.prototype.toDataURL = function (type, quality) {{
      if (cfg().hq_photo_upload || cfg().hq_story_upload) {{
        return origToDataURL.call(this, type || "image/jpeg", 0.98);
      }}
      return origToDataURL.apply(this, arguments);
    }};
    const origToBlob = HTMLCanvasElement.prototype.toBlob;
    HTMLCanvasElement.prototype.toBlob = function (cb, type, quality) {{
      if (cfg().hq_photo_upload || cfg().hq_story_upload) {{
        return origToBlob.call(this, cb, type || "image/jpeg", 0.98);
      }}
      return origToBlob.apply(this, arguments);
    }};
  }}

  if (navigator.mediaDevices && typeof navigator.mediaDevices.getUserMedia === "function") {{
    const origGUM = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
    navigator.mediaDevices.getUserMedia = function (constraints) {{
      if (cfg().enhanced_camera_quality && constraints && constraints.video) {{
        const video =
          constraints.video === true
            ? {{ width: {{ ideal: 1920 }}, height: {{ ideal: 1080 }}, frameRate: {{ ideal: 60 }} }}
            : Object.assign({{ width: {{ ideal: 1920 }}, height: {{ ideal: 1080 }}, frameRate: {{ ideal: 60 }} }}, constraints.video);
        return origGUM(Object.assign({{}}, constraints, {{ video }}));
      }}
      return origGUM(constraints);
    }};
  }}

  // ── Internal bridge exposed to js_end.rs and demo_sandbox.rs ────────────
  Object.defineProperty(window, "__instafastBridge", {{
    value: {{
      getConfig: cfg,
      send: sendToRust,
      hasRustHandler: hasRustHandler,
      nativeFetch: function () {{
        return nativeFetch ? nativeFetch.apply(window, arguments) : window.fetch.apply(window, arguments);
      }},
      getPolarisSessionMeta: getPolarisSessionMeta,
      updateWwwClaim: updateWwwClaim,
      bumpStat: bumpStat,
      markRead: markThreadRead,
      captureAntiDelete: captureAntiDelete,
      captureViewOnce: captureViewOnce,
      getViewOnceForThread: getViewOnceForThread,
      getViewOnceBySender: getViewOnceBySender,
      getViewOnceByMessageId: getViewOnceByMessageId,
      getViewOnceStatusForThread: getViewOnceStatusForThread,
      recordViewOnceItem: recordViewOnceItem,
      getThreadAliases: getThreadAliases,
      linkThreadAliases: linkThreadAliases,
      scanSjsScripts: scanSjsScripts,
      inspectHtmlForSjsScripts: inspectHtmlForSjsScripts,
      inspectPayloadForMessages: inspectPayloadForMessages,
      inspectBinaryWsFrame: inspectBinaryWsFrame,
      parseDgwFrameBytes: parseDgwFrameBytes,
      replayLiveThreadQuery: replayLiveThreadQuery,
      requestViewOnceOpen: requestViewOnceOpen,
      requestViewOnceResolve: requestViewOnceResolve,
      hasRecentUnimplementedDelta: function () {{
        return Date.now() - state.lastUnimplementedDeltaAt < 30000;
      }},
      isChatUnlocked: function (tid) {{ return state.unlockedChats.has(String(tid)); }},
      recordOutgoingDraft: function (threadId, text) {{
        const clean = String(text || "").trim();
        if (!clean) return;
        state.lastOutgoingMessage = {{
          thread_id: threadId ? String(threadId) : (currentUrlThreadId() || ""),
          text: clean,
          ts: Date.now()
        }};
      }},
      recordOutgoingMedia: function (threadId, url, mediaType) {{
        if (!url) return;
        state.lastOutgoingMedia = {{
          thread_id: threadId ? String(threadId) : (currentUrlThreadId() || ""),
          url: String(url),
          media_type: mediaType || "image",
          ts: Date.now()
        }};
      }},
      recordLatestDomMedia: function (threadId, url, mediaType) {{
        if (!url) return;
        const tid = threadId ? String(threadId) : (currentUrlThreadId() || "direct_unknown");
        state.lastDomMediaByThread.set(tid, {{
          url: String(url),
          media_type: mediaType || "image",
          ts: Date.now()
        }});
        if (state.lastDomMediaByThread.size > 40) {{
          const oldest = state.lastDomMediaByThread.keys().next().value;
          if (oldest !== undefined) state.lastDomMediaByThread.delete(oldest);
        }}
      }},
      getAntiDeleteItems: function () {{ return state.antiDeleteItems.slice(); }},
      getAntiDeleteForThread: function (threadId, peerHints) {{
        const aliases = new Set(threadId ? getThreadAliases(threadId) : []);
        const urlTid = currentUrlThreadId();
        if (urlTid) {{
          getThreadAliases(urlTid).forEach(function (a) {{ aliases.add(a); }});
        }}
        const peers = new Set(
          Array.isArray(peerHints)
            ? peerHints.map(function (p) {{ return String(p || "").trim().replace(/^@/, "").toLowerCase(); }}).filter(Boolean)
            : []
        );
        const nowSecs = Math.floor(Date.now() / 1000);
        return state.antiDeleteItems.filter(function (it) {{
          if (!it) return false;
          const tid = String(it.thread_id || "").trim();
          if (tid && aliases.has(tid)) return true;
          const s = String(it.sender || "").trim().replace(/^@/, "").toLowerCase();
          if (s && s !== "unknown" && peers.has(s)) return true;
          // Recent delete with unresolved thread_id while viewing an active thread
          if ((!tid || tid === "direct_unknown") && nowSecs - (Number(it.deleted_at) || 0) <= 600) {{
            return true;
          }}
          return false;
        }});
      }},
      onConfig: function (fn) {{ state.configListeners.add(fn); }},
      onTranslation: function (fn) {{ state.translationListeners.add(fn); }},
      onChatUnlocked: function (fn) {{ state.chatUnlockListeners.add(fn); }},
      onDownloadStatus: function (fn) {{ state.downloadStatusListeners.add(fn); }},
      onNavigate: function (fn) {{ state.navigateListeners.add(fn); }},
      onAntiDelete: function (fn) {{ state.antiDeleteListeners.add(fn); }},
      onSyncFollowers: function (fn) {{ state.syncFollowersListeners.add(fn); }},
      onCancelFollowersSync: function (fn) {{ state.cancelFollowersSyncListeners.add(fn); }},
      onSyncTargetFollowers: function (fn) {{ state.syncTargetFollowersListeners.add(fn); }},
      onCancelTargetFollowersSync: function (fn) {{ state.cancelTargetFollowersSyncListeners.add(fn); }},
      onUnfollowUsers: function (fn) {{ state.unfollowUsersListeners.add(fn); }},
      onPauseAutoUnfollow: function (fn) {{ state.pauseAutoUnfollowListeners.add(fn); }},
      onResumeAutoUnfollow: function (fn) {{ state.resumeAutoUnfollowListeners.add(fn); }},
      onStopAutoUnfollow: function (fn) {{ state.stopAutoUnfollowListeners.add(fn); }},
      onViewOnceStatus: function (fn) {{ state.viewOnceStatusListeners.add(fn); }},
      onViewOnceUpdate: function (fn) {{ state.viewOnceUpdateListeners.add(fn); }},
      onOpenStories: function (fn) {{ state.openStoriesListeners.add(fn); }},
      onToggleIgSearch: function (fn) {{ state.toggleIgSearchListeners.add(fn); }},
      onToggleIgNotifications: function (fn) {{ state.toggleIgNotificationsListeners.add(fn); }},
      onOpenViewerProfile: function (fn) {{ state.openViewerProfileListeners.add(fn); }},
      onSearchIgProfiles: function (fn) {{ state.searchIgProfilesListeners.add(fn); }},
      onCheckBlockStatus: function (fn) {{ state.checkBlockStatusListeners.add(fn); }}
    }},
    enumerable: false,
    configurable: false
  }});
}})();
"###,
        nonce_json = nonce_json,
        config_json = config_json,
        privacy_rules = PRIVACY_RULES,
    )
}
