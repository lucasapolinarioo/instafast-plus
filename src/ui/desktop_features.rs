use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use url::Url;

use crate::core::config::AppConfig;
use crate::mods::{content_filters, js_end::SPONSORED_DETECTION, js_start::PRIVACY_RULES};

macro_rules! privacy_fields {
    ($($field:ident),+ $(,)?) => {
        pub fn privacy_options(config: &AppConfig) -> BTreeMap<&'static str, bool> {
            BTreeMap::from([$((stringify!($field), config.$field)),+])
        }

        pub fn apply_privacy(config: &mut AppConfig, options: &BTreeMap<String, bool>) {
            $(if let Some(value) = options.get(stringify!($field)) {
                config.$field = *value;
            })+
        }
    };
}

privacy_fields!(
    ghost_story,
    ghost_live,
    ghost_direct,
    manual_mark_read,
    anti_typing,
    hide_online_status,
    hide_last_activity,
    block_feed_ads,
    block_story_ads,
    block_reels_ads,
    block_shopping_ads,
    hide_sponsored_posts,
    download_stories_with_music,
);

#[derive(Serialize)]
pub struct ReceiptGrant {
    pub thread: String,
    pub expires_ms: u64,
}

pub fn privacy_script(
    config: &AppConfig,
    safe_mode: bool,
    demo: bool,
    token: &str,
    allowed: Option<&str>,
    receipt: Option<&ReceiptGrant>,
) -> String {
    let privacy = if safe_mode {
        Value::Null
    } else {
        let mut rules_config = config.clone();
        rules_config.ghost_direct = false;
        let rules = content_filters::build_rules(&rules_config);
        let mut options = serde_json::to_value(privacy_options(config)).expect("privacy flags");
        options["filters"] = json!(
            rules
                .iter()
                .filter(|rule| rule["action"]["type"] == "block")
                .filter_map(|rule| rule["trigger"]["url-filter"].as_str())
                .collect::<Vec<_>>()
        );
        options["selectors"] = json!(
            rules
                .iter()
                .filter_map(|rule| rule["action"]["selector"].as_str())
                .collect::<Vec<_>>()
        );
        options
    };
    let chats = if demo {
        vec![]
    } else {
        config
            .hidden_chats
            .iter()
            .chain(&config.locked_chats)
            .filter(|id| valid_chat(id))
            .collect()
    };
    let values = json!([privacy, chats, allowed, demo, token, receipt]);
    format!(
        "((privacy, chats, allowedChat, demo, token, receipt) => {{\n{PRIVACY_RULES}\n{SPONSORED_DETECTION}\n{}\n}})(...{values});",
        include_str!("desktop_privacy.js")
    )
}

pub fn thread_id(raw: &str) -> Option<String> {
    let url = Url::parse(raw).ok()?;
    let host = url.host_str()?;
    if url.scheme() != "https" || (host != "instagram.com" && !host.ends_with(".instagram.com")) {
        return None;
    }
    let path = percent_decoded_route(url.path())?;
    let mut parts = path.trim_start_matches('/').split('/');
    if !parts.next()?.eq_ignore_ascii_case("direct") || !parts.next()?.eq_ignore_ascii_case("t") {
        return None;
    }
    let id = parts.next()?;
    valid_chat(id).then(|| id.to_owned())
}

fn percent_decoded_route(path: &str) -> Option<String> {
    let mut bytes = path.bytes();
    let mut decoded = Vec::with_capacity(path.len());
    while let Some(byte) = bytes.next() {
        let byte = if byte == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)?;
            let low = char::from(bytes.next()?).to_digit(16)?;
            (high * 16 + low) as u8
        } else {
            byte
        };
        decoded.push(if byte == b'\\' { b'/' } else { byte });
    }
    String::from_utf8(decoded).ok()
}

pub fn valid_chat(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'-' | b'_'))
}

pub fn is_post_route(raw: &str) -> bool {
    Url::parse(raw).is_ok_and(|url| {
        url.scheme() == "https"
            && url.port().is_none()
            && url
                .host_str()
                .is_some_and(|host| host == "instagram.com" || host == "www.instagram.com")
            && matches!(
                url.path_segments().and_then(|mut parts| parts.next()),
                Some("p" | "reel" | "reels" | "tv" | "stories")
            )
    })
}

pub fn is_story_route(raw: &str) -> bool {
    is_post_route(raw) && Url::parse(raw).is_ok_and(|url| url.path().starts_with("/stories/"))
}

pub fn profile_url(username: &str) -> Option<String> {
    let username = username.trim().trim_start_matches('@');
    (!username.is_empty()
        && username.len() <= 30
        && username
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_'))
        && !matches!(username, "." | ".."))
    .then(|| format!("https://www.instagram.com/{username}/"))
}

pub fn read_followers_file(
    path: &std::path::Path,
    following: bool,
    lang: crate::core::config::Language,
) -> anyhow::Result<Vec<String>> {
    read_followers(std::fs::File::open(path)?, following, lang)
}

