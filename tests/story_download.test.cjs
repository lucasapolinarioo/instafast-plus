const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { test } = require('node:test');

// Exercise the story download resolver without logging in to Instagram.
// Regression: with N stories the resolver used to always return the user's
// LAST registered story item instead of the one currently being viewed.
const template = readFileSync(require('node:path').join(__dirname, '../src/mods/js_end.rs'), 'utf8');

function sliceBetween(startMarker, endMarker) {
  const start = template.indexOf(startMarker);
  assert.notEqual(start, -1, 'missing ' + startMarker);
  const end = template.indexOf(endMarker, start);
  assert.notEqual(end, -1, 'missing ' + endMarker);
  return template.slice(start, end).replaceAll('{{', '{').replaceAll('}}', '}');
}

const body = [
  sliceBetween('  function storyPkMatches', '  function resolveRegistryStoryOpen'),
  sliceBetween('  function resolveRegistryStoryOpen', '  async function resolveActiveStoryMedia'),
  sliceBetween('  async function resolveActiveStoryMedia', '  function isArticleCarousel'),
  sliceBetween('  function pickLargestVisibleImage', '  function extractShortcodeFromElement'),
  sliceBetween('  function resolveBestMediaUrl', '  function isDownloadEnabledForType'),
].join('\n') + '\nreturn resolveActiveStoryMedia;';

function build({ registryEntries = [], pathname = '/', videos = [], images = [], fetchImpl }) {
  const registry = new Map(registryEntries);
  const env = {
    window: { __instafastMediaRegistry: registry, innerHeight: 900, innerWidth: 1200 },
    location: { pathname },
    document: {
      querySelectorAll: (sel) => (sel === 'video' ? videos : sel === 'img' ? images : []),
    },
    fetch: fetchImpl || (() => Promise.resolve({ ok: false })),
    cfg: () => ({ download_max_resolution: false }),
    igApiHeaders: () => ({}),
  };
  const resolve = new Function(
    'window', 'location', 'document', 'fetch', 'cfg', 'igApiHeaders', body,
  )(env.window, env.location, env.document, env.fetch, env.cfg, env.igApiHeaders);
  return { registry, resolve };
}

function media(tagName, src, { width = 400, height = 700 } = {}) {
  return {
    tagName,
    src,
    currentSrc: src,
    srcset: '',
    getAttribute: () => null,
    querySelector: () => null,
    getBoundingClientRect: () => ({ width, height, top: 0, bottom: height, left: 0, right: width }),
  };
}

// Tray/reels_media responses as Instagram returns them for a user with 4 active
// stories (oldest -> newest), as they would be registered by walkJsonForMediaRegistry.
const trayIntercepted = (username) => [
  ['story:23402', { videoUrl: 'https://cdn/story_1.mp4', imageUrl: null, audioUrl: null, username }],
  ['story:23403', { videoUrl: 'https://cdn/story_2.mp4', imageUrl: null, audioUrl: null, username }],
  ['story:23404', { videoUrl: null, imageUrl: 'https://cdn/story_3.jpg', audioUrl: 'https://cdn/song.m4a', username }],
  ['story:23405', { videoUrl: 'https://cdn/story_4.mp4', imageUrl: null, audioUrl: null, username }],
  // Bare pk keys are also registered for every media item.
  ['23402', { videoUrl: 'https://cdn/story_1.mp4', imageUrl: null, audioUrl: null, username }],
  ['23403', { videoUrl: 'https://cdn/story_2.mp4', imageUrl: null, audioUrl: null, username }],
  ['23404', { videoUrl: null, imageUrl: 'https://cdn/story_3.jpg', audioUrl: 'https://cdn/song.m4a', username }],
  ['23405', { videoUrl: 'https://cdn/story_4.mp4', imageUrl: null, audioUrl: null, username }],
  // Legacy per-user entry: overwritten by the last processed item (the newest).
  [username + ':story', { videoUrl: 'https://cdn/story_4.mp4', imageUrl: null, audioUrl: null, username }],
];

