const $ = (selector) => document.querySelector(selector);
const $$ = (selector) => [...document.querySelectorAll(selector)];

const ui = {
  page: 'home',
  section: 0,
  index: 0,
  area: 'content',
  navIndex: 0,
  videos: [],
  games: [],
  installedGames: [],
  uninstalledGames: [],
  watching: { available: false, continueWatching: [], recommended: [], continueTotal: 0, recommendedTotal: 0, error: null },
  status: { source: 'linux', android: { connected: false, playback: 'offline' }, selectedVideo: null, selectedGame: null },
  pending: false,
  lastSource: null,
  search: { open: false, results: [], index: 0 },
};

const pageOrder = ['home', 'watching', 'gaming', 'iptv'];
const iptvUi = () => window.RelayIptv || null;
const sourceLabels = { linux: 'LINUX', android: 'ANDROID TV', steam: 'STEAM' };

/* Synthesized TV interface sounds. No audio files: short retro-future blips,
   filtered noise swishes and tuned chimes generated through Web Audio. */
const sfx = (() => {
  let ctx = null;
  let master = null;
  let enabled = true;
  let blocked = false;
  try { enabled = localStorage.getItem('relay-sfx') !== 'off'; } catch {}

  function updateButton() {
    const button = $('#sound-toggle');
    if (!button) return;
    button.classList.toggle('off', !enabled);
    button.classList.toggle('blocked', enabled && blocked);
    button.textContent = !enabled ? '♪ SOUND OFF' : blocked ? '♪ ENABLE SOUND' : '♪ SOUND ON';
  }

  function ensure() {
    if (ctx) return ctx;
    const AudioCtor = window.AudioContext || window.webkitAudioContext;
    if (!AudioCtor) return null;
    ctx = new AudioCtor();
    master = ctx.createGain();
    master.gain.value = 0.58;
    const compressor = ctx.createDynamicsCompressor();
    compressor.threshold.value = -14;
    compressor.knee.value = 16;
    compressor.ratio.value = 5;
    master.connect(compressor).connect(ctx.destination);
    return ctx;
  }

  function unlock() {
    if (!enabled) return;
    const audio = ensure();
    if (!audio) return;
    audio.resume().then(() => {
      blocked = false;
      updateButton();
    }).catch(() => {
      blocked = true;
      updateButton();
    });
  }

  function ready() {
    if (!enabled) return null;
    const audio = ensure();
    if (!audio) return null;
    if (audio.state !== 'running') {
      audio.resume().then(() => { blocked = false; updateButton(); }).catch(() => {});
      blocked = true;
      updateButton();
      return null;
    }
    blocked = false;
    return audio;
  }

  function tone({ freq, end = freq, dur = 0.08, type = 'triangle', gain = 0.05, delay = 0 }) {
    const audio = ready();
    if (!audio) return;
    const start = audio.currentTime + delay;
    const osc = audio.createOscillator();
    const envelope = audio.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(freq, start);
    if (end !== freq) osc.frequency.exponentialRampToValueAtTime(Math.max(20, end), start + dur);
    envelope.gain.setValueAtTime(0.0001, start);
    envelope.gain.exponentialRampToValueAtTime(gain, start + Math.min(0.012, dur / 3));
    envelope.gain.exponentialRampToValueAtTime(0.0001, start + dur);
    osc.connect(envelope).connect(master);
    osc.start(start);
    osc.stop(start + dur + 0.02);
  }

  function noise({ dur = 0.16, gain = 0.035, delay = 0, from = 500, to = 2400, q = 1.1 }) {
    const audio = ready();
    if (!audio) return;
    const start = audio.currentTime + delay;
    const length = Math.max(1, Math.floor(audio.sampleRate * dur));
    const buffer = audio.createBuffer(1, length, audio.sampleRate);
    const data = buffer.getChannelData(0);
    for (let i = 0; i < length; i++) data[i] = Math.random() * 2 - 1;
    const source = audio.createBufferSource();
    source.buffer = buffer;
    const filter = audio.createBiquadFilter();
    filter.type = 'bandpass';
    filter.Q.value = q;
    filter.frequency.setValueAtTime(from, start);
    filter.frequency.exponentialRampToValueAtTime(to, start + dur);
    const envelope = audio.createGain();
    envelope.gain.setValueAtTime(0.0001, start);
    envelope.gain.exponentialRampToValueAtTime(gain, start + Math.min(0.018, dur / 3));
    envelope.gain.exponentialRampToValueAtTime(0.0001, start + dur);
    source.connect(filter).connect(envelope).connect(master);
    source.start(start);
    source.stop(start + dur + 0.02);
  }

  return {
    unlock,
    updateButton,
    toggle() {
      if (enabled && blocked) {
        // First click on "ENABLE SOUND" unlocks audio without turning it off.
        unlock();
        setTimeout(() => {
          tone({ freq: 660, end: 990, dur: 0.08, gain: 0.045 });
          tone({ freq: 1320, dur: 0.09, gain: 0.03, delay: 0.055 });
        }, 80);
        return;
      }
      enabled = !enabled;
      blocked = false;
      try { localStorage.setItem('relay-sfx', enabled ? 'on' : 'off'); } catch {}
      updateButton();
      if (enabled) {
        unlock();
        tone({ freq: 660, end: 990, dur: 0.08, gain: 0.045 });
        tone({ freq: 1320, dur: 0.09, gain: 0.03, delay: 0.055 });
      }
    },
    move() {
      tone({ freq: 560, end: 720, dur: 0.038, gain: 0.034 });
      tone({ freq: 1280, dur: 0.022, type: 'sine', gain: 0.016, delay: 0.004 });
    },
    navTick() {
      tone({ freq: 880, end: 990, dur: 0.05, gain: 0.035 });
      tone({ freq: 1320, dur: 0.045, gain: 0.024, delay: 0.03 });
    },
    navIn() {
      tone({ freq: 430, end: 880, dur: 0.075, gain: 0.035 });
      tone({ freq: 1320, dur: 0.07, gain: 0.03, delay: 0.055 });
    },
    navOut() {
      tone({ freq: 860, end: 480, dur: 0.075, gain: 0.034 });
      tone({ freq: 720, dur: 0.05, gain: 0.024, delay: 0.055 });
    },
    switch() {
      noise({ dur: 0.13, gain: 0.03, from: 450, to: 2600 });
      [523.25, 783.99, 1046.5].forEach((freq, index) => {
        tone({ freq, dur: 0.14, type: 'triangle', gain: 0.03, delay: 0.015 + index * 0.04 });
      });
    },
    confirm() {
      tone({ freq: 587.33, dur: 0.045, type: 'square', gain: 0.022 });
      tone({ freq: 880, dur: 0.075, gain: 0.045, delay: 0.025 });
      tone({ freq: 1318.5, dur: 0.12, type: 'sine', gain: 0.036, delay: 0.072 });
    },
    back() {
      tone({ freq: 720, end: 330, dur: 0.11, gain: 0.042 });
      tone({ freq: 144, dur: 0.075, type: 'sine', gain: 0.035, delay: 0.02 });
    },
    deny() {
      tone({ freq: 135, end: 105, dur: 0.075, type: 'square', gain: 0.02 });
      tone({ freq: 82, dur: 0.06, type: 'sine', gain: 0.028, delay: 0.012 });
    },
    error() {
      tone({ freq: 220, end: 105, dur: 0.2, type: 'sawtooth', gain: 0.03 });
      tone({ freq: 160, end: 80, dur: 0.22, type: 'square', gain: 0.018, delay: 0.025 });
    },
  };
})();