fn read_followers(
    reader: impl std::io::Read,
    following: bool,
    lang: crate::core::config::Language,
) -> anyhow::Result<Vec<String>> {
    use std::io::Read;
    const LIMIT: usize = 16 * 1024 * 1024;
    let mut bytes = Vec::new();
    reader.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
    anyhow::ensure!(
        bytes.len() <= LIMIT,
        crate::core::i18n::tr(
            lang,
            "O arquivo JSON excede 16 MiB.",
            "The JSON file exceeds 16 MiB."
        )
    );
    let value: Value = serde_json::from_slice(&bytes)?;
    let rows = if following {
        value.get("relationships_following")
    } else {
        value
            .as_array()
            .map(|_| &value)
            .or_else(|| value.get("relationships_followers"))
    }
    .and_then(Value::as_array)
    .ok_or_else(|| {
        anyhow::anyhow!(crate::core::i18n::tr(
            lang,
            "Formato de exportação de seguidores inválido.",
            "Invalid follower export format."
        ))
    })?;
    rows.iter()
        .map(|row| {
            let data = row
                .get("string_list_data")
                .and_then(Value::as_array)
                .and_then(|items| items.first());
            let username = data
                .and_then(|item| item.get("value"))
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .or_else(|| row.get("title").and_then(Value::as_str))
                .ok_or_else(|| {
                    anyhow::anyhow!(crate::core::i18n::tr(
                        lang,
                        "Uma entrada do arquivo não tem nome de usuário.",
                        "A file entry has no username."
                    ))
                })?;
            anyhow::ensure!(
                profile_url(username).is_some(),
                crate::core::i18n::tr(
                    lang,
                    "Nome de usuário inválido no arquivo.",
                    "Invalid username in file."
                )
            );
            Ok(username.to_owned())
        })
        .collect()
}

#[derive(Deserialize)]
pub struct DisplayedMedia {
    pub url: String,
    pub video: bool,
    pub audio_url: Option<String>,
}