const reelsMediaFetch = async (url) => {
  if (url.includes('web_profile_info')) {
    return { ok: true, json: async () => ({ data: { user: { id: '111' } } }) };
  }
  if (url.includes('reels_media')) {
    return {
      ok: true,
      json: async () => ({
        reels: {
          '111': {
            items: [
              { pk: 23402, video_versions: [{ url: 'https://cdn/story_1.mp4' }] },
              { pk: 23403, video_versions: [{ url: 'https://cdn/story_2.mp4' }] },
              {
                pk: 23404,
                image_versions2: { candidates: [{ url: 'https://cdn/story_3.jpg' }] },
                story_music_stickers: [{ music_asset_info: { progressive_download_url: 'https://cdn/song.m4a' } }],
              },
              { pk: 23405, video_versions: [{ url: 'https://cdn/story_4.mp4' }] },
            ],
          },
        },
      }),
    };
  }
  return { ok: false };
};

test('downloads the story segment currently being viewed, not the newest one', async () => {
  const { resolve } = build({ registryEntries: trayIntercepted('alice'), pathname: '/stories/alice/23403/' });
  const res = await resolve(false);
  assert.equal(res.url, 'https://cdn/story_2.mp4');
  assert.equal(res.mediaType, 'story');
  assert.equal(res.username, 'alice');
  assert.equal(res.source, 'registry_pk');
});

test('downloads story + music for the current segment even for photo stories', async () => {
  const { resolve } = build({ registryEntries: trayIntercepted('alice'), pathname: '/stories/alice/23404/' });
  const res = await resolve(true);
  assert.equal(res.url, 'https://cdn/story_3.jpg');
  assert.equal(res.audioUrl, 'https://cdn/song.m4a');
  assert.equal(res.mediaType, 'story_music');
  assert.equal(res.source, 'registry_pk');
});

test('falls back to reels_media and matches the viewed story pk when the registry is cold', async () => {
  const { resolve } = build({ pathname: '/stories/alice/23404/', fetchImpl: reelsMediaFetch });
  const res = await resolve(false);
  assert.equal(res.url, 'https://cdn/story_3.jpg');
  assert.equal(res.source, 'api');
});

test('matches pks that lost precision as JSON numbers above 2^53', async () => {
  // A real 19-digit pk is not representable as a JS number: JSON.parse rounds
  // it, so String(pk) from the API differs from the exact pk in the URL.
  const urlPk = '3021839485930485958';
  const fetchImpl = async (url) => {
    if (url.includes('web_profile_info')) {
      return { ok: true, json: async () => ({ data: { user: { id: '111' } } }) };
    }
    if (url.includes('reels_media')) {
      return {
        ok: true,
        json: async () => ({
          reels: {
            '111': {
              items: [
                { pk: 3021839485930485958, video_versions: [{ url: 'https://cdn/story_1.mp4' }] },
              ],
            },
          },
        }),
      };
    }
    return { ok: false };
  };
  const { resolve } = build({ pathname: '/stories/alice/' + urlPk + '/', fetchImpl });
  const res = await resolve(false);
  assert.equal(res.url, 'https://cdn/story_1.mp4');
  assert.equal(res.source, 'api');
});

test('without a pk match, downloads the first unseen story regardless of items order', async () => {
  // Ghost mode keeps the seen timestamp stale, so the viewer opens on the
  // oldest unseen item; taken_at must decide, never the array order.
  const fetchImpl = async (url) => {
    if (url.includes('web_profile_info')) {
      return { ok: true, json: async () => ({ data: { user: { id: '111' } } }) };
    }
    if (url.includes('reels_media')) {
      return {
        ok: true,
        json: async () => ({
          reels: {
            '111': {
              seen: 250,
              items: [
                { pk: '4', taken_at: 400, video_versions: [{ url: 'https://cdn/story_newest.mp4' }] },
                { pk: '1', taken_at: 100, video_versions: [{ url: 'https://cdn/story_seen_1.mp4' }] },
                { pk: '3', taken_at: 300, video_versions: [{ url: 'https://cdn/story_unseen_first.mp4' }] },
                { pk: '2', taken_at: 200, video_versions: [{ url: 'https://cdn/story_seen_2.mp4' }] },
              ],
            },
          },
        }),
      };
    }
    return { ok: false };
  };
  const { resolve } = build({ pathname: '/stories/alice/', fetchImpl });
  const res = await resolve(false);
  assert.equal(res.url, 'https://cdn/story_unseen_first.mp4');
  assert.equal(res.source, 'api');
});