async function request(url, options) {
  const response = await fetch(url, options);
  const body = await response.json();
  if (!response.ok) throw new Error(body.error || `Request failed (${response.status})`);
  return body;
}

function setMessage(text) {
  $('#message').textContent = text;
}

function formatPosition(milliseconds) {
  if (!Number.isFinite(milliseconds)) return '--:--';
  const totalSeconds = Math.max(0, Math.floor(milliseconds / 1000));
  return `${String(Math.floor(totalSeconds / 60)).padStart(2, '0')}:${String(totalSeconds % 60).padStart(2, '0')}`;
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function fallbackImage(fallbackUrl, label) {
  const wrapper = el('div', 'card-fallback', label.slice(0, 2).toUpperCase());
  wrapper.dataset.fallback = 'true';
  return wrapper;
}

function coverImage(src, fallbackSrc, label, lazy = false) {
  if (!src) return fallbackImage(fallbackSrc, label);
  const image = el('img');
  image.alt = '';
  image.decoding = 'async';
  image.loading = lazy ? 'lazy' : 'eager';
  if (lazy) image.fetchPriority = 'low';
  image.src = src;
  image.addEventListener('error', () => {
    if (fallbackSrc && image.dataset.usedFallback !== '1') {
      image.dataset.usedFallback = '1';
      image.src = fallbackSrc;
      return;
    }
    image.replaceWith(fallbackImage(fallbackSrc, label));
  });
  return image;
}

function getInputItems() {
  return [
    { type: 'input', id: 'linux', title: 'LINUX TV UI', subtitle: 'LOCAL SHELL · HDMI 1' },
    { type: 'input', id: 'android', title: 'ANDROID TV', subtitle: 'YOUTUBE · DEEP LINK · HDMI 2' },
    { type: 'input', id: 'steam', title: 'STEAM', subtitle: 'BIG PICTURE · LOCAL CLIENT' },
  ];
}

function getHomeGameItems() {
  const items = ui.installedGames.slice(0, 5);
  // A 2:3 Big Picture tile fills the sixth column and keeps the poster row balanced.
  if (items.length && items.length < 6) items.push({ type: 'bigpicture', id: 'steam-bigpicture', name: 'Steam Big Picture' });
  return items;
}

function getWatchingSections() {
  const api = ui.watching;
  if (!api.available || (!api.continueWatching.length && !api.recommended.length)) {
    return [{ type: 'videos', title: 'Watching', count: `${String(ui.videos.length).padStart(2, '0')} ITEMS`, items: ui.videos }];
  }
  const sections = [];
  if (api.continueWatching.length) {
    sections.push({
      type: 'api',
      title: 'Continue watching',
      count: `${String(api.continueTotal).padStart(2, '0')} ITEMS`,
      items: api.continueWatching.slice(0, 36),
    });
  }
  if (api.recommended.length) {
    sections.push({
      type: 'api',
      title: 'Recommended',
      count: `${String(api.recommendedTotal).padStart(2, '0')} ITEMS`,
      items: api.recommended.slice(0, 24),
    });
  }
  return sections;
}

function getSections() {
  // IPTV renders and navigates itself (windowed channel list handled by iptv.js).
  if (ui.page === 'iptv') return [];
  if (ui.page === 'home') {
    const hasContinue = ui.watching.available && ui.watching.continueWatching.length > 0;
    const hasRecommended = ui.watching.available && ui.watching.recommended.length > 0;
    return [
      hasContinue
        ? { type: 'api', title: 'Continue watching', count: `${String(ui.watching.continueTotal).padStart(2, '0')} ITEMS`, items: ui.watching.continueWatching.slice(0, 3) }
        : { type: 'videos', title: 'Continue watching', count: `${String(ui.videos.length).padStart(2, '0')} ITEMS`, items: ui.videos },
      ...(hasRecommended ? [{
        type: 'api', variant: 'recommend', title: 'Recommended',
        count: `${String(ui.watching.recommendedTotal).padStart(2, '0')} ITEMS`,
        items: ui.watching.recommended.slice(0, 6),
      }] : []),
      { type: 'games', title: 'Steam library', count: `${String(ui.installedGames.length).padStart(2, '0')} INSTALLED`, items: getHomeGameItems() },
      { type: 'inputs', title: 'Inputs', count: '03 SOURCES', items: getInputItems() },
    ];
  }
  if (ui.page === 'watching') {
    return getWatchingSections();
  }
  return [
    { type: 'installed', title: 'Installed', count: `${String(ui.installedGames.length).padStart(2, '0')} READY`, items: ui.installedGames },
    { type: 'uninstalled', title: 'Not installed', count: `${String(ui.uninstalledGames.length).padStart(2, '0')} IN LIBRARY`, items: ui.uninstalledGames },
  ];
}

function sectionItems(sectionIndex) {
  return getSections()[sectionIndex]?.items || [];
}

function buildVideoCard(video, sectionIndex, index, rowType) {
  const card = el('button', 'card video-card');
  card.type = 'button';
  card.dataset.section = String(sectionIndex);
  card.dataset.index = String(index);
  card.setAttribute('aria-label', `Play ${video.title} on Android TV`);

  const media = el('div', 'card-media');
  media.append(coverImage(video.thumbnail, video.thumbnailFallback, video.title));
  media.append(el('span', 'source-badge video', rowType === 'watching' ? 'YouTube TV' : 'YouTube'));
  media.append(el('span', 'card-tag', index === 0 ? '4K UHD' : 'OFFICIAL'));
  media.append(el('span', 'play-orb'));

  const copy = el('div', 'card-copy');
  copy.append(el('h3', '', video.title));
  copy.append(el('p', '', video.subtitle));
  media.append(copy);
  media.append(el('span', `card-progress ${index % 2 ? 'short' : 'long'}`));
  card.append(media);
  bindCard(card, sectionIndex, index);
  return card;
}

function buildApiCard(item, sectionIndex, index, rowMode = false) {
  const card = el('button', `card video-card api-card${rowMode ? ' row-card' : ''}`);
  card.type = 'button';
  card.dataset.section = String(sectionIndex);
  card.dataset.index = String(index);
  card.setAttribute('aria-label', `Play ${item.title} on ${item.provider}`);

  const media = el('div', 'card-media');
  const image = item.artwork?.thumbnail || item.artwork?.backdrop || null;
  media.append(coverImage(image, null, item.title, rowMode));
  const badge = el('span', 'source-badge api', String(item.provider || 'TV').slice(0, 16));
  media.append(badge);
  const tagText = item.badges?.[0] || (item.progress ? `${Math.round(item.progress.percent || 0)}%` : 'FOR YOU');
  if (tagText) media.append(el('span', 'card-tag', String(tagText).slice(0, 20)));
  media.append(el('span', 'play-orb'));

  const copy = el('div', 'card-copy');
  copy.append(el('h3', '', item.title));
  copy.append(el('p', '', item.subtitle || item.provider || ''));
  media.append(copy);

  if (item.progress && Number.isFinite(item.progress.percent)) {
    const progress = el('span', 'card-progress');
    progress.style.width = `${Math.max(4, Math.min(100, item.progress.percent))}%`;
    media.append(progress);
  }
  card.append(media);
  bindCard(card, sectionIndex, index);
  return card;
}

function buildHomeGameCard(game, sectionIndex, index) {
  if (game.type === 'bigpicture') {
    const card = el('button', 'card game-card bigpicture-card');
    card.type = 'button';
    card.dataset.section = String(sectionIndex);
    card.dataset.index = String(index);
    card.setAttribute('aria-label', 'Open Steam Big Picture');
    const media = el('div', 'card-media');
    const art = el('div', 'bigpicture-art');
    art.append(el('small', '', 'OPEN CLIENT'), el('strong', '', 'STEAM'), el('b', '', 'BIG PICTURE'));
    media.append(art, el('span', 'card-tag', 'SYSTEM'));
    media.append(el('span', 'play-orb'));
    const copy = el('div', 'card-copy');
    copy.append(el('h3', '', game.name), el('p', '', 'CONSOLE MODE · STEAM URL'));
    media.append(copy);
    card.append(media);
    bindCard(card, sectionIndex, index);
    return card;
  }

  const card = el('button', 'card game-card');
  card.type = 'button';
  card.dataset.section = String(sectionIndex);
  card.dataset.index = String(index);
  card.setAttribute('aria-label', `Launch ${game.name} on Steam`);
  const media = el('div', 'card-media');
  media.append(coverImage(game.artwork, game.artworkFallback, game.name));
  media.append(el('span', 'source-badge steam', 'Steam'));
  media.append(el('span', 'card-tag', 'INSTALLED'));
  media.append(el('span', 'play-orb'));
  const copy = el('div', 'card-copy');
  copy.append(el('h3', '', game.name));
  copy.append(el('p', '', `APP ${game.appid}`));
  media.append(copy);
  card.append(media);
  bindCard(card, sectionIndex, index);
  return card;
}

function buildInputCard(input, sectionIndex, index) {
  const active = ui.status.source === input.id;
  const card = el('button', `input-card${active ? ' active' : ''}`);
  card.type = 'button';
  card.dataset.section = String(sectionIndex);
  card.dataset.dataset = 'input';
  card.dataset.index = String(index);
  card.dataset.input = input.id;
  card.setAttribute('aria-label', `Switch input to ${input.title}`);
  card.append(el('span', 'input-icon'));
  const copy = el('span', 'input-copy');
  copy.append(el('strong', '', input.title));
  copy.append(el('small', '', input.subtitle));
  card.append(copy);
  card.append(el('span', 'input-state', active ? '● ACTIVE' : 'AVAILABLE'));
  bindCard(card, sectionIndex, index);
  return card;
}

function buildPosterCard(game, sectionIndex, index, isInstalled) {
  const card = el('button', 'card poster-card');
  card.type = 'button';
  card.dataset.section = String(sectionIndex);
  card.dataset.index = String(index);
  card.setAttribute('aria-label', isInstalled ? `Launch ${game.name} on Steam` : `${game.name} · not installed`);
  const media = el('div', 'card-media');
  // Uninstalled grids can contain dozens of games. Use the 1x cover and load only
  // cards near the viewport so image decoding cannot block controller input.
  const coverUrl = isInstalled ? game.artwork : game.artwork.replace('_2x.jpg', '.jpg');
  media.append(coverImage(coverUrl, game.artworkFallback, game.name, !isInstalled));
  media.append(el('span', 'source-badge steam', 'Steam'));
  media.append(el('span', 'card-tag', isInstalled ? 'INSTALLED' : 'NOT INSTALLED'));
  if (isInstalled) media.append(el('span', 'play-orb'));
  const copy = el('div', 'card-copy');
  copy.append(el('h3', '', game.name));
  copy.append(el('p', '', `STEAM · ${game.appid}${isInstalled ? ' · READY' : ' · LIBRARY'}`));
  media.append(copy);
  card.append(media);
  bindCard(card, sectionIndex, index);
  return card;
}

function bindCard(card, sectionIndex, index) {
  card.addEventListener('mouseenter', () => select(sectionIndex, index, false));
  card.addEventListener('focus', () => select(sectionIndex, index, false));
  card.addEventListener('click', () => {
    select(sectionIndex, index, false);
    activateCurrent();
  });
}

function buildRowHeading(title, count) {
  const heading = el('div', 'row-heading');
  heading.append(el('h2', '', title), el('span', '', count));
  return heading;
}

function renderHome() {
  const page = el('div', 'home-page');
  getSections().forEach((section, sectionIndex) => {
    const group = el('section', `home-section section-${section.type}${section.variant ? ` variant-${section.variant}` : ''}`);
    group.append(buildRowHeading(section.title, section.count));
    const row = el('div',
      section.variant === 'recommend' ? 'recommend-grid'
        : (section.type === 'videos' || section.type === 'api') ? 'video-grid'
          : section.type === 'games' ? 'game-row' : 'input-row');
    section.items.forEach((item, index) => {
      if (section.type === 'videos') row.append(buildVideoCard(item, sectionIndex, index, section.type));
      if (section.type === 'api') row.append(buildApiCard(item, sectionIndex, index, section.variant === 'recommend'));
      if (section.type === 'games') row.append(buildHomeGameCard(item, sectionIndex, index));
      if (section.type === 'inputs') row.append(buildInputCard(item, sectionIndex, index));
    });
    group.append(row);
    page.append(group);
  });
  $('#content').append(page);
}

function renderWatching() {
  const sections = getWatchingSections();
  const api = ui.watching;
  const wrap = el('div', 'watching-page');
  const heading = el('div', 'page-heading');
  const sourceLabel = String(api.apiUrl || '').includes('8788') ? 'GTV EMULATOR' : 'PHYSICAL TV';
  const headingMeta = api.available
    ? `${String(api.continueTotal).padStart(2, '0')} CONTINUE · ${String(api.recommendedTotal).padStart(2, '0')} RECOMMENDED · ${sourceLabel}`
    : 'LAUNCHER API OFFLINE · LOCAL FALLBACK';
  heading.append(el('h1', '', 'Watching'), el('span', '', headingMeta));
  wrap.append(heading);

  if (api.available && sections.every((section) => !section.items.length)) {
    wrap.append(el('div', 'library-empty', 'Launcher returned no Watching rows yet. Open apps on the TV to populate Continue watching and Recommended.'));
  }

  sections.forEach((section, sectionIndex) => {
    const group = el('section', `watching-section section-${section.type === 'api' ? 'api' : 'local'}`);
    group.append(buildRowHeading(section.title, section.count));
    const isApi = section.type === 'api';
    const row = el('div', isApi ? 'api-row' : 'video-grid');
    section.items.forEach((item, index) => {
      if (isApi) row.append(buildApiCard(item, sectionIndex, index, true));
      else row.append(buildVideoCard(item, sectionIndex, index, 'watching'));
    });
    group.append(row);
    wrap.append(group);
  });
  $('#content').append(wrap);
}

function renderGaming() {
  const wrap = el('div', 'gaming-page');
  const heading = el('div', 'page-heading');
  heading.append(el('h1', '', 'All games'), el('span', '', `${String(ui.games.length).padStart(2, '0')} GAMES · ${String(ui.installedGames.length).padStart(2, '0')} INSTALLED · STEAM LIBRARY`));
  wrap.append(heading);

  getSections().forEach((section, sectionIndex) => {
    const group = el('section', `library-section ${section.type}-section`);
    group.append(buildRowHeading(section.title, section.count));
    const grid = el('div', `library-grid ${section.type}-grid`);
    if (!section.items.length) {
      grid.append(el('div', 'library-empty', section.type === 'installed' ? 'No installed Steam games found.' : 'No uninstalled library games cached yet. Run scripts/hydrate-steam-library.mjs or configure STEAM_API_KEY.'));
    }
    section.items.forEach((game, index) => grid.append(buildPosterCard(game, sectionIndex, index, section.type === 'installed')));
    group.append(grid);
    wrap.append(group);
  });

  $('#content').append(wrap);
}

function renderPage() {
  $$('.nav-item').forEach((button) => button.classList.toggle('active', button.dataset.page === ui.page));
  $('#content').replaceChildren();
  if (ui.page === 'home') renderHome();
  if (ui.page === 'watching') renderWatching();
  if (ui.page === 'gaming') renderGaming();
  if (ui.page === 'iptv') iptvUi()?.render();
  applySelection();
}

function applySelection() {
  const navFocused = ui.area === 'nav';
  $$('.nav-item').forEach((button, index) => {
    button.classList.toggle('nav-focus', navFocused && index === ui.navIndex);
    button.tabIndex = navFocused && index === ui.navIndex ? 0 : -1;
  });
  $$('.card, .input-card').forEach((card) => {
    const section = Number(card.dataset.section || 0);
    const index = Number(card.dataset.index || 0);
    const selected = !navFocused && section === ui.section && index === ui.index;
    card.classList.toggle('selected', selected);
    card.tabIndex = selected ? 0 : -1;
    if (selected) card.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  });
}

function select(sectionIndex, index, scroll = true) {
  ui.area = 'content';
  const sections = getSections();
  let nextSection = Math.max(0, Math.min(sectionIndex, sections.length - 1));
  if (!sections[nextSection]?.items.length) {
    const alternate = sections.findIndex((section) => section.items.length);
    nextSection = alternate >= 0 ? alternate : nextSection;
  }
  ui.section = nextSection;
  const count = sectionItems(ui.section).length;
  ui.index = count ? ((index % count) + count) % count : 0;
  applySelection();
}

const pageMessages = {
  home: 'CONTINUE WATCHING',
  watching: 'YOUTUBE DEEP LINKS',
  gaming: 'STEAM LIBRARY',
  iptv: 'LIVE TV · CHANNELS & EPG',
};

function switchPage(page) {
  if (page === ui.page) sfx.navTick(); else sfx.switch();
  // Leaving IPTV must stop any full-screen stream (hls.destroy + video reset) so
  // audio never keeps playing behind the other tabs.
  if (ui.page === 'iptv' && page !== 'iptv' && iptvUi()) iptvUi().onLeave();
  ui.page = page;
  ui.section = 0;
  ui.index = 0;
  ui.area = 'content';
  ui.navIndex = pageOrder.indexOf(page);
  $('#content').scrollTop = 0;
  if (page === 'iptv' && iptvUi()) iptvUi().onEnter();
  renderPage();
  updateKeyHints(page);
  setMessage(`${page.toUpperCase()} · ${pageMessages[page] || ''}`);
  // Watching is live Launcher data: every entry into this tab bypasses the server
  // cache and re-reads Continue watching / Recommended from Android TV.
  if (page === 'watching') {
    setMessage('WATCHING · REFRESHING FROM ANDROID TV…');
    refreshWatchingData();
  }
}

function setWatchingData(watching) {
  ui.watching = {
    ...ui.watching,
    ...watching,
    continueWatching: watching.continueWatching || [],
    recommended: watching.recommended || [],
  };
}

let watchingRefreshPromise = null;

async function refreshWatchingData({ silent = false } = {}) {
  if (watchingRefreshPromise) return watchingRefreshPromise;
  watchingRefreshPromise = (async () => {
    try {
      const before = ui.watching;
      const watching = await request('/api/watching?fresh=1');
      const changed = watching.revision !== before.revision
        || watching.continueTotal !== before.continueTotal
        || watching.recommendedTotal !== before.recommendedTotal
        || !watching.available;
      setWatchingData(watching);
      if (changed && (ui.page === 'watching' || ui.page === 'home')) {
        const sections = getSections();
        if (ui.section >= sections.length) ui.section = Math.max(0, sections.length - 1);
        const count = sectionItems(ui.section).length;
        if (!count) { ui.section = 0; ui.index = 0; }
        else ui.index = Math.min(ui.index, count - 1);
        renderPage();
      }
      if (!silent || changed) {
        const sourceLabel = String(ui.watching.apiUrl || '').includes('8788') ? 'GTV EMULATOR' : 'PHYSICAL TV';
        setMessage(`WATCHING UPDATED · ${ui.watching.continueTotal || 0} CONTINUE · ${ui.watching.recommendedTotal || 0} RECOMMENDED · ${sourceLabel}`);
      }
    } catch (error) {
      if (!silent) setMessage(`WATCHING REFRESH FAILED · ${error.message}`);
    } finally {
      watchingRefreshPromise = null;
    }
  })();
  return watchingRefreshPromise;
}

function updateKeyHints(page) {
  const hints = $('#key-hints');
  if (!hints) return;
  if (page === 'iptv') hints.textContent = 'D-PAD MOVE · A WATCH · ←/→ CONTROLS · B SIDEBAR · VIEW SEARCH · LB/RB PAGE · F FULLSCREEN';
  else hints.textContent = 'D-PAD MOVE · A OPEN · B TV · HOLD MENU+VIEW TV↔APP';
}

function cyclePage(direction) {
  // Fullscreen IPTV owns LB/RB (they switch the channel-drawer group) so a tab
  // switch can never drop the user out of fullscreen by accident. Everywhere
  // else LB/RB cycle the top tabs, including Home / Watching / Gaming / IPTV.
  if (ui.page === 'iptv' && iptvUi()?.isFullscreen()) {
    iptvUi().cycleDrawerGroup(direction < 0 ? -1 : 1);
    return;
  }
  const current = pageOrder.indexOf(ui.page);
  switchPage(pageOrder[(current + direction + pageOrder.length) % pageOrder.length]);
}

function enterNav() {
  sfx.navIn();
  ui.area = 'nav';
  ui.navIndex = pageOrder.indexOf(ui.page);
  $('#content').scrollTop = 0;
  applySelection();
  setMessage('TOP NAVIGATION · LEFT/RIGHT SELECT PAGE · A OPEN');
}

function leaveNav() {
  sfx.navOut();
  ui.area = 'content';
  if (ui.page === 'iptv') {
    iptvUi()?.focusContent();
    applySelection();
    return;
  }
  ui.section = 0;
  ui.index = Math.min(ui.index, Math.max(0, sectionItems(0).length - 1));
  applySelection();
}

function moveNav(delta) {
  if (ui.area !== 'nav') return;
  const next = Math.max(0, Math.min(pageOrder.length - 1, ui.navIndex + delta));
  if (next === ui.navIndex) { sfx.deny(); return; }
  ui.navIndex = next;
  sfx.navTick();
  applySelection();
}

function moveHorizontal(delta) {
  if (ui.area === 'nav') {
    moveNav(delta);
    return;
  }
  if (ui.page === 'iptv') {
    iptvUi()?.moveHorizontal(delta);
    return;
  }
  const count = sectionItems(ui.section).length;
  const next = ui.index + delta;
  // Stop at row edges instead of wrapping. Extra presses can no longer cause a
  // surprise jump to the far side of a row.
  if (!count || next < 0 || next >= count) { sfx.deny(); return; }
  select(ui.section, next);
  sfx.move();
}

function moveVertical(delta) {
  if (ui.area === 'nav') {
    if (delta > 0) leaveNav();
    return;
  }
  if (ui.page === 'iptv') {
    // The IPTV page owns its groups/toolbar/channel zones; returning 'nav' asks
    // the shared shell to focus the top navigation (Up from the first row).
    const result = iptvUi()?.moveVertical(delta);
    if (result === 'nav') enterNav();
    return;
  }
  if (delta < 0 && ui.section === 0) {
    enterNav();
    return;
  }
  if (ui.page === 'watching') {
    if (delta > 0) sfx.deny();
    return;
  }
  if (ui.page === 'gaming') {
    const installed = ui.installedGames;
    const uninstalled = ui.uninstalledGames;
    if (ui.section === 0) {
      if (delta > 0 && uninstalled.length) { select(1, Math.min(ui.index, uninstalled.length - 1)); sfx.move(); }
      else sfx.deny();
      return;
    }
    if (delta < 0 && ui.index < 6) {
      if (installed.length) { select(0, Math.min(ui.index, installed.length - 1)); sfx.move(); }
      return;
    }
    const nextIndex = ui.index + delta * 6;
    if (nextIndex >= 0 && nextIndex < uninstalled.length) { select(1, nextIndex); sfx.move(); }
    else sfx.deny();
    return;
  }
  const sections = getSections();
  if (delta > 0) {
    for (let next = ui.section + 1; next < sections.length; next++) {
      if (sections[next].items.length) {
        select(next, Math.min(ui.index, sections[next].items.length - 1));
        sfx.move();
        return;
      }
    }
    sfx.deny();
    return;
  }
  for (let next = ui.section - 1; next >= 0; next--) {
    if (sections[next].items.length) {
      select(next, Math.min(ui.index, sections[next].items.length - 1));
      sfx.move();
      return;
    }
  }
  sfx.deny();
}

function handleBack() {
  if (ui.area === 'nav') {
    leaveNav();
    return;
  }
  // The IPTV page always consumes B/Esc itself (fullscreen → drawer → pane →
  // collapse sidebar); it must never drop straight out to the Linux TV UI.
  if (ui.page === 'iptv') {
    iptvUi()?.handleBack();
    return;
  }
  sfx.back();
  returnToTv();
}

function currentHomeItem() {
  return getSections()[ui.section]?.items[ui.index] || null;
}

async function activateCurrent() {
  if (ui.pending) return;
  if (ui.area === 'nav') {
    sfx.confirm();
    switchPage(pageOrder[ui.navIndex] || ui.page);
    return;
  }
  if (ui.page === 'iptv') {
    iptvUi()?.activate();
    return;
  }
  sfx.confirm();
  const item = currentHomeItem();
  if (!item) return;
  // Launcher API cards are identified by their launch descriptor; they do not
  // carry type:'api'. Checking only type dropped clicks on every API card.
  if (item.type === 'api' || (item.launch && typeof item.launch === 'object')) {
    await launchAndroidMedia(item);
    return;
  }
  if (item.type === 'bigpicture') {
    await openBigPicture();
    return;
  }
  if (item.type === 'input') {
    if (item.id === 'linux') await returnToTv();
    if (item.id === 'steam') await openBigPicture();
    if (item.id === 'android') {
      const video = ui.status.selectedVideo || ui.videos[0];
      if (video) await playVideo(video);
    }
    return;
  }
  if (typeof item.youtubeId === 'string') await playVideo(item);
  if (typeof item.appid === 'string') {
    if (item.installed === false) {
      // Never send rungameid for an uninstalled title: Steam would open its install
      // dialog. Not-installed cards are browse-only in this build.
      sfx.deny();
      setMessage(`NOT INSTALLED · ${item.name} · INSTALL FROM STEAM LIBRARY FIRST`);
      return;
    }
    await launchGame(item);
  }
}

async function playVideo(video) {
  if (ui.pending) return;
  ui.pending = true;
  setMessage(`DEEP LINK → ANDROID TV · ${video.title}`);
  try {
    await request('/api/play', {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ videoId: video.id }),
    });
    await refreshStatus();
    setMessage(`PLAYING ON ANDROID TV · ${video.title}`);
  } catch (error) {
    setMessage(`ERROR · ${error.message}`);
  } finally {
    ui.pending = false;
  }
}