pub const MEDIA_SCRIPT: &str = r#"(() => {
    const route = location.pathname.split('/')[1];
    if (!['p', 'reel', 'reels', 'tv', 'stories'].includes(route)) return [];
    const visible = node => {
        const rect = node.getBoundingClientRect();
        return rect.width >= 120 && rect.height >= 120 &&
            rect.bottom > 0 && rect.top < innerHeight && rect.right > 0 && rect.left < innerWidth;
    };
    if (route === 'stories') {
        const video = [...document.querySelectorAll('video')].find(item => visible(item) && !item.paused)
            || [...document.querySelectorAll('video')].find(visible);
        const source = video || [...document.querySelectorAll('main img')].find(visible);
        if (!source?.currentSrc) return [];
        const container = video?.closest('[role="dialog"], article, section, main');
        const playing = [...(container?.querySelectorAll('audio') || [])].filter(item => !item.paused && item.currentSrc);
        return [{ url: source.currentSrc, video: !!video,
            audio_url: video && playing.length === 1 ? playing[0].currentSrc : null }];
    }
    const container = [...document.querySelectorAll('main article, main section')]
        .find(node => node.querySelector('img, video') && visible(node)) || document.querySelector('main');
    if (!container) return [];
    const results = new Map();
    for (const item of container.querySelectorAll('img, video')) {
        if (results.size >= 10) break;
        if (!visible(item) || !item.currentSrc || item.currentSrc.length > 8192) continue;
        results.set(item.currentSrc, { url: item.currentSrc, video: item.tagName === 'VIDEO' });
    }
    return [...results.values()];
})()"#;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::process::{Command, Stdio};

    #[test]
    fn protected_routes_and_media_have_exact_origin_boundaries() {
        assert_eq!(
            thread_id("https://www.instagram.com/%64irect/t/%34%32/").as_deref(),
            Some("42")
        );
        assert!(thread_id("https://instagram.com.example.org/direct/t/42/").is_none());
        assert!(thread_id("https://instagram.com/direct/t/a%22/").is_none());
        assert!(is_post_route("https://www.instagram.com/reel/abc/"));
        assert!(!is_post_route("https://www.instagram.com/direct/t/42/"));
        let item: DisplayedMedia =
            serde_json::from_str(r#"{"url":"https://s.cdninstagram.com/media","video":true}"#)
                .unwrap();
        assert!(item.video);
        assert!(item.audio_url.is_none());
        assert!(crate::vault::downloads::is_displayed_media_url(&item.url));
        assert!(!crate::vault::downloads::is_displayed_media_url(
            "https://cdninstagram.com.attacker.test/file"
        ));
    }

    #[test]
    fn followers_import_validates_export_shape() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("following.json");
        std::fs::write(
            &file,
            r#"{"relationships_following":[{"title":"example.user","string_list_data":[]}]}"#,
        )
        .unwrap();
        let lang = crate::core::config::Language::default();
        assert_eq!(
            read_followers_file(&file, true, lang).unwrap(),
            ["example.user"]
        );
        assert!(read_followers_file(&file, false, lang).is_err());
        assert!(profile_url("../direct/inbox").is_none());
        assert!(is_story_route(
            "https://www.instagram.com/stories/visible/42/"
        ));
        assert!(!is_story_route("https://www.instagram.com/direct/t/42/"));
    }

    #[test]
    fn shared_privacy_script_blocks_receipts_and_conceals_protected_threads() {
        let mut config = AppConfig {
            locked_chats: vec!["42".to_owned()],
            ..AppConfig::default()
        };
        apply_privacy(
            &mut config,
            &BTreeMap::from([("ghost_direct".to_owned(), true)]),
        );
        assert!(privacy_options(&config)["ghost_direct"]);
        config.manual_mark_read = true;
        let Ok(mut node) = Command::new("node")
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        else {
            return;
        };
        let mut input = node.stdin.take().unwrap();
        input
            .write_all(
                br#"
const assert = require('node:assert/strict');
globalThis.window = globalThis;
globalThis.location = new URL('https://www.instagram.com/direct/inbox/');
globalThis.history = { pushState(_, __, url) { globalThis.location = new URL(url, location); } };
globalThis.addEventListener = () => {};
globalThis.MutationObserver = class { observe() {} };
const events = [];
globalThis.ipc = { postMessage: value => events.push(value) };
const sent = [];
globalThis.fetch = async url => { sent.push(url); return new Response('network'); };
globalThis.XMLHttpRequest = class { open() {} setRequestHeader() {} send() {} };
globalThis.WebSocket = class {
  constructor() { this.url = 'wss://gateway.instagram.com/ws'; }
  send(value) { sent.push(value); }
};
const css = new Map();
globalThis.document = { documentElement: { style: {
  getPropertyValue: name => css.get(name) || '', getPropertyPriority: () => '',
  setProperty: (name, value) => css.set(name, value)
}} };
"#,
            )
            .unwrap();
        writeln!(
            input,
            "{}",
            privacy_script(
                &config,
                false,
                false,
                "test",
                None,
                Some(&ReceiptGrant {
                    thread: "73".to_owned(),
                    expires_ms: u64::MAX,
                })
            )
        )
        .unwrap();
        writeln!(input, "const collectMedia = () => {MEDIA_SCRIPT};").unwrap();
        input
            .write_all(
                br#"
(async () => {
  await fetch('/api/graphql/', { method: 'POST', body: 'mark_thread_seen=true' });
  await fetch('/api/graphql/', { method: 'POST', body: 'load_threads=true' });
  const socket = new WebSocket();
  socket.send(new TextEncoder().encode('read_receipt'));
  socket.send('ordinary_message');
  assert.deepEqual(sent, ['/api/graphql/', 'ordinary_message']);
  history.pushState({}, '', '/direct/t/42/');
  assert.equal(css.get('visibility'), 'hidden');
  assert.deepEqual(events, ['test:chat:42']);
  history.pushState({}, '', '/direct/inbox/');
  assert.equal(css.get('visibility'), '');
  history.pushState({}, '', '/direct/t/73/');
  await fetch('/api/graphql/', { method: 'POST', body: 'mark_thread_seen=true&variables=%7B%22thread_id%22%3A%2273%22%7D' });
  await fetch('/api/graphql/', { method: 'POST', body: 'mark_thread_seen=true&thread_id=74' });
  await fetch('/api/graphql/', { method: 'POST', body: 'mark_thread_seen=true&thread_id=73&thread_id=74' });
  socket.send('read_receipt thread_id=73');
  socket.send('read_receipt thread_id=74');
  assert.deepEqual(sent, ['/api/graphql/', 'ordinary_message', '/api/graphql/', 'read_receipt thread_id=73']);
  history.pushState({}, '', '/direct/t/74/');
  socket.send('read_receipt thread_id=73');
  assert.equal(sent.length, 4);
  location = new URL('https://www.instagram.com/stories/user/42/');
  globalThis.innerWidth = 900;
  globalThis.innerHeight = 900;
  const audio = { paused: false, currentSrc: 'https://s.cdninstagram.com/sound' };
  const video = { paused: false, currentSrc: 'https://s.cdninstagram.com/story',
    getBoundingClientRect: () => ({ width: 500, height: 500, top: 0, left: 0, bottom: 500, right: 500 }),
    closest: () => ({ querySelectorAll: () => [audio] }) };
  document.querySelectorAll = () => [video];
  assert.deepEqual(collectMedia(), [{ url: video.currentSrc, video: true, audio_url: audio.currentSrc }]);
})().catch(error => { console.error(error); process.exitCode = 1; });
"#,
            )
            .unwrap();
        drop(input);
        let result = node.wait_with_output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}