// Registry entries carrying taken_at + the reel's seen timestamp, as the
// media-registry walk stores them from tray / reels_media responses.
const registryWithTaken = (username, seen) => {
  const entries = [
    ['story:301', { videoUrl: 'https://cdn/story_1.mp4', imageUrl: null, audioUrl: null, username, mediaType: 'story', takenAt: 100 }],
    ['story:302', { videoUrl: 'https://cdn/story_2.mp4', imageUrl: null, audioUrl: null, username, mediaType: 'story', takenAt: 200 }],
    ['story:303', { videoUrl: 'https://cdn/story_3.mp4', imageUrl: null, audioUrl: null, username, mediaType: 'story', takenAt: 300 }],
    ['story:304', { videoUrl: 'https://cdn/story_4.mp4', imageUrl: null, audioUrl: null, username, mediaType: 'story', takenAt: 400 }],
  ];
  if (seen !== null) entries.unshift([username + ':reel_seen', seen]);
  return entries;
};

test('resolves the reel opening story from the registry for pk-less URLs', async () => {
  // Stories 1-2 already seen: the viewer opens on story 3 (oldest unseen).
  const { resolve } = build({ registryEntries: registryWithTaken('alice', 250), pathname: '/stories/alice/' });
  const res = await resolve(false);
  assert.equal(res.url, 'https://cdn/story_3.mp4');
  assert.equal(res.source, 'registry_open');
});

test('when every story was already seen, the viewer reopens at the oldest one', async () => {
  const { resolve } = build({ registryEntries: registryWithTaken('alice', 500), pathname: '/stories/alice/' });
  const res = await resolve(false);
  assert.equal(res.url, 'https://cdn/story_1.mp4');
  assert.equal(res.source, 'registry_open');
});

test('api fallback also reopens at the oldest story when everything was seen', async () => {
  const fetchImpl = async (url) => {
    if (url.includes('web_profile_info')) {
      return { ok: true, json: async () => ({ data: { user: { id: '111' } } }) };
    }
    if (url.includes('reels_media')) {
      return {
        ok: true,
        json: async () => ({
          reels: {
            '111': {
              seen: 500,
              items: [
                { pk: '301', taken_at: 100, video_versions: [{ url: 'https://cdn/story_1.mp4' }] },
                { pk: '304', taken_at: 400, video_versions: [{ url: 'https://cdn/story_4.mp4' }] },
              ],
            },
          },
        }),
      };
    }
    return { ok: false };
  };
  const { resolve } = build({ pathname: '/stories/alice/', fetchImpl });
  const res = await resolve(false);
  assert.equal(res.url, 'https://cdn/story_1.mp4');
  assert.equal(res.source, 'api');
});

test('keeps the username-registry fallback when the URL has no story pk', async () => {
  const { resolve } = build({ registryEntries: trayIntercepted('alice'), pathname: '/stories/alice/' });
  const res = await resolve(false);
  assert.equal(res.url, 'https://cdn/story_4.mp4');
  assert.equal(res.source, 'registry_user');
});

test('prefers the visible story image for plain photo story downloads', async () => {
  const { resolve } = build({
    registryEntries: trayIntercepted('alice'),
    pathname: '/stories/alice/23404/',
    images: [media('IMG', 'https://cdn/story_3.jpg')],
  });
  const res = await resolve(false);
  assert.equal(res.url, 'https://cdn/story_3.jpg');
  assert.equal(res.source, 'dom_image');
});

test('does not resolve highlight routes as user stories', async () => {
  const { resolve } = build({ registryEntries: trayIntercepted('alice'), pathname: '/stories/highlights/23404/' });
  const res = await resolve(false);
  assert.equal(res, null);
});