async function launchAndroidMedia(item) {
  if (ui.pending) return;
  ui.pending = true;
  setMessage(`${item.provider || 'ANDROID TV'} → ${item.title}`);
  try {
    await request('/api/android/launch', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      // The provider name is only used to word a failure ("NETFLIX IS NOT
      // INSTALLED ON THIS ANDROID TV") instead of showing an ADB error.
      body: JSON.stringify({ launch: item.launch, provider: item.provider || null }),
    });
    await refreshStatus();
    setMessage(`OPENING ON ANDROID TV · ${item.title}`);
  } catch (error) {
    sfx.error();
    setMessage(`LAUNCH ERROR · ${error.message}`);
  } finally {
    ui.pending = false;
  }
}

async function launchGame(game) {
  if (ui.pending) return;
  ui.pending = true;
  setMessage(`STEAM URL → ${game.name}`);
  try {
    await request('/api/games/launch', {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ appid: game.appid }),
    });
    await refreshStatus();
    setMessage(`STEAM LAUNCH REQUESTED · ${game.name}`);
  } catch (error) {
    setMessage(`ERROR · ${error.message}`);
  } finally {
    ui.pending = false;
  }
}

async function openBigPicture() {
  try {
    await request('/api/steam/bigpicture', { method: 'POST' });
    await refreshStatus();
    setMessage('STEAM BIG PICTURE REQUESTED');
  } catch (error) {
    setMessage(`ERROR · ${error.message}`);
  }
}

