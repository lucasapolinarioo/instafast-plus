//! WebKit modification engine compiler for InstaFast Plus.
//!
//! Coordinates WebKit Content Blocker JSON generation, GTK4 + WebView theme
//! CSS, DocumentStart/DocumentEnd JavaScript engines, live Rust -> JS IPC
//! command snippets, and the offline interactive `--demo` sandbox.

pub mod content_filters;
pub mod demo_sandbox;
pub mod js_end;
pub mod js_start;
pub mod themes;

use crate::core::config::AppConfig;

/// Complete compiled modification artifact bundle ready for WebKitGTK 6.0 and GTK4.
#[derive(Debug, Clone)]
pub struct CompiledWebMods {
    pub content_filters_json: String,
    pub content_filter_rule_count: usize,
    pub gtk_css: String,
    pub web_css: String,
    pub js_start: String,
    pub js_end: String,
}

impl CompiledWebMods {
    /// Returns `true` when at least one WebKit Content Blocker rule is active.
    pub fn has_content_filters(&self) -> bool {
        self.content_filter_rule_count > 0
    }
}

/// Compiles all content filters, GTK4 CSS, WebView UserStyleSheet, and
/// DocumentStart/DocumentEnd scripts for the active configuration.
pub fn compile_all(config: &AppConfig, session_nonce: &str) -> CompiledWebMods {
    let rules = content_filters::build_rules(config);
    let content_filter_rule_count = rules.len();
    let content_filters_json =
        serde_json::to_string_pretty(&rules).unwrap_or_else(|_| "[]".to_owned());

    let gtk_css = themes::gtk_css(config);
    let web_css = themes::web_css(config);
    let js_start = js_start::build_js_start(config, session_nonce);
    let js_end = js_end::build_js_end(config, session_nonce);

    CompiledWebMods {
        content_filters_json,
        content_filter_rule_count,
        gtk_css,
        web_css,
        js_start,
        js_end,
    }
}

/// Formats an authenticated `window.__instafastDispatch(nonce, cmd)` call
/// safe to pass directly into `WebView::evaluate_javascript`.
pub fn compile_rust_command_js(nonce: &str, cmd_json: &str) -> String {
    let nonce_json = sanitize_js_json(
        serde_json::to_string(nonce).unwrap_or_else(|_| "\"\"".to_owned()),
    );
    let sanitized_cmd = sanitize_js_json(cmd_json.to_owned());
    format!(
        "(function(){{if(typeof window.__instafastDispatch===\"function\"){{window.__instafastDispatch({nonce_json},{sanitized_cmd});}}}})();"
    )
}