async function returnToTv() {
  try {
    await request('/api/return', { method: 'POST' });
    await refreshStatus();
    setMessage('INPUT SWITCHED → LINUX TV UI');
    if (ui.page === 'watching') refreshWatchingData();
  } catch (error) {
    setMessage(`ERROR · ${error.message}`);
  }
}

function renderPlayback() {
  const { source, android } = ui.status;
  const pill = $('#source-pill');
  pill.className = `source-pill ${source}`;
  $('#source-label').textContent = sourceLabels[source] || source.toUpperCase();

  $('#adb-label').textContent = android.connected ? 'ADB CONNECTED · GOOGLE TV' : 'ADB OFFLINE';
  $('#adb-dot').className = `legend-dot ${android.connected ? 'green' : 'red'}`;

  if (ui.lastSource !== null && ui.lastSource !== source && ui.page !== 'iptv') renderPage();
  ui.lastSource = source;
}

async function refreshStatus() {
  try {
    ui.status = await request('/api/status');
    renderPlayback();
  } catch (error) {
    setMessage(`STATUS ERROR · ${error.message}`);
  }
}

/* Search */
function openSearch() {
  sfx.navIn();
  ui.search.open = true;
  ui.search.index = 0;
  const box = $('#search-box');
  box.hidden = false;
  const input = $('#search-input');
  input.value = '';
  renderSearchResults();
  setTimeout(() => input.focus(), 0);
}

function closeSearch() {
  if (ui.search.open) sfx.back();
  ui.search.open = false;
  $('#search-box').hidden = true;
  $('#search-input').blur();
}

function getSearchCatalog() {
  const apiItems = [...ui.watching.continueWatching, ...ui.watching.recommended];
  const seen = new Set();
  return [
    ...ui.videos.map((video) => ({ kind: 'video', title: video.title, subtitle: 'YOUTUBE TV', item: video })),
    ...ui.games.map((game) => ({ kind: 'game', title: game.name, subtitle: `STEAM · ${game.appid}`, item: game })),
    ...apiItems.filter((item) => {
      if (seen.has(item.id)) return false;
      seen.add(item.id);
      return true;
    }).map((item) => ({ kind: 'api', title: item.title, subtitle: `${item.provider || 'TV'} · TV`, item })),
  ];
}

function renderSearchResults() {
  const query = $('#search-input').value.trim().toLowerCase();
  ui.search.results = getSearchCatalog().filter((entry) => entry.title.toLowerCase().includes(query));
  ui.search.index = Math.min(ui.search.index, Math.max(0, ui.search.results.length - 1));
  const container = $('#search-results');
  container.replaceChildren();
  if (!ui.search.results.length) {
    container.append(el('div', 'search-result', 'No results'));
    return;
  }
  ui.search.results.forEach((entry, index) => {
    const row = el('button', `search-result${index === ui.search.index ? ' active' : ''}`);
    row.type = 'button';
    row.append(el('span', '', entry.title), el('span', '', entry.subtitle));
    row.addEventListener('mouseenter', () => { ui.search.index = index; renderSearchResults(); });
    row.addEventListener('click', () => activateSearchResult());
    container.append(row);
  });
}