fn sanitize_js_json(raw: String) -> String {
    raw.replace("</", "<\\/")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::AppConfig;

    #[test]
    fn default_theme_uses_instagram_original_palette() {
        let cfg = AppConfig::default();
        let palette = themes::resolve_palette(&cfg);
        assert_eq!(palette.id, "instagram_dark");
        assert_eq!(palette.window, "#000000");
        assert_eq!(palette.surface, "#121212");
        assert_eq!(palette.border, "#262626");
        assert_eq!(palette.text, "#F5F5F5");
        assert!(palette.gradient_css.contains("#833AB4"));
        assert!(palette.gradient_css.contains("#E1306C"));
        assert!(palette.gradient_css.contains("#FCAF45"));
    }

    #[test]
    fn light_theme_uses_instagram_light_palette() {
        let cfg = AppConfig {
            theme_id: "instagram_light".to_owned(),
            ..AppConfig::default()
        };
        let palette = themes::resolve_palette(&cfg);
        assert!(!palette.is_dark);
        assert_eq!(palette.window, "#FFFFFF");
        assert_eq!(palette.surface, "#FAFAFA");
        assert_eq!(palette.border, "#DBDBDB");
        assert_eq!(palette.text, "#000000");
    }

    #[test]
    fn all_content_filter_rules_validate_for_webkit() {
        let cfg = AppConfig {
            ghost_story: true,
            ghost_live: true,
            ghost_direct: true,
            anti_typing: true,
            hide_online_status: true,
            ..AppConfig::default()
        };
        let rules = content_filters::build_rules(&cfg);
        assert!(!rules.is_empty());
        for rule in &rules {
            content_filters::validate_rule_schema(rule)
                .unwrap_or_else(|e| panic!("invalid rule {rule}: {e}"));
        }
    }

    #[test]
    fn compile_all_and_demo_sandbox_produce_valid_assets() {
        let cfg = AppConfig::default();
        let compiled = compile_all(&cfg, "test-nonce-123");
        assert!(compiled.has_content_filters());
        assert!(compiled.gtk_css.contains("#000000"));
        assert!(compiled.web_css.contains("--if-ig-gradient"));
        assert!(compiled.js_start.contains("__instafastMarkRead"));
        assert!(compiled.js_start.contains("anti_delete_capture"));
        assert!(compiled.js_start.contains("anti_view_once_capture"));
        assert!(compiled.js_start.contains("nativeFetch"));
        assert!(compiled.js_start.contains("getPolarisSessionMeta"));
        assert!(compiled.js_start.contains("updateWwwClaim"));
        assert!(compiled.js_start.contains("pause_auto_unfollow"));
        assert!(compiled.js_start.contains("resume_auto_unfollow"));
        assert!(compiled.js_end.contains("download_media"));
        assert!(compiled.js_end.contains("storyPk"));
        assert!(compiled.js_start.contains("\"story:\""));
        assert!(compiled.js_end.contains("translate_request"));
        assert!(compiled.js_end.contains("followers_sync"));
        assert!(compiled.js_end.contains("/api/v1/friendships/destroy/"));
        assert!(compiled.js_end.contains("/api/v1/friendships/show_many/"));
        assert!(compiled.js_end.contains("xdt_destroy_friendship"));
        assert!(!compiled.js_end.contains("/web/friendships/"));

        let html = demo_sandbox::build_demo_html(&cfg);
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("view-feed"));
        assert!(html.contains("view-stories"));
        assert!(html.contains("view-reels"));
        assert!(html.contains("view-direct"));
        assert!(html.contains("view-profile"));
        assert!(html.contains("data-sjs"));
        assert!(html.contains("data-if-pk=\"200001\""));
        assert!(html.contains("data-if-pk=\"200012\""));
        assert!(html.contains("data-if-demo-status=\"already_unfollowed\""));
        assert!(html.contains("data-if-demo-status=\"mutual\""));
        assert!(html.contains("SlideMessageRavenImageContent"));
        assert!(html.contains("SlideMessageRavenVideoContent"));
        assert!(html.contains("simulateDgwRavenFrame"));
        assert!(html.contains("You received a photo. Use the Instagram app to view."));
        assert!(html.contains("You received a video. Open the Instagram app to view."));
        let mut pt_cfg = cfg.clone();
        pt_cfg.language = crate::core::config::Language::PtBr;
        let pt_html = demo_sandbox::build_demo_html(&pt_cfg);
        assert!(pt_html.contains("Você recebeu uma foto. Use o app do Instagram para ver."));
        assert!(pt_html.contains("Você recebeu um vídeo. Abra no app do Instagram para ver."));
    }

    #[test]
    fn view_once_js_markers_and_no_dead_web_direct_v2() {
        let cfg = AppConfig {
            anti_delete: false,
            anti_view_once_download: false,
            ..AppConfig::default()
        };
        let compiled = compile_all(&cfg, "nonce-vo-42");

        // js_start markers (2026 Slide + DGW + LightSpeed + SSR + IPC)
        assert!(compiled.js_start.contains("SlideMessageRavenImageContent"));
        assert!(compiled.js_start.contains("SlideMessageRavenVideoContent"));
        assert!(compiled.js_start.contains("parseDgwFrameBytes"));
        assert!(compiled.js_start.contains("extractDeltasFromLSResponse"));
        assert!(compiled.js_start.contains("handleLsInsertAttachmentArgs"));
        assert!(compiled.js_start.contains("scanSjsScripts"));
        assert!(compiled.js_start.contains("replayLiveThreadQuery"));
        assert!(compiled.js_start.contains("view_once_open_request"));
        assert!(compiled.js_start.contains("view_once_resolve_request"));
        assert!(compiled.js_start.contains("view_once_resolve_result"));
        assert!(compiled.js_start.contains("view_once_status"));
        assert!(compiled.js_start.contains("threadAliasMap"));

        // js_end markers & dead web direct_v2 removal
        assert!(!compiled.js_end.contains("/api/v1/direct_v2/"));
        assert!(compiled.js_end.contains("VIEW_ONCE_STRONG_RE"));
        assert!(compiled.js_end.contains("view-once-header-pill"));
        assert!(compiled.js_end.contains("requestViewOnceOpen"));
        assert!(compiled.js_end.contains("requestViewOnceResolve"));
        // The MutationObserver intentionally omits characterData: observing text
        // mutations on document.body caused permanent runPass storms on
        // Reels/Stories/typing indicators (heap churn + main-loop stalls).
        assert!(compiled.js_end.contains("subtree: true"));
        assert!(!compiled.js_end.contains("characterData: true"));
        assert!(compiled.js_end.contains("Escape"));
    }

    #[test]
    fn node_js_syntax_and_protocol_parsers_smoke_test() {
        use std::io::Write;
        use std::process::{Command, Stdio};

        if Command::new("node")
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_err()
        {
            return;
        }

        let cfg = AppConfig {
            anti_delete: false,
            anti_view_once_download: false,
            ..AppConfig::default()
        };
        let nonce = "node-test-nonce-99";
        let compiled = compile_all(&cfg, nonce);
        let demo_html = demo_sandbox::build_demo_html(&cfg);

        let harness = r#"
const assert = require("assert");
const fs = require("fs");
const input = JSON.parse(fs.readFileSync(0, "utf8"));

// 1. Validate JS syntax for both compiled bundles
new Function(input.js_start);
new Function(input.js_end);

// 2. Execute js_start in a minimal DOM/WebKit mock with anti_delete=false & anti_view_once_download=false
const postedEvents = [];
const sjsScripts = [];
const mockWindow = {
  location: { pathname: "/direct/t/17840000000000001/", protocol: "https:" },
  webkit: {
    messageHandlers: {
      instafast: {
        postMessage(msg) { postedEvents.push(JSON.parse(msg)); }
      }
    }
  },
  fetch: async () => new Response("{}", { status: 200, headers: { "content-type": "application/json" } }),
  addEventListener() {},
  dispatchEvent() {},
  setTimeout,
  clearTimeout
};
global.window = mockWindow;
global.location = mockWindow.location;
global.document = {
  readyState: "complete",
  cookie: "csrftoken=csrf_demo_1",
  addEventListener() {},
  querySelectorAll(sel) {
    if (sel.indexOf("application/json") !== -1) return sjsScripts;
    return [];
  }
};
global.navigator = { mediaDevices: null };
global.CustomEvent = function (type, opts) { this.type = type; this.detail = opts && opts.detail; };

eval(input.js_start);

const bridge = mockWindow.__instafastBridge;
assert(bridge, "window.__instafastBridge missing");

// 3. Test DGW binary frame decoding (Ping + ExtendedDataFrame type 17 -> IGFrame -> proto2 LSResponse)
function encodeVarint(n) {
  const out = [];
  let v = n >>> 0;
  while (v >= 0x80) { out.push((v & 0x7f) | 0x80); v >>>= 7; }
  out.push(v);
  return out;
}
function wrapLenField(fieldNum, bytes) {
  const tag = encodeVarint((fieldNum << 3) | 2);
  const len = encodeVarint(bytes.length);
  const res = new Uint8Array(tag.length + len.length + bytes.length);
  res.set(tag, 0);
  res.set(len, tag.length);
  res.set(bytes, tag.length + len.length);
  return res;
}
const enc = new TextEncoder();
const dgwDelta = JSON.stringify([{
  data: {
    slide_delta_processor: [{
      __typename: "SlideUQPPNewRavenMessage",
      uq_seq_id: "12345",
      thread_fbid: "17840000000000001",
      message: {
        id: "mid.$dgw_img_1",
        message_id: "mid.$dgw_img_1",
        thread_fbid: "17840000000000001",
        sender_fbid: "9001",
        timestamp_ms: "1792053266326",
        content: {
          __typename: "SlideMessageRavenImageContent",
          view_mode: 0,
          attachment: {
            attachment_fbid: "att_dgw_1",
            attachment_cdn_url: "https://scontent.cdninstagram.com/v/dgw_img_1.jpg?oe=1",
            attachment_cdn_fallback_url: "https://scontent.cdninstagram.com/v/dgw_img_1_fb.jpg?oe=1"
          }
        }
      }
    }]
  }
}]);
const protoLs = wrapLenField(2, wrapLenField(3, wrapLenField(2, enc.encode(dgwDelta))));
const igFrameJson = enc.encode(JSON.stringify({
  request_id: 4,
  payload: Buffer.from(protoLs).toString("base64")
}));
// Prepend 1-byte Ping (9) + ExtendedDataFrame (17, header=9 bytes: 1+2+3+2+1)
const extLen = 3 + igFrameJson.length;
const packet = new Uint8Array(1 + 6 + extLen);
packet[0] = 9; // Ping
packet[1] = 17; // FrameTypeExtendedData
packet[2] = 1; packet[3] = 0; // streamId = 1
packet[4] = extLen & 0xff; packet[5] = (extLen >> 8) & 0xff; packet[6] = (extLen >> 16) & 0xff;
packet[7] = 5; packet[8] = 0x80; // ackId=5, requiresAck=1
packet[9] = 1; // contentType
packet.set(igFrameJson, 10);

const parsedDgw = bridge.parseDgwFrameBytes(packet);
assert.strictEqual(parsedDgw.framesCount, 2);
assert.strictEqual(parsedDgw.deltas.length, 1);

bridge.inspectBinaryWsFrame("wss://gateway.instagram.com/ws/lightspeed", packet);
const dgwItems = bridge.getViewOnceForThread("17840000000000001");
assert.strictEqual(dgwItems.length, 1);
assert.strictEqual(dgwItems[0].messageId, "mid.$dgw_img_1");
assert.strictEqual(dgwItems[0].mediaUrl, "https://scontent.cdninstagram.com/v/dgw_img_1.jpg?oe=1");
assert.strictEqual(dgwItems[0].mediaType, "image");
assert.strictEqual(dgwItems[0].viewMode, "once");

const capEvt = postedEvents.find(e => e.event && e.event.type === "anti_view_once_capture" && e.event.message_id === "mid.$dgw_img_1");
assert(capEvt, "Expected passive anti_view_once_capture even when anti_view_once_download=false");
assert.strictEqual(capEvt.nonce, input.nonce);
assert.strictEqual(capEvt.event.media_type, "image");
assert.strictEqual(capEvt.event.fallback_url, "https://scontent.cdninstagram.com/v/dgw_img_1_fb.jpg?oe=1");

// 4. Test Slide GraphQL with for(;;); prefix + NDJSON + thread aliases + withheld attachment + video dash
const gqlNdjson = 'for (;;);{"data":{"ok":true}}\n' + JSON.stringify({
  data: {
    get_slide_thread_nullable: {
      as_ig_direct_thread: {
        id: "17840000000000001",
        thread_fbid: "17840000000000001",
        thread_id: "340282366841710300000000000000000001",
        thread_key: "7777777777",
        users: [{ id: "9001", interop_messaging_user_fbid: "9001", username: "maria.dev" }],
        slide_messages: {
          edges: [
            {
              node: {
                id: "mid.$gql_vid_1",
                message_id: "mid.$gql_vid_1",
                thread_fbid: "17840000000000001",
                sender_fbid: "9001",
                timestamp_ms: "1792053270000",
                content: {
                  __typename: "SlideMessageRavenVideoContent",
                  view_mode: 1,
                  attachment: {
                    attachment_fbid: "att_vid_1",
                    attachment_cdn_url: "https://video.cdninstagram.com/v/clip.mp4?oe=2",
                    preview_cdn_url: "https://scontent.cdninstagram.com/v/clip_thumb.jpg?oe=2",
                    dash_manifest: "<MPD/>"
                  }
                }
              }
            },
            {
              node: {
                id: "mid.$gql_eu_null",
                message_id: "mid.$gql_eu_null",
                thread_fbid: "17840000000000001",
                sender_fbid: "9001",
                timestamp_ms: "1792053280000",
                content: {
                  __typename: "SlideMessageRavenImageContent",
                  view_mode: 0,
                  attachment: null
                }
              }
            }
          ]
        }
      }
    }
  }
});
bridge.inspectPayloadForMessages(gqlNdjson);
const byLongId = bridge.getViewOnceForThread("340282366841710300000000000000000001");
assert.strictEqual(byLongId.length, 3);
const vidItem = byLongId.find(x => x.messageId === "mid.$gql_vid_1");
assert.strictEqual(vidItem.sender, "maria.dev");
assert.strictEqual(vidItem.mediaType, "video");
assert.strictEqual(vidItem.viewMode, "replayable");
assert.strictEqual(vidItem.dashManifest, "<MPD/>");
const nullItem = byLongId.find(x => x.messageId === "mid.$gql_eu_null");
assert.strictEqual(nullItem.attachmentMissing, true);
assert.strictEqual(nullItem.mediaUrl, null);
const aliasesCheck = bridge.getThreadAliases("7777777777");
assert(aliasesCheck.includes("340282366841710300000000000000000001"));
assert(!aliasesCheck.some(a => /^mid\./i.test(a)), "mid.* must never pollute threadAliasMap: " + JSON.stringify(aliasesCheck));

// 4b. Test id-only thread container on /direct/inbox/ + DASH-only video (attachment_cdn_url: null)
mockWindow.location.pathname = "/direct/inbox/";
const idOnlyAndDash = JSON.stringify({
  data: {
    get_slide_thread_nullable: {
      as_ig_direct_thread: {
        id: "17840000000000888",
        slide_messages: {
          edges: [{
            node: {
              id: "mid.$dash_only_888",
              message_id: "mid.$dash_only_888",
              sender_fbid: "9001",
              timestamp_ms: "1792053285000",
              content: {
                __typename: "SlideMessageRavenVideoContent",
                view_mode: 0,
                attachment: {
                  attachment_fbid: "att_dash_888",
                  attachment_cdn_url: null,
                  dash_manifest: "<MPD><BaseURL>https://video.cdninstagram.com/dash_only.mp4</BaseURL></MPD>"
                }
              }
            }
          }]
        }
      }
    }
  }
});
bridge.inspectPayloadForMessages(idOnlyAndDash);
const items888 = bridge.getViewOnceForThread("17840000000000888");
assert.strictEqual(items888.length, 1, "id-only thread container must propagate thread id");
assert.strictEqual(items888[0].messageId, "mid.$dash_only_888");
assert.strictEqual(items888[0].attachmentMissing, false, "DASH-only video must not be marked attachmentMissing");
assert.strictEqual(items888[0].mediaUrl, null);
assert(items888[0].dashManifest && items888[0].dashManifest.includes("dash_only.mp4"));
const dashCap = postedEvents.find(e => e.event && e.event.type === "anti_view_once_capture" && e.event.message_id === "mid.$dash_only_888");
assert(dashCap, "DASH-only video must emit anti_view_once_capture");
assert.strictEqual(dashCap.event.media_url, "");
assert(dashCap.event.dash_manifest && dashCap.event.dash_manifest.includes("dash_only.mp4"));
assert(!bridge.getThreadAliases("17840000000000888").some(a => /^mid\./i.test(a)));
mockWindow.location.pathname = "/direct/t/17840000000000001/";

// 4c. Test XHR Relay template capture (whitelisting only SAFE_RELAY_HEADER_KEYS)
const xhrFetchCalls = [];
const origMockFetch = mockWindow.fetch;
global.XMLHttpRequest = function FakeXHR() { this._ls = {}; };
global.XMLHttpRequest.prototype.open = function () {};
global.XMLHttpRequest.prototype.setRequestHeader = function () {};
global.XMLHttpRequest.prototype.addEventListener = function (ev, fn) { (this._ls[ev] = this._ls[ev] || []).push(fn); };
global.XMLHttpRequest.prototype.send = function () {};
// Re-verify XHR capture in isolated sandbox context
const xhrPosted = [];
const xhrCapturedFetches = [];
const xhrWin = {
  location: { pathname: "/direct/t/17840000000000001/", protocol: "https:" },
  webkit: { messageHandlers: { instafast: { postMessage(m) { xhrPosted.push(JSON.parse(m)); } } } },
  fetch: async (url, init) => {
    xhrCapturedFetches.push({ url, init });
    return new Response("{}", { status: 200, headers: { "content-type": "application/json" } });
  },
  addEventListener() {},
  dispatchEvent() {},
  setTimeout,
  clearTimeout
};
{
  const prevWin = global.window;
  const prevLoc = global.location;
  global.window = xhrWin;
  global.location = xhrWin.location;
  eval(input.js_start);
  const xhr = new global.XMLHttpRequest();
  xhr.open("POST", "/api/graphql");
  xhr.setRequestHeader("X-IG-App-ID", "936619743392459");
  xhr.setRequestHeader("Authorization", "Bearer SECRET_MUST_NOT_CAPTURE");
  xhr.setRequestHeader("Cookie", "sessionid=SECRET");
  xhr.send(new URLSearchParams({
    fb_api_req_friendly_name: "IGDThreadDetailQuery",
    doc_id: "37117700834487428",
    variables: JSON.stringify({ thread_fbid: "17840000000000001" })
  }).toString());
  const xhrReplayPromise = xhrWin.__instafastBridge.replayLiveThreadQuery("17840000000000001").then(res => {
    assert.strictEqual(res.ok, true, "XHR-captured Relay template must replay");
    assert.strictEqual(xhrCapturedFetches.length, 1);
    const hdrs = xhrCapturedFetches[0].init.headers;
    assert.strictEqual(hdrs["x-ig-app-id"], "936619743392459");
    assert.strictEqual(hdrs["authorization"], undefined);
    assert.strictEqual(hdrs["cookie"], undefined);
  });
  global.window = prevWin;
  global.location = prevLoc;
  mockWindow.__xhrReplayPromise = xhrReplayPromise;
}

// 5. Test SSR <script data-sjs> scanner using actual demo_sandbox HTML
const sjsMatches = input.demo_html.match(/<script\b[^>]*data-sjs[^>]*>([\s\S]*?)<\/script>/gi) || [];
assert(sjsMatches.length >= 1, "demo_sandbox must include a data-sjs script");
const sjsBody = sjsMatches[0].replace(/^<script[^>]*>/i, "").replace(/<\/script>$/i, "");
sjsScripts.push({ textContent: sjsBody });
assert.strictEqual(bridge.scanSjsScripts(), 1);
const demoItems = bridge.getViewOnceForThread("thread_ana");
assert.strictEqual(demoItems.length, 2);
assert.strictEqual(demoItems[0].messageId, "mid.$demo_vo_img_1");
assert.strictEqual(demoItems[1].messageId, "mid.$demo_vo_vid_1");
const demoMp4Bytes = Buffer.from(demoItems[1].mediaUrl.replace(/^data:video\/mp4;base64,/, ""), "base64");
assert(demoMp4Bytes.length > 500 && demoMp4Bytes.includes("moov") && demoMp4Bytes.includes("mdat"), "demo MP4 must contain moov and mdat atoms");

// 6. Test Legacy LightSpeed LSInsertAttachment positional array (type 9 = EphemeralVideo)
const lsArgs = new Array(116).fill(null);
lsArgs[5] = "https://video.cdninstagram.com/v/ls_ephemeral.mp4?oe=3";
lsArgs[10] = "https://scontent.cdninstagram.com/v/ls_thumb.jpg?oe=3";
lsArgs[32] = [19, "9988776655"];
lsArgs[34] = 9;
lsArgs[36] = [19, "1792053299000"];
lsArgs[37] = "mid.$ls_vid_9";
lsArgs[114] = 1;
lsArgs[115] = 0;
bridge.inspectPayloadForMessages(JSON.stringify({ step: [5, "insertAttachment", ...lsArgs] }));
const lsItems = bridge.getViewOnceForThread("9988776655");
assert.strictEqual(lsItems.length, 1);
assert.strictEqual(lsItems[0].mediaType, "video");
assert.strictEqual(lsItems[0].mediaUrl, "https://video.cdninstagram.com/v/ls_ephemeral.mp4?oe=3");

// 7. Test IPC ViewOnceResolveRequest / ViewOnceResolveResult & ViewOnceStatus & ViewOnceOpenRequest
let statusNotified = null;
bridge.onViewOnceStatus(st => { statusNotified = st; });
mockWindow.__instafastDispatch(input.nonce, {
  type: "view_once_status",
  thread_id: "17840000000000001",
  thread_aliases: ["340282366841710300000000000000000001"],
  count: 2,
  latest_local_ready: true
});
assert(statusNotified && statusNotified.count === 2);

const resolvePromise = bridge.requestViewOnceResolve({
  thread_id: "17840000000000001",
  peer_hints: ["maria.dev"],
  allow_mobile_fallback: false
});
const reqEvt = postedEvents.find(e => e.event && e.event.type === "view_once_resolve_request");
assert(reqEvt, "Expected view_once_resolve_request");
mockWindow.__instafastDispatch(input.nonce, {
  type: "view_once_resolve_result",
  request_id: reqEvt.event.request_id,
  thread_id: "17840000000000001",
  items: [{ capture_id: "mid.$dgw_img_1", thread_id: "17840000000000001", sender: "maria.dev", media_type: "image", view_mode: "once", local_ready: true, source_url: null, captured_at: 1792053266 }],
  source: "vault",
  mobile_fallback_available: true,
  error: null
});
Promise.all([resolvePromise, mockWindow.__xhrReplayPromise]).then(([res]) => {
  assert.strictEqual(res.source, "vault");
  assert.strictEqual(res.items.length, 1);
  bridge.requestViewOnceOpen({
    thread_id: "17840000000000001",
    message_id: "mid.$dgw_img_1",
    media_url: "https://scontent.cdninstagram.com/v/dgw_img_1.jpg?oe=1",
    media_type: "image",
    sender: "maria.dev",
    view_mode: "once",
    peer_hints: ["maria.dev"],
    allow_mobile_fallback: false,
    download_only: false
  });
  const openEvt = postedEvents.find(e => e.event && e.event.type === "view_once_open_request");
  assert(openEvt, "Expected view_once_open_request");
  assert.strictEqual(openEvt.event.message_id, "mid.$dgw_img_1");
  assert.strictEqual(openEvt.event.allow_mobile_fallback, false);
  process.exit(0);
}).catch(err => {
  console.error(err);
  process.exit(1);
});
"#;

        let payload = serde_json::json!({
            "nonce": nonce,
            "js_start": compiled.js_start,
            "js_end": compiled.js_end,
            "demo_html": demo_html,
        });

        let mut script_file = tempfile::Builder::new()
            .suffix(".js")
            .tempfile()
            .expect("failed to create temp node harness file");
        script_file
            .write_all(harness.as_bytes())
            .expect("failed to write node harness");

        let mut child = Command::new("node")
            .arg(script_file.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("failed to spawn node");

        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(payload.to_string().as_bytes())
            .expect("failed to write payload to node");

        let output = child.wait_with_output().expect("failed waiting for node");
        assert!(
            output.status.success(),
            "Node JS smoke test failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn node_js_unfollow_and_sync_runtime_tests() {
        use std::io::Write;
        use std::process::{Command, Stdio};

        if Command::new("node")
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_err()
        {
            return;
        }

        let cfg = AppConfig::default();
        let nonce = "node-unfollow-nonce-2026";
        let compiled = compile_all(&cfg, nonce);

        let harness = r#"
const assert = require("assert");
const fs = require("fs");
const input = JSON.parse(fs.readFileSync(0, "utf8"));

// 1. Validate JS syntax for both compiled bundles
new Function(input.js_start);
new Function(input.js_end);

// Minimal WebKit + DOM + Storage sandbox
function makeStorage() {
  const m = new Map();
  return {
    getItem(k) { return m.has(k) ? m.get(k) : null; },
    setItem(k, v) { m.set(String(k), String(v)); },
    removeItem(k) { m.delete(k); },
    clear() { m.clear(); },
    _map: m
  };
}

let postedEvents = [];
let fetchCalls = [];
let fetchHandler = async () => new Response("{}", { status: 200, headers: { "content-type": "application/json" } });
let sjsScripts = [
  {
    textContent: JSON.stringify({
      require: [
        ["DTSGInitialData", [], { token: "NAc_DTSG_TEST_123" }, 258],
        ["InstagramWebPushInfo", [], { rollout_hash: "1056735463" }, 10],
        ["LSD", [], { token: "AVo_LSD_TEST_456" }, 323],
        ["PolarisSecurityConfig", [], { csrf_token: "csrf_ssr_fallback" }, 12]
      ]
    })
  }
];

const mockLocalStorage = makeStorage();
const mockSessionStorage = makeStorage();
mockSessionStorage.setItem("www-claim-v2", "hmac.AR_INITIAL_CLAIM");

const mockWindow = {
  location: { pathname: "/", protocol: "https:" },
  webkit: {
    messageHandlers: {
      instafast: {
        postMessage(msg) { postedEvents.push(JSON.parse(msg)); }
      }
    }
  },
  fetch: async function (url, init) {
    fetchCalls.push({ url: String(url), init: init || {} });
    return await fetchHandler(String(url), init || {});
  },
  addEventListener() {},
  removeEventListener() {},
  dispatchEvent() {},
  setTimeout,
  clearTimeout,
  innerWidth: 1280,
  innerHeight: 800,
  __instafastTestTimings: {
    syncRetryMs1: 5,
    syncRetryMs2: 5,
    syncRetryMs3: 5,
    syncRetryMs4: 5,
    syncPageDelayMinMs: 2,
    syncPageDelayMaxMs: 5,
    softCooldownSecs1: 2,
    softCooldownSecs2: 2,
    softCooldownSecs3: 2,
    cooldownTickMs: 10,
    pausePollMs: 10
  }
};

global.window = mockWindow;
global.location = mockWindow.location;
global.localStorage = mockLocalStorage;
global.sessionStorage = mockSessionStorage;
Object.defineProperty(global, "navigator", {
  value: { mediaDevices: null, maxTouchPoints: 5 },
  configurable: true,
  writable: true
});
global.history = { pushState() {}, replaceState() {} };
global.CustomEvent = function (type, opts) { this.type = type; this.detail = opts && opts.detail; };
global.MutationObserver = class { observe() {} disconnect() {} };
global.document = {
  readyState: "complete",
  cookie: "csrftoken=csrf_live_999; ds_user_id=555001",
  body: {
    appendChild() {},
    querySelector() { return null; },
    querySelectorAll() { return []; }
  },
  addEventListener() {},
  removeEventListener() {},
  getElementById() { return null; },
  createElement(tag) {
    return {
      tagName: tag.toUpperCase(),
      style: {},
      classList: { add() {}, remove() {}, contains() { return false; } },
      setAttribute() {},
      getAttribute() { return null; },
      appendChild() {},
      addEventListener() {},
      remove() {}
    };
  },
  querySelector() { return null; },
  querySelectorAll(sel) {
    if (sel.indexOf("application/json") !== -1) return sjsScripts;
    return [];
  }
};

eval(input.js_start);
eval(input.js_end);

const bridge = mockWindow.__instafastBridge;
const helpers = mockWindow.__instafastUnfollowHelpers;
assert(bridge && typeof bridge.nativeFetch === "function", "bridge.nativeFetch must be exposed");
assert(typeof bridge.getPolarisSessionMeta === "function", "bridge.getPolarisSessionMeta must be exposed");
assert(typeof bridge.updateWwwClaim === "function", "bridge.updateWwwClaim must be exposed");
assert(helpers, "window.__instafastUnfollowHelpers missing");

async function waitForEvent(pred, timeoutMs = 3000) {
  const start = Date.now();
  while (Date.now() - start < timeoutMs) {
    const found = postedEvents.find(e => e && e.event && pred(e.event));
    if (found) return found.event;
    await new Promise(r => setTimeout(r, 10));
  }
  throw new Error("Timed out waiting for event. Seen: " + JSON.stringify(postedEvents.map(x => x.event)));
}

function resetRun() {
  postedEvents = [];
  fetchCalls = [];
}

(async function runAll() {
  // ── Test A: Polaris SSR metadata capture, headers, jazoest, and destroy body ──
  const meta1 = bridge.getPolarisSessionMeta();
  assert.strictEqual(meta1.fbDtsg, "NAc_DTSG_TEST_123");
  assert.strictEqual(meta1.rolloutHash, "1056735463");
  assert.strictEqual(meta1.lsd, "AVo_LSD_TEST_456");
  assert.strictEqual(meta1.wwwClaim, "hmac.AR_INITIAL_CLAIM");
  assert.strictEqual(meta1.asbdId, "359341");
  assert.strictEqual(meta1.csrfToken, "csrf_live_999");

  // Trigger wrapped window.fetch on /api/graphql to verify live capture of nav_chain, web-session-id, unfollow doc_id & x-ig-set-www-claim
  fetchHandler = async () => new Response('{"data":{}}', {
    status: 200,
    headers: { "content-type": "application/json", "x-ig-set-www-claim": "hmac.AR_UPDATED_CLAIM" }
  });
  await mockWindow.fetch("/api/graphql", {
    method: "POST",
    headers: {
      "X-Instagram-AJAX": "1056735499",
      "X-Web-Session-ID": "abc123:def456:ghi789",
      "Cookie": "sessionid=NEVER_CAPTURE",
      "Authorization": "Bearer NEVER_CAPTURE"
    },
    body: new URLSearchParams({
      fb_dtsg: "NAc_DTSG_TEST_123",
      lsd: "AVo_LSD_TEST_456",
      nav_chain: "PolarisProfilePostsTabRoot:profilePage:1:via_cold_start",
      fb_api_req_friendly_name: "usePolarisToggleFollowUserUnfollowMutation",
      doc_id: "36125934623721145",
      variables: JSON.stringify({ target_user_id: "1" })
    }).toString()
  });

  const meta2 = bridge.getPolarisSessionMeta();
  assert.strictEqual(meta2.rolloutHash, "1056735499");
  assert.strictEqual(meta2.webSessionId, "abc123:def456:ghi789");
  assert.strictEqual(meta2.navChain, "PolarisProfilePostsTabRoot:profilePage:1:via_cold_start");
  assert.strictEqual(meta2.unfollowDocId, "36125934623721145");
  assert.strictEqual(meta2.wwwClaim, "hmac.AR_UPDATED_CLAIM");
  assert.strictEqual(mockSessionStorage.getItem("www-claim-v2"), "hmac.AR_UPDATED_CLAIM");

  const hdrs = helpers.igApiHeaders();
  assert.strictEqual(hdrs["Accept"], "*/*");
  assert.strictEqual(hdrs["X-CSRFToken"], "csrf_live_999");
  assert.strictEqual(hdrs["X-IG-App-ID"], "936619743392459");
  assert.strictEqual(hdrs["X-ASBD-ID"], "359341");
  assert.strictEqual(hdrs["X-Instagram-AJAX"], "1056735499");
  assert.strictEqual(hdrs["X-IG-WWW-Claim"], "hmac.AR_UPDATED_CLAIM");
  assert.strictEqual(hdrs["X-Requested-With"], "XMLHttpRequest");
  assert.strictEqual(hdrs["X-IG-Max-Touch-Points"], "5");
  assert.strictEqual(hdrs["X-Web-Session-ID"], "abc123:def456:ghi789");

  assert.strictEqual(helpers.computeJazoest("abc"), "2294");
  const destroyBody = new URLSearchParams(helpers.buildPolarisDestroyBody("987654"));
  assert.strictEqual(destroyBody.get("user_id"), "987654");
  assert.strictEqual(destroyBody.get("container_module"), "profile");
  assert.strictEqual(destroyBody.get("fb_dtsg"), "NAc_DTSG_TEST_123");
  assert.strictEqual(destroyBody.get("jazoest"), helpers.computeJazoest("NAc_DTSG_TEST_123"));
  assert.strictEqual(destroyBody.get("nav_chain"), "PolarisProfilePostsTabRoot:profilePage:1:via_cold_start");

  // ── Test B: parseIgJsonResponse (for(;;); stripping, 302 opaqueredirect, HTML login, 404 HTML) ──
  const prefixedResp = new Response('for (;;);{"friendship_status":{"following":false},"status":"ok"}', {
    status: 200,
    headers: { "content-type": "application/json", "x-ig-set-www-claim": "hmac.AR_FROM_PARSE" }
  });
  const p1 = await helpers.parseIgJsonResponse(prefixedResp);
  assert.strictEqual(p1.ok, true);
  assert.strictEqual(p1.payload.status, "ok");
  assert.strictEqual(p1.payload.friendship_status.following, false);
  assert.strictEqual(helpers.igApiHeaders()["X-IG-WWW-Claim"], "hmac.AR_FROM_PARSE");

  const opaqueResp = { ok: false, status: 0, type: "opaqueredirect", headers: new Headers(), text: async () => "" };
  const p2 = await helpers.parseIgJsonResponse(opaqueResp);
  assert.strictEqual(p2.redirect, true);
  assert.strictEqual(p2.authRequired, true);
  assert.strictEqual(helpers.classifyIgFailure(p2).outcome, "auth_required");

  const htmlLoginResp = new Response("<!DOCTYPE html><html><body>/accounts/login/</body></html>", {
    status: 200,
    headers: { "content-type": "text/html; charset=utf-8" }
  });
  const p3 = await helpers.parseIgJsonResponse(htmlLoginResp);
  assert.strictEqual(p3.isHtml, true);
  assert.strictEqual(p3.authRequired, true);
  assert.strictEqual(p3.payload, null);
  assert.strictEqual(helpers.classifyIgFailure(p3).outcome, "auth_required");

  const html404Resp = new Response("<html><body>Not found</body></html>", {
    status: 404,
    headers: { "content-type": "text/html" }
  });
  const p4 = await helpers.parseIgJsonResponse(html404Resp);
  assert.strictEqual(p4.authRequired, false);
  assert.strictEqual(helpers.classifyIgFailure(p4).outcome, "not_found");

  // ── Test C: runFollowersSync parallel streams + account-scoped PK cache + abort-on-error ──
  resetRun();
  let inFlightStreams = 0;
  let maxConcurrentStreams = 0;
  fetchHandler = async (url) => {
    if (url.includes("/users/555001/info/")) {
      return new Response(JSON.stringify({ user: { follower_count: 2, following_count: 3 } }), {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    if (url.includes("/friendships/555001/followers/") || url.includes("/friendships/555001/following/")) {
      inFlightStreams += 1;
      if (inFlightStreams > maxConcurrentStreams) maxConcurrentStreams = inFlightStreams;
      await new Promise(r => setTimeout(r, 25));
      inFlightStreams -= 1;
      if (url.includes("/followers/")) {
        return new Response('for (;;);' + JSON.stringify({
          users: [{ pk: "101", username: "alice" }, { pk: "102", username: "bob" }],
          next_max_id: null
        }), { status: 200, headers: { "content-type": "application/json" } });
      }
      if (!url.includes("max_id=")) {
        return new Response(JSON.stringify({
          users: [{ pk: "101", username: "alice" }, { pk: "201", username: "charlie" }],
          next_max_id: "cursor_2"
        }), { status: 200, headers: { "content-type": "application/json" } });
      }
      return new Response(JSON.stringify({
        users: [{ pk: "202", username: "dave" }],
        next_max_id: null
      }), { status: 200, headers: { "content-type": "application/json" } });
    }
    return new Response("{}", { status: 404 });
  };

  mockWindow.__instafastDispatch(input.nonce, { type: "sync_followers_now" });
  const syncDoneEvt = await waitForEvent(e => e.type === "followers_sync_progress" && e.finished === true);
  assert.strictEqual(syncDoneEvt.error, false);
  assert(maxConcurrentStreams >= 2, "followers and following streams must run concurrently, got " + maxConcurrentStreams);
  const syncEvt = postedEvents.find(e => e.event && e.event.type === "followers_sync");
  assert(syncEvt, "Expected followers_sync event");
  assert.strictEqual(syncEvt.event.complete, true);
  assert.deepStrictEqual(syncEvt.event.follower_entries, [
    { username: "alice", user_id: "101" },
    { username: "bob", user_id: "102" }
  ]);
  assert.strictEqual(syncEvt.event.following_entries.length, 3);
  assert.strictEqual(syncEvt.event.following_entries[2].user_id, "202");
  // Verify PK cache is scoped per ds_user_id (555001)
  const storedCache = JSON.parse(mockLocalStorage.getItem("instafast_pk_cache_555001") || "{}");
  assert.strictEqual(storedCache["dave"], "202");

  // Abort-on-error: following page 2 returns HTTP 403 -> MUST NOT emit followers_sync, MUST emit finished:true, error:true
  resetRun();
  fetchHandler = async (url) => {
    if (url.includes("/users/555001/info/")) {
      return new Response(JSON.stringify({ user: { follower_count: 2, following_count: 10 } }), {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    if (url.includes("/followers/")) {
      return new Response(JSON.stringify({ users: [{ pk: "101", username: "alice" }], next_max_id: null }), {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    if (url.includes("/following/") && !url.includes("max_id=")) {
      return new Response(JSON.stringify({ users: [{ pk: "201", username: "charlie" }], next_max_id: "c2" }), {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    if (url.includes("max_id=c2")) {
      return new Response(JSON.stringify({ message: "login_required", status: "fail" }), {
        status: 403, headers: { "content-type": "application/json" }
      });
    }
    return new Response("{}", { status: 404 });
  };
  mockWindow.__instafastDispatch(input.nonce, { type: "sync_followers_now" });
  const errSyncDone = await waitForEvent(e => e.type === "followers_sync_progress" && e.finished === true);
  assert.strictEqual(errSyncDone.error, true);
  assert.strictEqual(
    postedEvents.some(e => e.event && e.event.type === "followers_sync"),
    false,
    "MUST NOT commit truncated snapshot on stream error!"
  );

  // ── Test D: lookupUserPkForUnfollow classification & fallbacks ──
  fetchHandler = async (url) => {
    if (url.includes("web_profile_info")) {
      return new Response(JSON.stringify({ message: "Please wait a few minutes before you try again.", status: "fail" }), {
        status: 429, headers: { "content-type": "application/json", "retry-after": "120" }
      });
    }
    return new Response("{}", { status: 404 });
  };
  const lk429 = await helpers.lookupUserPkForUnfollow("rate_limited_user", "555001");
  assert.strictEqual(lk429.pk, null);
  assert.strictEqual(lk429.outcome, "soft_rate_limit");
  assert.strictEqual(lk429.retryAfterSecs, 120);

  fetchHandler = async (url) => {
    if (url.includes("web_profile_info")) {
      return new Response(JSON.stringify({ message: "User not found", status: "fail" }), { status: 404, headers: { "content-type": "application/json" } });
    }
    if (url.includes("topsearch_flat")) {
      return new Response(JSON.stringify({ list: [{ user: { username: "found_via_top", pk: "777001" } }] }), {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    return new Response("{}", { status: 404 });
  };
  const lkTop = await helpers.lookupUserPkForUnfollow("found_via_top", "555001");
  assert.strictEqual(lkTop.pk, "777001");
  assert.strictEqual(lkTop.outcome, "ok");

  // 3rd fallback: users/search exact match + account-scoped PK cache isolation
  fetchHandler = async (url) => {
    if (url.includes("web_profile_info")) return new Response("{}", { status: 404 });
    if (url.includes("topsearch_flat")) return new Response(JSON.stringify({ list: [] }), { status: 200, headers: { "content-type": "application/json" } });
    if (url.includes("/users/search/")) {
      return new Response(JSON.stringify({ users: [{ username: "found_via_search", pk_id: "777002" }] }), {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    return new Response("{}", { status: 404 });
  };
  const lkSearch = await helpers.lookupUserPkForUnfollow("found_via_search", "555002");
  assert.strictEqual(lkSearch.pk, "777002");
  assert.strictEqual(lkSearch.outcome, "ok");
  assert.strictEqual(mockWindow.__instafastUserPkCache.has("dave"), false, "PK cache must not collide across ds_user_id accounts");
  helpers.ensurePkCacheScope("555001");
  assert.strictEqual(mockWindow.__instafastUserPkCache.get("dave"), "202");

  // Verify bridge.nativeFetch bypasses wrapped window.fetch (zero wrapper overhead/cloning)
  let wrappedFetchHit = 0;
  const prevWrappedFetch = mockWindow.fetch;
  mockWindow.fetch = function () { wrappedFetchHit += 1; return prevWrappedFetch.apply(this, arguments); };
  fetchHandler = async () => new Response('{"status":"ok"}', { status: 200, headers: { "content-type": "application/json" } });
  await bridge.nativeFetch("/api/v1/friendships/show_many/", { method: "POST" });
  assert.strictEqual(wrappedFetchHit, 0, "bridge.nativeFetch must bypass wrapped window.fetch");
  mockWindow.fetch = prevWrappedFetch;

  // ── Test E: show_many pre-check + destroy/ success + GraphQL fallback + 404 skip ──
  resetRun();
  fetchHandler = async (url, init) => {
    assert(!url.includes("/web/friendships/"), "MUST NEVER call dead /web/friendships/ endpoint");
    if (url.includes("/api/v1/friendships/show_many/")) {
      return new Response(JSON.stringify({
        friendship_statuses: {
          "301": { following: false, followed_by: false },
          "302": { following: true, followed_by: true },
          "303": { following: true, followed_by: false },
          "304": { following: true, followed_by: false },
          "305": { following: true, followed_by: false }
        },
        status: "ok"
      }), { status: 200, headers: { "content-type": "application/json" } });
    }
    if (url.includes("/api/v1/friendships/destroy/303/")) {
      assert.strictEqual(init.redirect, "manual");
      const params = new URLSearchParams(init.body);
      assert.strictEqual(params.get("user_id"), "303");
      assert.strictEqual(params.get("container_module"), "profile");
      assert.strictEqual(params.get("fb_dtsg"), "NAc_DTSG_TEST_123");
      assert(params.get("jazoest"), "jazoest must be present");
      return new Response('for (;;);{"friendship_status":{"following":false},"previous_following":true,"status":"ok"}', {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    if (url.includes("/api/v1/friendships/destroy/304/")) {
      // Non-auth non-rate-limit 400 -> triggers optional GraphQL fallback
      return new Response(JSON.stringify({ message: "bad_request", status: "fail" }), {
        status: 400, headers: { "content-type": "application/json" }
      });
    }
    if (url === "/api/graphql") {
      const params = new URLSearchParams(init.body);
      assert.strictEqual(params.get("doc_id"), "36125934623721145");
      return new Response('for (;;);{"data":{"xdt_destroy_friendship":{"friendship_status":{"following":false},"id":"304"}},"status":"ok"}', {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    if (url.includes("/api/v1/friendships/destroy/305/")) {
      return new Response(JSON.stringify({ message: "User not found", status: "fail" }), {
        status: 404, headers: { "content-type": "application/json" }
      });
    }
    return new Response("{}", { status: 500 });
  };

  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u301", "u302", "u303", "u304", "u305"],
    targets: [
      { username: "u301", user_id: "301" },
      { username: "u302", user_id: "302" },
      { username: "u303", user_id: "303" },
      { username: "u304", user_id: "304" },
      { username: "u305", user_id: "305" }
    ],
    delay_min_ms: 5,
    delay_max_ms: 10,
    burst_size: 0,
    precheck_show_many: true,
    run_id: "run_e"
  });
  const doneE = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_e" && e.running === false);
  assert.strictEqual(doneE.state, "completed");
  assert.strictEqual(doneE.succeeded, 2);
  assert.strictEqual(doneE.skipped, 3);
  assert.strictEqual(doneE.failed, 0);
  const resE = postedEvents.filter(e => e.event && e.event.type === "unfollow_result").map(e => e.event);
  assert.strictEqual(resE.find(r => r.username === "u301").outcome, "already_unfollowed");
  assert.strictEqual(resE.find(r => r.username === "u302").outcome, "mutual");
  assert.strictEqual(resE.find(r => r.username === "u303").outcome, "unfollowed");
  assert.strictEqual(resE.find(r => r.username === "u303").endpoint_used, "rest_destroy");
  assert.strictEqual(resE.find(r => r.username === "u304").outcome, "unfollowed");
  assert.strictEqual(resE.find(r => r.username === "u304").endpoint_used, "graphql_xdt_destroy_friendship");
  assert.strictEqual(resE.find(r => r.username === "u305").outcome, "not_found");
  // Verify u301 and u302 NEVER hit destroy/
  assert(!fetchCalls.some(c => c.url.includes("/destroy/301/") || c.url.includes("/destroy/302/")));

  // ── Test F: Soft 429 auto-cooldown & retry -> succeeds on retry without burning item ──
  resetRun();
  let attempt401 = 0;
  fetchHandler = async (url) => {
    if (url.includes("/destroy/401/")) {
      attempt401 += 1;
      if (attempt401 === 1) {
        return new Response(JSON.stringify({ message: "Please wait a few minutes before you try again.", status: "fail" }), {
          status: 429, headers: { "content-type": "application/json" }
        });
      }
      return new Response(JSON.stringify({ friendship_status: { following: false }, status: "ok" }), {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    return new Response("{}", { status: 404 });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u401"],
    targets: [{ username: "u401", user_id: "401" }],
    delay_min_ms: 0,
    delay_max_ms: 0,
    precheck_show_many: false,
    run_id: "run_f"
  });
  const doneF = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_f" && e.running === false);
  assert.strictEqual(doneF.state, "completed");
  assert.strictEqual(doneF.succeeded, 1);
  assert.strictEqual(attempt401, 2);
  const cd429Evt = postedEvents.find(e => e.event && e.event.type === "unfollow_progress" && e.event.run_id === "run_f" && e.event.state === "cooldown" && e.event.cooldown_secs_remaining > 0);
  assert(cd429Evt, "Expected 429 cooldown progress event");
  assert(cd429Evt.event.error_detail && cd429Evt.event.error_detail.includes("Please wait"), "429 cooldown must carry error_detail");

  // ── Test G: feedback_required hard stop (NEVER retried on either REST or GraphQL, item kept pending) ──
  resetRun();
  let restFbCalls = 0;
  let gqlFbCalls = 0;
  fetchHandler = async (url) => {
    if (url === "/api/graphql") gqlFbCalls += 1;
    else restFbCalls += 1;
    return new Response(JSON.stringify({
      message: "feedback_required",
      spam: true,
      feedback_title: "Try Again Later",
      feedback_message: "We restrict certain activity to protect our community.",
      status: "fail"
    }), { status: 400, headers: { "content-type": "application/json" } });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u501", "u502"],
    targets: [{ username: "u501", user_id: "501" }, { username: "u502", user_id: "502" }],
    precheck_show_many: false,
    run_id: "run_g"
  });
  const doneG = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_g" && e.running === false);
  assert.strictEqual(doneG.state, "halted_limit");
  assert.strictEqual(doneG.done, 0, "hard_block must keep interrupted item pending");
  assert.strictEqual(doneG.failed, 0, "hard_block must not increment failed");
  assert.strictEqual(restFbCalls, 1, "REST feedback_required MUST NOT be retried");
  assert.strictEqual(gqlFbCalls, 1, "GraphQL probe MUST NOT be retried after feedback_required");
  assert(doneG.error_detail && doneG.error_detail.includes("We restrict certain activity"));
  const resG = postedEvents.find(e => e.event && e.event.type === "unfollow_result").event;
  assert.strictEqual(resG.outcome, "hard_block");
  assert.strictEqual(resG.remaining, 2);

  // ── Test H: checkpoint_required hard stop (halted_auth, item kept pending) ──
  resetRun();
  fetchHandler = async () => new Response(JSON.stringify({
    message: "checkpoint_required",
    checkpoint_url: "/challenge/123/",
    lock: true,
    status: "fail"
  }), { status: 400, headers: { "content-type": "application/json" } });
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u601", "u602"],
    targets: [{ username: "u601", user_id: "601" }, { username: "u602", user_id: "602" }],
    precheck_show_many: false,
    run_id: "run_h"
  });
  const doneH = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_h" && e.running === false);
  assert.strictEqual(doneH.state, "halted_auth");
  assert.strictEqual(doneH.done, 0, "checkpoint must keep interrupted item pending");
  assert.strictEqual(doneH.failed, 0, "checkpoint must not increment failed");
  const resH = postedEvents.find(e => e.event && e.event.type === "unfollow_result").event;
  assert.strictEqual(resH.outcome, "checkpoint");
  assert.strictEqual(resH.remaining, 2);

  // ── Test I: 3-error circuit breaker (halted_error) ──
  resetRun();
  let err500Calls = 0;
  fetchHandler = async () => {
    err500Calls += 1;
    return new Response(JSON.stringify({ message: "server_boom_" + err500Calls, status: "fail" }), {
      status: 500, headers: { "content-type": "application/json" }
    });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u701", "u702", "u703", "u704", "u705"],
    targets: [
      { username: "u701", user_id: "701" },
      { username: "u702", user_id: "702" },
      { username: "u703", user_id: "703" },
      { username: "u704", user_id: "704" },
      { username: "u705", user_id: "705" }
    ],
    precheck_show_many: false,
    run_id: "run_i"
  });
  const doneI = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_i" && e.running === false);
  assert.strictEqual(doneI.state, "halted_error");
  assert.strictEqual(err500Calls, 3, "Circuit breaker must halt after 3 consecutive errors");
  assert.strictEqual(doneI.failed, 3);
  assert.strictEqual(doneI.error_detail, "server_boom_3");

  // ── Test J: Pause / Resume / Stop state machine ──
  resetRun();
  let destroyedJ = [];
  fetchHandler = async (url) => {
    const m = /\/destroy\/(\d+)\//.exec(url);
    if (m) destroyedJ.push(m[1]);
    return new Response(JSON.stringify({ friendship_status: { following: false }, status: "ok" }), {
      status: 200, headers: { "content-type": "application/json" }
    });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u801", "u802", "u803", "u804"],
    targets: [
      { username: "u801", user_id: "801" },
      { username: "u802", user_id: "802" },
      { username: "u803", user_id: "803" },
      { username: "u804", user_id: "804" }
    ],
    delay_min_ms: 80,
    delay_max_ms: 80,
    precheck_show_many: false,
    run_id: "run_j"
  });
  await waitForEvent(e => e.type === "unfollow_result" && e.username === "u801");
  mockWindow.__instafastDispatch(input.nonce, { type: "pause_auto_unfollow" });
  const pausedEvt = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_j" && e.state === "paused");
  assert.strictEqual(pausedEvt.running, true);
  await new Promise(r => setTimeout(r, 120));
  assert.strictEqual(destroyedJ.length, 1, "No unfollows must fire while paused");

  mockWindow.__instafastDispatch(input.nonce, { type: "resume_auto_unfollow" });
  await waitForEvent(e => e.type === "unfollow_result" && e.username === "u802");
  mockWindow.__instafastDispatch(input.nonce, { type: "stop_auto_unfollow" });
  const stoppedEvt = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_j" && e.state === "stopped");
  assert.strictEqual(stoppedEvt.running, false);
  assert.strictEqual(stoppedEvt.succeeded, 2);

  // ── Test K: Soft hourly cap enforcement ──
  resetRun();
  fetchHandler = async () => new Response(JSON.stringify({ friendship_status: { following: false }, status: "ok" }), {
    status: 200, headers: { "content-type": "application/json" }
  });
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u901", "u902"],
    targets: [{ username: "u901", user_id: "901" }, { username: "u902", user_id: "902" }],
    delay_min_ms: 0,
    delay_max_ms: 0,
    hourly_cap: 45,
    already_done_hour: 44,
    precheck_show_many: false,
    run_id: "run_k"
  });
  const doneK = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_k" && e.running === false);
  assert.strictEqual(doneK.state, "halted_limit");
  assert.strictEqual(doneK.succeeded, 1);
  assert.strictEqual(doneK.error_detail, "hourly_cap_reached");

  // ── Test L: 3 consecutive soft-429s without a single success -> halted_limit ──
  resetRun();
  let callsL = 0;
  fetchHandler = async (url) => {
    if (url.includes("/api/v1/friendships/destroy/")) callsL += 1;
    return new Response(JSON.stringify({ message: "Please wait a few minutes before you try again.", status: "fail" }), {
      status: 400, headers: { "content-type": "application/json" }
    });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u951"],
    targets: [{ username: "u951", user_id: "951" }],
    delay_min_ms: 0,
    delay_max_ms: 0,
    precheck_show_many: false,
    run_id: "run_l"
  });
  const doneL = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_l" && e.running === false);
  assert.strictEqual(doneL.state, "halted_limit");
  assert.strictEqual(callsL, 3, "Must halt cleanly on 3rd consecutive soft-429 without a single success");

  // ── Test M: Burst pause emits cooldown + show_many failure falls back gracefully ──
  resetRun();
  fetchHandler = async (url) => {
    if (url.includes("/api/v1/friendships/show_many/")) {
      return new Response("Internal Server Error", { status: 500 });
    }
    return new Response(JSON.stringify({ friendship_status: { following: false }, status: "ok" }), {
      status: 200, headers: { "content-type": "application/json" }
    });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u961", "u962", "u963"],
    targets: [
      { username: "u961", user_id: "961" },
      { username: "u962", user_id: "962" },
      { username: "u963", user_id: "963" }
    ],
    delay_min_ms: 0,
    delay_max_ms: 0,
    burst_size: 2,
    burst_pause_min_secs: 2,
    burst_pause_max_secs: 2,
    precheck_show_many: true,
    run_id: "run_m"
  });
  const doneM = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_m" && e.running === false);
  assert.strictEqual(doneM.state, "completed");
  assert.strictEqual(doneM.succeeded, 3);
  const burstCdEvt = postedEvents.find(e => e.event && e.event.type === "unfollow_progress" && e.event.run_id === "run_m" && e.event.state === "cooldown" && e.event.cooldown_secs_remaining === 2);
  assert(burstCdEvt, "Expected burst pause cooldown event");
  assert.strictEqual(burstCdEvt.event.error_detail, null, "Routine burst pause must have error_detail=null");

  // ── Test N: Idle stop_auto_unfollow emits terminal stopped progress so GTK never wedges ──
  resetRun();
  mockWindow.__instafastDispatch(input.nonce, { type: "stop_auto_unfollow" });
  const idleStopEvt = await waitForEvent(e => e.type === "unfollow_progress" && e.state === "stopped" && e.running === false);
  assert.strictEqual(idleStopEvt.run_id, null);
  assert.strictEqual(idleStopEvt.done, 0);
  assert.strictEqual(idleStopEvt.total, 0);

  // ── Test O: Risky mode halts immediately on first 429 or timeout without cooldown sleep ──
  resetRun();
  let callsO = 0;
  fetchHandler = async (url) => {
    if (url.includes("/api/v1/friendships/destroy/")) callsO += 1;
    if (callsO === 1 && url.includes("/api/v1/friendships/destroy/")) {
      return new Response(JSON.stringify({ friendship_status: { following: false }, status: "ok" }), {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    return new Response(JSON.stringify({ message: "Please wait a few minutes before you try again.", status: "fail" }), {
      status: 429, headers: { "content-type": "application/json" }
    });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u971", "u972", "u973"],
    targets: [
      { username: "u971", user_id: "971" },
      { username: "u972", user_id: "972" },
      { username: "u973", user_id: "973" }
    ],
    profile: "risky",
    delay_min_ms: 0,
    delay_max_ms: 0,
    burst_size: 0,
    hourly_cap: 0,
    daily_cap: 0,
    precheck_show_many: false,
    run_id: "run_o"
  });
  const doneO = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_o" && e.running === false);
  assert.strictEqual(doneO.state, "halted_limit");
  assert.strictEqual(doneO.succeeded, 1);
  assert.strictEqual(doneO.failed, 0);
  assert.strictEqual(callsO, 2, "Risky mode must halt immediately on first 429 without retrying or sleeping");

  resetRun();
  let callsO2 = 0;
  fetchHandler = async () => {
    callsO2 += 1;
    return new Response("Gateway Timeout", { status: 504 });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u981", "u982"],
    targets: [{ username: "u981", user_id: "981" }, { username: "u982", user_id: "982" }],
    profile: "risky",
    delay_min_ms: 0,
    delay_max_ms: 0,
    precheck_show_many: false,
    run_id: "run_o2"
  });
  const doneO2 = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_o2" && e.running === false);
  assert.strictEqual(doneO2.state, "halted_error");
  assert.strictEqual(callsO2, 1, "Risky mode must halt immediately on first timeout");

  // ── Test P: REST feedback_required automatically falls back to sticky browser GraphQL xdt_destroy_friendship ──
  resetRun();
  let restCallsP = 0;
  let gqlCallsP = 0;
  fetchHandler = async (url, init) => {
    if (url.includes("/api/v1/friendships/destroy/")) {
      restCallsP += 1;
      return new Response(JSON.stringify({
        message: "feedback_required",
        feedback_title: "Tente novamente mais tarde",
        feedback_message: "Limitamos a frequência com que você pode realizar certas ações no Instagram para proteger nossa comunidade.",
        status: "fail"
      }), { status: 400, headers: { "content-type": "application/json" } });
    }
    if (url === "/api/graphql") {
      gqlCallsP += 1;
      const params = new URLSearchParams(init.body);
      const vars = JSON.parse(params.get("variables"));
      return new Response('for (;;);{"data":{"xdt_destroy_friendship":{"friendship_status":{"following":false},"id":"' + vars.target_user_id + '"}},"status":"ok"}', {
        status: 200, headers: { "content-type": "application/json" }
      });
    }
    return new Response("{}", { status: 500 });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u991", "u992"],
    targets: [{ username: "u991", user_id: "991" }, { username: "u992", user_id: "992" }],
    profile: "risky",
    delay_min_ms: 0,
    delay_max_ms: 0,
    precheck_show_many: false,
    run_id: "run_p"
  });
  const doneP = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_p" && e.running === false);
  assert.strictEqual(doneP.state, "completed");
  assert.strictEqual(doneP.succeeded, 2);
  assert.strictEqual(restCallsP, 1, "After REST feedback_required and GraphQL success, subsequent targets must go straight to GraphQL");
  assert.strictEqual(gqlCallsP, 2, "Both targets must succeed via browser GraphQL xdt_destroy_friendship");

  // ── Test Q: HTTP 403 on legacy REST while ds_user_id cookie is active must fall back to GraphQL, not halted_auth ──
  resetRun();
  let restCallsQ = 0;
  let gqlCallsQ = 0;
  fetchHandler = async (url) => {
    if (url.includes("/api/v1/friendships/destroy/")) {
      restCallsQ += 1;
      return new Response(JSON.stringify({ message: "CSRF token missing or incorrect", status: "fail" }), {
        status: 403,
        headers: { "content-type": "application/json" }
      });
    }
    if (url === "/api/graphql") {
      gqlCallsQ += 1;
      return new Response(JSON.stringify({
        data: { xdt_destroy_friendship: { friendship_status: { following: false } } }
      }), { status: 200, headers: { "content-type": "application/json" } });
    }
    return new Response("{}", { status: 500 });
  };
  mockWindow.__instafastDispatch(input.nonce, {
    type: "unfollow_users",
    usernames: ["u993", "u994"],
    targets: [{ username: "u993", user_id: "993" }, { username: "u994", user_id: "994" }],
    delay_min_ms: 0,
    delay_max_ms: 0,
    precheck_show_many: false,
    run_id: "run_q"
  });
  const doneQ = await waitForEvent(e => e.type === "unfollow_progress" && e.run_id === "run_q" && e.running === false);
  assert.strictEqual(doneQ.state, "completed", "Logged-in HTTP 403 on REST must fall back to GraphQL instead of halted_auth");
  assert.strictEqual(doneQ.succeeded, 2);
  assert.strictEqual(restCallsQ, 1, "After REST 403 fallback succeeds via GraphQL, subsequent targets must use GraphQL directly");
  assert.strictEqual(gqlCallsQ, 2);

  process.exit(0);
})().catch(err => {
  console.error(err);
  process.exit(1);
});
"#;

        let payload = serde_json::json!({
            "nonce": nonce,
            "js_start": compiled.js_start,
            "js_end": compiled.js_end,
        });

        let mut script_file = tempfile::Builder::new()
            .suffix(".js")
            .tempfile()
            .expect("failed to create temp node harness file");
        script_file
            .write_all(harness.as_bytes())
            .expect("failed to write node harness");

        let mut child = Command::new("node")
            .arg(script_file.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("failed to spawn node");

        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(payload.to_string().as_bytes())
            .expect("failed to write payload to node");

        let output = child.wait_with_output().expect("failed waiting for node");
        assert!(
            output.status.success(),
            "Node JS unfollow/sync runtime tests failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