async function activateSearchResult() {
  const entry = ui.search.results[ui.search.index];
  if (!entry) return;
  closeSearch();
  if (entry.kind === 'video') {
    ui.page = 'watching';
    ui.section = 0;
    ui.index = Math.max(0, ui.videos.findIndex((video) => video.id === entry.item.id));
    renderPage();
    await playVideo(entry.item);
  } else if (entry.kind === 'api') {
    const cwIndex = ui.watching.continueWatching.findIndex((item) => item.id === entry.item.id);
    const recIndex = ui.watching.recommended.findIndex((item) => item.id === entry.item.id);
    const sections = getWatchingSections();
    ui.page = 'watching';
    ui.section = cwIndex >= 0 && sections[0]?.title === 'Continue watching' ? 0 : sections.length > 1 ? 1 : 0;
    ui.index = Math.max(0, cwIndex >= 0 ? Math.min(cwIndex, sections[0]?.items.length - 1) : Math.min(recIndex, (sections[ui.section]?.items.length || 1) - 1));
    renderPage();
    await launchAndroidMedia(entry.item);
  } else {
    const installedIndex = ui.installedGames.findIndex((game) => game.appid === entry.item.appid);
    const uninstalledIndex = ui.uninstalledGames.findIndex((game) => game.appid === entry.item.appid);
    ui.page = 'gaming';
    ui.section = installedIndex >= 0 ? 0 : 1;
    ui.index = Math.max(0, installedIndex >= 0 ? installedIndex : uninstalledIndex);
    renderPage();
    await launchGame(entry.item);
  }
}

function handleSearchKey(event) {
  if (!ui.search.open) return false;
  if (event.key === 'Escape') { event.preventDefault(); closeSearch(); return true; }
  if (event.key === 'ArrowDown') { event.preventDefault(); ui.search.index = Math.min(ui.search.index + 1, Math.max(0, ui.search.results.length - 1)); renderSearchResults(); return true; }
  if (event.key === 'ArrowUp') { event.preventDefault(); ui.search.index = Math.max(0, ui.search.index - 1); renderSearchResults(); return true; }
  if (event.key === 'Enter') { event.preventDefault(); activateSearchResult(); return true; }
  return false;
}

/* Gamepad */
const gamepadState = { previous: new Map(), connectedId: null, repeatAt: 0 };
const nativeInput = {
  seq: 0, previous: {}, repeatAt: 0, seen: false, lastDirection: null, label: '', dot: '',
};

function moveInDirection(direction) {
  if (direction === 'left') moveHorizontal(-1);
  if (direction === 'right') moveHorizontal(1);
  if (direction === 'up') moveVertical(-1);
  if (direction === 'down') moveVertical(1);
}

function updateGamepadBadge(labelText, dotClass) {
  if (nativeInput.label !== labelText) {
    $('#gamepad-label').textContent = labelText;
    nativeInput.label = labelText;
  }
  if (nativeInput.dot !== dotClass) {
    $('#gamepad-dot').className = dotClass;
    nativeInput.dot = dotClass;
  }
}

function handleNativeState(input) {
  nativeInput.seen = true;

  if (!input.connected) {
    updateGamepadBadge('GAMEPAD WAITING · XINPUT BRIDGE', 'legend-dot');
    nativeInput.previous = {};
    nativeInput.lastDirection = null;
    nativeInput.repeatAt = 0;
    return;
  }

  const b = input.buttons || {};
  const current = {
    up: Boolean(b.up), down: Boolean(b.down), left: Boolean(b.left), right: Boolean(b.right),
    confirm: Boolean(b.a), back: Boolean(b.b), previousTab: Boolean(b.lb), nextTab: Boolean(b.rb),
    select: Boolean(b.view), menu: Boolean(b.menu), guide: Boolean(b.guide),
  };
  const previous = nativeInput.previous;
  const justPressed = (name) => current[name] && !previous[name];
  updateGamepadBadge(`GAMEPAD · ${String(input.controller || 'XINPUT').toUpperCase()}`, 'legend-dot green');

  if (window.relayDesktop) {
    // In Electron, the only TV↔App trigger is the deliberate MENU/OPTIONS + VIEW/SELECT
    // combo, handled by the main process from the backend input hook. Consume all
    // three buttons here so single presses stay owned by the game and a single View
    // press cannot open TV search behind the hidden TV shell.
    const menuEdge = justPressed('menu') || justPressed('guide');
    const viewEdge = justPressed('select');
    if (window.relayDesktop.mainHandlesMenu) {
      if (menuEdge || viewEdge) {
        nativeInput.previous = current;
        nativeInput.lastDirection = null;
        nativeInput.repeatAt = 0;
        return;
      }
    } else if (menuEdge) {
      if (window.relayDesktop.handleMenuPress) window.relayDesktop.handleMenuPress();
      else window.relayDesktop.toggleWindow();
      nativeInput.previous = current;
      nativeInput.lastDirection = null;
      nativeInput.repeatAt = 0;
      return;
    }
    // While a game or Android app owns foreground focus, never leak its controller
    // presses into the hidden/background TV navigation.
    if (!document.hasFocus()) {
      nativeInput.previous = current;
      nativeInput.lastDirection = null;
      nativeInput.repeatAt = 0;
      return;
    }
  }

  if (ui.search.open) {
    if (justPressed('back')) closeSearch();
    if (justPressed('confirm')) activateSearchResult();
    if (justPressed('down')) { ui.search.index = Math.min(ui.search.index + 1, Math.max(0, ui.search.results.length - 1)); renderSearchResults(); }
    if (justPressed('up')) { ui.search.index = Math.max(0, ui.search.index - 1); renderSearchResults(); }
    nativeInput.lastDirection = null;
  } else {
    if (justPressed('previousTab')) cyclePage(-1);
    if (justPressed('nextTab')) cyclePage(1);
    if (justPressed('confirm')) activateCurrent();
    if (justPressed('back')) handleBack();
    if (justPressed('select')) {
      if (ui.area === 'nav') switchPage(pageOrder[ui.navIndex] || ui.page);
      else if (ui.page === 'iptv') iptvUi()?.handleView();
      else if (ui.page !== 'home') switchPage('home');
      else openSearch();
    }

    // State events now arrive only on press/release edges. Move once on the press edge;
    // nativeRepeatLoop() handles held-direction repeat independently at display refresh.
    const held = ['left', 'right', 'up', 'down'].filter((name) => current[name]);
    const newlyPressed = held.filter((name) => !previous[name]);
    const now = performance.now();

    if (newlyPressed.length) {
      nativeInput.lastDirection = newlyPressed[0];
      moveInDirection(nativeInput.lastDirection);
      nativeInput.repeatAt = now + 300;
    } else if (nativeInput.lastDirection && !held.includes(nativeInput.lastDirection)) {
      nativeInput.lastDirection = held[0] || null;
      nativeInput.repeatAt = nativeInput.lastDirection ? now + 300 : 0;
    } else if (!nativeInput.lastDirection && held.length) {
      nativeInput.lastDirection = held[0];
      nativeInput.repeatAt = now + 300;
    } else if (nativeInput.lastDirection && held.includes(nativeInput.lastDirection) && now >= nativeInput.repeatAt) {
      // While a button is held the bridge sends a 10 Hz heartbeat. This drives repeat
      // from real input events instead of animation frames, which may be paused in an
      // iframe that does not own keyboard focus.
      moveInDirection(nativeInput.lastDirection);
      nativeInput.repeatAt = now + 105;
    }
  }

  nativeInput.previous = current;
}

function connectNativeInput() {
  const stream = new EventSource('/api/input/stream');
  stream.addEventListener('input', (event) => {
    let input;
    try { input = JSON.parse(event.data); } catch { return; }
    nativeInput.seq = input.seq;
    if (!input.connected) {
      if (nativeInput.seen) handleNativeState(input);
      return;
    }
    const firstConnection = !nativeInput.seen;
    handleNativeState(input);
    if (firstConnection) setMessage('GAMEPAD CONNECTED · XINPUT');
  });
  // EventSource reconnects automatically if the local server restarts.
}

function readGamepadButtons(gamepad) {
  const pressed = (index) => Boolean(gamepad.buttons[index]?.pressed);
  const axisX = gamepad.axes[0] || 0;
  const axisY = gamepad.axes[1] || 0;
  return {
    up: pressed(12) || axisY < -0.58,
    down: pressed(13) || axisY > 0.58,
    left: pressed(14) || axisX < -0.58,
    right: pressed(15) || axisX > 0.58,
    confirm: pressed(0),
    back: pressed(1),
    previousTab: pressed(4),
    nextTab: pressed(5),
    select: pressed(8),
  };
}

function handleGamepad() {
  if (nativeInput.seen) {
    requestAnimationFrame(handleGamepad);
    return;
  }
  const gamepads = navigator.getGamepads ? navigator.getGamepads() : [];
  const gamepad = [...gamepads].find((item) => item?.connected);
  const label = $('#gamepad-label');
  const dot = $('#gamepad-dot');

  if (!gamepad) {
    if (gamepadState.connectedId !== null) setMessage('GAMEPAD DISCONNECTED');
    gamepadState.connectedId = null;
    gamepadState.previous.clear();
    label.textContent = 'GAMEPAD SCANNING';
    dot.className = 'legend-dot';
    requestAnimationFrame(handleGamepad);
    return;
  }

  if (gamepadState.connectedId !== gamepad.id) {
    gamepadState.connectedId = gamepad.id;
    gamepadState.previous.clear();
    gamepadState.repeatAt = 0;
    label.textContent = `GAMEPAD · ${gamepad.id.replace(/\s*\(.*$/, '').slice(0, 28).toUpperCase()}`;
    dot.className = 'legend-dot green';
    setMessage('GAMEPAD CONNECTED');
  }

  const current = readGamepadButtons(gamepad);
  const previous = gamepadState.previous.get(gamepad.id) || {};
  const justPressed = (name) => current[name] && !previous[name];

  if (ui.search.open) {
    if (justPressed('back')) closeSearch();
    if (justPressed('confirm')) activateSearchResult();
  } else {
    if (justPressed('previousTab')) cyclePage(-1);
    if (justPressed('nextTab')) cyclePage(1);
    if (justPressed('confirm')) activateCurrent();
    if (justPressed('back')) handleBack();
    if (justPressed('select')) {
      if (ui.area === 'nav') switchPage(pageOrder[ui.navIndex] || ui.page);
      else if (ui.page === 'iptv') iptvUi()?.handleView();
      else if (ui.page !== 'home') switchPage('home');
      else openSearch();
    }

    const now = performance.now();
    const directions = [
      ['left', () => moveHorizontal(-1)],
      ['right', () => moveHorizontal(1)],
      ['up', () => moveVertical(-1)],
      ['down', () => moveVertical(1)],
    ];
    for (const [name, action] of directions) {
      if (!current[name]) continue;
      if (justPressed(name)) {
        action();
        gamepadState.repeatAt = now + 420;
      } else if (now >= gamepadState.repeatAt) {
        action();
        gamepadState.repeatAt = now + 190;
      }
    }
  }

  gamepadState.previous.set(gamepad.id, current);
  requestAnimationFrame(handleGamepad);
}

/* Wiring */
function tickClock() {
  const now = new Date();
  $('#clock').textContent = `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`;
}

function showHelp() {
  setMessage('D-PAD MOVE · A OPEN · B RETURN TO TV · LB/RB PAGE · HOLD MENU+VIEW FOR 1S TV↔APP · / SEARCH · CTRL+ALT+T');
}

function toggleFullscreen() {
  if (window.relayDesktop?.toggleNativeFullscreen) {
    window.relayDesktop.toggleNativeFullscreen();
    setMessage('FULLSCREEN · ELECTRON NATIVE');
    return;
  }
  if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
  else document.documentElement.requestFullscreen?.().catch(() => setMessage('FULLSCREEN BLOCKED BY BROWSER'));
}

function bindUi() {
  sfx.updateButton();
  $('#sound-toggle').addEventListener('click', (event) => {
    event.stopPropagation();
    sfx.toggle();
  });
  document.addEventListener('pointerdown', () => sfx.unlock(), { capture: true });
  document.addEventListener('keydown', () => sfx.unlock(), { capture: true });
  $$('.nav-item').forEach((button) => button.addEventListener('click', () => switchPage(button.dataset.page)));
  $('#source-pill').addEventListener('click', returnToTv);
  $('#tool-search').addEventListener('click', openSearch);
  $('#tool-games').addEventListener('click', () => switchPage('gaming'));
  $('#tool-fullscreen').addEventListener('click', () => {
    if (ui.page === 'iptv' && iptvUi()) iptvUi().toggleFullscreen();
    else toggleFullscreen();
  });
  $('#tool-status').addEventListener('click', () => {
    const a = ui.status.android;
    setMessage(`ANDROID TV · ${a.connected ? 'ADB OK' : 'OFFLINE'} · ${String(a.playback || 'idle').toUpperCase()} · ${a.title || 'NO MEDIA SESSION'}`);
  });
  $('#tool-settings').addEventListener('click', showHelp);
  window.addEventListener('focus', () => {
    if (ui.page === 'watching' || ui.page === 'home') refreshWatchingData({ silent: true });
  });
  $('#search-box').addEventListener('click', (event) => { if (event.target.id === 'search-box') closeSearch(); });
  $('#search-input').addEventListener('input', () => { ui.search.index = 0; renderSearchResults(); });

  document.addEventListener('keydown', (event) => {
    if (handleSearchKey(event)) return;
    if (event.target instanceof HTMLInputElement) return;
    const key = event.key;
    if (key === 'ArrowRight') { event.preventDefault(); moveHorizontal(1); }
    if (key === 'ArrowLeft') { event.preventDefault(); moveHorizontal(-1); }
    if (key === 'ArrowDown') { event.preventDefault(); moveVertical(1); }
    if (key === 'ArrowUp') { event.preventDefault(); moveVertical(-1); }
    if (key === 'Enter' && !(event.target instanceof HTMLButtonElement)) { event.preventDefault(); activateCurrent(); }
    if (key === 'Escape' || key === 'Backspace') { event.preventDefault(); handleBack(); }
    if (key === 'PageDown' || key === ']') { event.preventDefault(); cyclePage(1); }
    if (key === 'PageUp' || key === '[') { event.preventDefault(); cyclePage(-1); }
    if (key === '/') { event.preventDefault(); if (ui.page === 'iptv') iptvUi()?.focusSearch(); else openSearch(); }
    if (key === '1') switchPage('home');
    if (key === '2') switchPage('watching');
    if (key === '3') switchPage('gaming');
    if (key === '4') switchPage('iptv');
    // On the IPTV tab F toggles the in-app fullscreen stage (the stream is never
    // reloaded); other tabs keep the original browser-fullscreen shortcut.
    if (key.toLowerCase() === 'f') { if (ui.page === 'iptv') iptvUi()?.toggleFullscreen(); else toggleFullscreen(); }
    if (key.toLowerCase() === 'c' && ui.page === 'iptv') iptvUi()?.toggleSidebar();
    if (key.toLowerCase() === 'm') sfx.toggle();
    if (key === '?') showHelp();
  });
}

function mountTvPreview() {
  document.documentElement.classList.add('tv-host');
  document.body.replaceChildren();
  document.title = 'Relay TV · 1920×1080 TV Preview';

  const shell = el('div', 'tv-preview-shell');
  const frame = el('iframe', 'tv-preview-frame');
  frame.src = '/?tvCanvas=1';
  frame.title = 'Relay TV at 1920x1080';
  frame.allow = 'fullscreen; gamepad; autoplay';
  shell.append(frame);
  document.body.append(shell);

  const fit = () => {
    const scale = Math.min(window.innerWidth / 1920, window.innerHeight / 1080);
    frame.style.transform = `translate(-50%, -50%) scale(${scale})`;
  };
  fit();
  window.addEventListener('resize', fit);
}

async function init() {
  const previewParams = new URLSearchParams(window.location.search);
  if (previewParams.has('tv')) {
    mountTvPreview();
    return;
  }
  tickClock();
  setInterval(tickClock, 1000);
  bindUi();
  iptvUi()?.init();
  requestAnimationFrame(handleGamepad);
  connectNativeInput();

  try {
    const [catalog, library, watching] = await Promise.all([
      request('/api/videos'), request('/api/games'), request('/api/watching'),
    ]);
    ui.videos = catalog.videos;
    ui.games = library.games;
    ui.installedGames = library.installed || library.games;
    ui.uninstalledGames = library.uninstalled || [];
    ui.watching = {
      ...ui.watching,
      ...watching,
      continueWatching: watching.continueWatching || [],
      recommended: watching.recommended || [],
    };
    await refreshStatus();
    ui.lastSource = ui.status.source;
    renderPage();
    setMessage(ui.watching.available ? 'READY · LAUNCHER WATCHING CONNECTED' : 'READY · LAUNCHER WATCHING OFFLINE');
    setInterval(refreshStatus, 2000);
    setInterval(() => {
      if (document.hasFocus() && ui.page === 'watching') refreshWatchingData({ silent: true });
    }, 7000);
  } catch (error) {
    $('#content').replaceChildren(el('div', 'empty', `FAILED TO LOAD · ${error.message}`));
  }
}

init();
