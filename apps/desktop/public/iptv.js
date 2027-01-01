/* Relay TV · IPTV page (renderer)
 *
 * Two-pane live TV layout:
 *   left  - collapsible sidebar: source button, search, filter chips (all /
 *           favourites / groups), windowed channel list with EPG now/next.
 *   right - persistent player stage: video, brand/LIVE, player controls
 *           (fullscreen, favourite, sound, hide sidebar, retry, sources),
 *           EPG info bar and hint line.
 *
 * Fullscreen is an in-app mode (html.iptv-fs) so the video element is never
 * moved or reloaded: hls.js keeps playing while the channel drawer (groups +
 * virtualised channel list + EPG detail) opens over the right side of the video.
 *
 * Loaded after /vendor/hls.min.js and before /app.js. All main-process access
 * goes through the narrow window.iptv preload bridge.
 */
(() => {
  'use strict';

  const ROW_PITCH = 86;        // 80px row + 6px gap (mirrored in iptv.css)
  const WINDOW_SIZE = 24;      // max channel rows in the DOM at once
  const EPG_TTL = 60 * 1000;
  const LOAD_TIMEOUT_MS = 20000;
  const FS_IDLE_MS = 5000;     // drawer auto-closes after this much inactivity
  const FS_OSD_MS = 5000;      // channel name/EPG overlay stays this long

  const CONTROLS = [
    { id: 'fullscreen', label: '⛶ FULLSCREEN' },
    { id: 'favorite', label: '★ FAVORITE' },
    { id: 'mute', label: '♪ SOUND ON' },
    { id: 'sidebar', label: '⟨ HIDE SIDEBAR' },
    { id: 'retry', label: '⟳ RETRY' },
    { id: 'sources', label: '＋ SOURCES' },
  ];

  const bridge = () => window.iptv || null;

  const state = {
    ready: false,
    loadingLibrary: null,
    playlists: [],
    activeId: null,
    groups: [],
    all: [],
    filtered: [],
    filter: { type: 'all', group: null },
    chipIndex: 0,
    controlIndex: 0,
    searchQuery: '',
    selected: 0,
    zone: 'list',              // 'list' | 'filters' | 'controls'
    sidebarCollapsed: false,
    fullscreen: false,
    muted: false,
    needAutoPlay: true,
    busy: null,
    notice: null,
    error: '',
    epg: new Map(),
    epgPending: new Set(),
    modal: null,               // 'subscriptions' | null
    subForm: { editingId: null, pending: false, autoRetries: 0, pendingDeleteId: null },
    followUpTimers: [],
    returnZone: 'list',
  };

  const player = {
    open: false,
    channel: null,
    hls: null,
    generation: 0,
    loadingTimer: null,
    hevcTimer: null,
    epgTimer: null,
    progressTimer: null,
    state: 'idle',             // 'idle' | 'loading' | 'playing' | 'buffering' | 'error' | 'hevc'
    started: false,
    epg: null,
  };

  const fs = {
    open: false,
    listIndex: 0,
    filter: { type: 'all', group: null },
    osdUntil: 0,
    idleUntil: 0,
  };

  const els = {};

  /* ------------------------------------------------------------------ utils */

  const clamp = (value, min, max) => Math.max(min, Math.min(max, value));
  const normalize = (value) => String(value == null ? '' : value).normalize('NFKC').toLowerCase();
  const pad = (value, length = 2) => String(value).padStart(length, '0');

  function initials(name) {
    const words = String(name || '?').replace(/[\s\-_·|]+/g, ' ').trim().split(' ').filter(Boolean);
    if (!words.length) return 'TV';
    if (words.length === 1) return words[0].slice(0, 2).toUpperCase();
    return (words[0][0] + words[1][0]).toUpperCase();
  }

  function formatClock(timestamp) {
    if (!Number.isFinite(Number(timestamp))) return '--:--';
    const date = new Date(Number(timestamp));
    return `${pad(date.getHours())}:${pad(date.getMinutes())}`;
  }

  function formatDateTime(timestamp) {
    if (!Number.isFinite(Number(timestamp)) || !timestamp) return 'NEVER';
    const date = new Date(Number(timestamp));
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
  }

  function formatCount(value) {
    const number = Number(value) || 0;
    return number >= 10000 ? `${(number / 1000).toFixed(number >= 100000 ? 0 : 1)}K` : String(number);
  }

  function hostOf(url) {
    try { return new URL(url).host; } catch { return ''; }
  }

  const epgKey = (channelId) => `${state.activeId}:${channelId}`;
  const activePlaylist = () => state.playlists.find((item) => item.id === state.activeId) || null;

  function chipLabel(item) {
    if (item.type === 'all') return 'ALL';
    if (item.type === 'favorites') return '★ FAVORITES';
    return item.group;
  }

  function filterItems() {
    return [
      { key: 'all', type: 'all', label: 'ALL', title: 'All channels', count: state.all.length },
      { key: 'favorites', type: 'favorites', label: '★ FAVORITES', title: 'Favorites', count: state.all.filter((channel) => channel.favorite).length },
      ...state.groups.map((group) => ({ key: `group:${group.name}`, type: 'group', group: group.name, label: group.name, title: group.name, count: group.count })),
    ];
  }

  function filterKey(filter) {
    if (filter.type === 'favorites') return 'favorites';
    if (filter.type === 'group') return `group:${filter.group}`;
    return 'all';
  }

  function indexForFilter(items, filter) {
    const key = filterKey(filter);
    const index = items.findIndex((item) => item.key === key);
    return index >= 0 ? index : 0;
  }

  function channelsForFilter(filter, query = '') {
    const needle = normalize(query).trim();
    const list = state.all.filter((channel) => {
      if (filter.type === 'favorites' && !channel.favorite) return false;
      if (filter.type === 'group' && channel.group !== filter.group) return false;
      if (needle && !normalize(channel.name).includes(needle) && !normalize(channel.tvgName).includes(needle)) return false;
      return true;
    });
    list.sort((a, b) => Number(b.favorite) - Number(a.favorite) || a.sortOrder - b.sortOrder || a.id - b.id);
    return list;
  }

  function currentFilterLabel() {
    if (state.filter.type === 'favorites') return 'FAVORITES';
    if (state.filter.type === 'group') return state.filter.group;
    return 'ALL CHANNELS';
  }

  function defaultNote() {
    if (state.busy === 'sync') return 'SYNCING SUBSCRIPTION…';
    if (state.busy === 'guide') return 'REFRESHING EPG GUIDE…';
    if (state.searchQuery) return `SEARCH “${state.searchQuery}” · ${state.filtered.length} MATCHES`;
    return '←→ CONTROLS · A WATCH · B HIDE SIDEBAR · F FULLSCREEN';
  }

  function setNotice(text, kind = 'info') {
    state.notice = text ? { text, kind } : null;
    updateHint();
  }

  function updateHint() {
    const hint = document.querySelector('#iptv-hint');
    if (!hint) return;
    if (state.notice) {
      hint.textContent = state.notice.text;
      hint.dataset.kind = state.notice.kind || 'info';
    } else {
      hint.textContent = defaultNote();
      hint.dataset.kind = state.busy ? 'busy' : 'hint';
    }
  }

  /* ------------------------------------------------------------ data loading */

  async function loadInitial() {
    const api = bridge();
    if (!api) return;
    if (state.loadingLibrary) return state.loadingLibrary;
    state.loadingLibrary = (async () => {
      try {
        const [playlistsRes, settingsRes] = await Promise.all([api.listPlaylists(), api.getSettings()]);
        if (!playlistsRes?.ok) throw new Error(playlistsRes?.message || 'Could not load IPTV subscriptions.');
        state.playlists = playlistsRes.playlists || [];
        const settings = settingsRes?.ok ? settingsRes.settings || {} : {};
        state.muted = Boolean(settings.muted);
        if (els.video) els.video.muted = state.muted;
        const ids = new Set(state.playlists.map((item) => item.id));
        if (!state.activeId || !ids.has(state.activeId)) {
          state.activeId = ids.has(settings.lastPlaylistId) ? settings.lastPlaylistId : (state.playlists[0]?.id || null);
        }
        state.lastPlayedId = Number.isFinite(Number(settings.lastChannelId)) ? Number(settings.lastChannelId) : null;
        await loadPlaylistData();
        state.error = '';
      } catch (error) {
        state.error = error?.message || String(error);
      }
      state.ready = true;
      state.needAutoPlay = true;
      state.loadingLibrary = null;
      if (typeof ui !== 'undefined' && ui.page === 'iptv') render();
    })();
    return state.loadingLibrary;
  }

  async function loadPlaylistData() {
    const api = bridge();
    const playlistId = state.activeId;
    state.epg.clear();
    state.epgPending.clear();
    if (!api || !playlistId) {
      state.groups = [];
      state.all = [];
      applyFilter();
      return;
    }
    const [groupsRes, channelsRes] = await Promise.all([
      api.listGroups(playlistId),
      api.listChannels({ playlistId }),
    ]);
    if (state.activeId !== playlistId) return;
    state.groups = groupsRes?.ok ? groupsRes.groups : [];
    state.all = channelsRes?.ok ? channelsRes.channels : [];
    if (state.filter.type === 'group' && !state.groups.some((group) => group.name === state.filter.group)) {
      state.filter = { type: 'all', group: null };
    }
    applyFilter();
    // If the channel that was playing no longer exists (source removed, channel
    // gone after a refresh, another subscription activated) stop cleanly and let
    // the autoplay picker choose a replacement for the new library.
    if (player.open && player.channel && !state.all.some((channel) => channel.id === player.channel.id)) {
      stopPlayback();
      state.needAutoPlay = true;
    }
  }

  async function reloadLibrary({ keepChannelId = null } = {}) {
    const api = bridge();
    if (!api) return;
    try {
      const playlistsRes = await api.listPlaylists();
      if (playlistsRes?.ok) {
        state.playlists = playlistsRes.playlists || [];
        const ids = new Set(state.playlists.map((item) => item.id));
        if (!ids.has(state.activeId)) {
          state.activeId = state.playlists[0]?.id || null;
          state.filter = { type: 'all', group: null };
          state.searchQuery = '';
        }
      }
      await loadPlaylistData();
      if (keepChannelId != null) {
        const index = state.filtered.findIndex((channel) => channel.id === keepChannelId);
        if (index >= 0) state.selected = index;
      }
      state.selected = clamp(state.selected, 0, Math.max(0, state.filtered.length - 1));
      state.error = '';
    } catch (error) {
      state.error = error?.message || String(error);
    }
  }

  async function reloadPlaylistMeta() {
    const api = bridge();
    if (!api || !state.ready) return;
    try {
      const res = await api.listPlaylists();
      if (!res?.ok) return;
      state.playlists = res.playlists || [];
      updateHeaderMeta();
      renderSidebarHead();
      renderSidebarFoot();
      if (state.modal === 'subscriptions') renderSubscriptions();
    } catch {}
  }

  function scheduleGuideFollowUp() {
    for (const timer of state.followUpTimers) clearTimeout(timer);
    state.followUpTimers = [];
    for (const delay of [2500, 6000, 12000, 22000]) {
      const timer = setTimeout(async () => {
        const before = activePlaylist()?.epgProgramCount || 0;
        const errorBefore = activePlaylist()?.epgLastError || '';
        await reloadPlaylistMeta();
        const after = activePlaylist()?.epgProgramCount || 0;
        const errorAfter = activePlaylist()?.epgLastError || '';
        if (after !== before || errorAfter !== errorBefore) {
          state.epg.clear();
          if (typeof ui !== 'undefined' && ui.page === 'iptv') {
            if (state.modal !== 'subscriptions') {
              renderChannels();
              paintFsEpg();
              if (player.open) refreshPlayerEpg();
              else updateStage();
            }
          }
        }
      }, delay);
      state.followUpTimers.push(timer);
    }
  }

  /* -------------------------------------------------------------- filtering */

  function applyFilter({ keepId = null } = {}) {
    const previousId = keepId != null ? keepId : state.filtered[state.selected]?.id ?? null;
    state.filtered = channelsForFilter(state.filter, state.searchQuery);
    const items = filterItems();
    state.chipIndex = indexForFilter(items, state.filter);
    if (keepId != null || previousId != null) {
      const index = state.filtered.findIndex((channel) => channel.id === previousId);
      if (index >= 0) state.selected = index;
    }
    state.selected = clamp(state.selected, 0, Math.max(0, state.filtered.length - 1));
  }

  /* ------------------------------------------------------------- page render */

  function buildPageHeading(meta) {
    const heading = el('div', 'page-heading iptv-heading');
    heading.append(el('h1', '', 'Live TV'), el('span', '', meta));
    heading.lastChild.id = 'iptv-heading-meta';
    return heading;
  }

  function headerMetaText() {
    const playlist = activePlaylist();
    if (!playlist) return 'NO SOURCE · ADD AN M3U SUBSCRIPTION';
    const programs = playlist.epgProgramCount ? `${formatCount(playlist.epgProgramCount)} EPG PROGRAMS` : (playlist.epgUrl ? 'EPG LOADING…' : 'NO EPG');
    return `${String(playlist.channelCount).padStart(4, '0')} CHANNELS · ${pad(state.groups.length)} GROUPS · ${programs} · ${playlist.name.toUpperCase()}`;
  }

  function updateHeaderMeta() {
    const node = document.querySelector('#iptv-heading-meta');
    if (node) node.textContent = headerMetaText();
  }

  function renderSidebarHead() {
    const box = document.querySelector('#iptv-side-head');
    if (!box) return;
    box.replaceChildren();
    const playlist = activePlaylist();
    const source = el('button', 'iptv-source-btn');
    source.type = 'button';
    source.id = 'iptv-source-btn';
    source.title = 'Switch or manage subscriptions';
    const dot = el('span', 'iptv-side-dot');
    const copy = el('span', 'iptv-source-copy');
    if (playlist) {
      copy.append(el('strong', '', playlist.name), el('small', '', `${hostOf(playlist.url) || 'LOCAL SOURCE'} · ${playlist.channelCount} CHANNELS`));
    } else {
      copy.append(el('strong', '', 'No source'), el('small', '', 'ADD AN M3U SUBSCRIPTION'));
    }
    source.append(dot, copy, el('i', 'iptv-source-caret', '▾'));
    source.addEventListener('click', () => openSubscriptions());
    box.append(source);
  }

  function renderSidebarFoot() {
    const foot = document.querySelector('#iptv-side-foot');
    if (!foot) return;
    foot.replaceChildren();
    const playlist = activePlaylist();
    if (!playlist) return;
    if (playlist.epgLastError) {
      foot.dataset.kind = 'error';
      foot.append(el('span', 'iptv-badge red', 'EPG ERROR'), el('span', 'iptv-foot-text', playlist.epgLastError));
    } else if (playlist.epgUpdatedAt) {
      foot.dataset.kind = 'ok';
      foot.append(el('span', 'iptv-badge cyan', 'EPG OK'), el('span', 'iptv-foot-text', `${formatCount(playlist.epgProgramCount)} PROGRAMMES · UPDATED ${formatDateTime(playlist.epgUpdatedAt)}`));
    } else if (playlist.epgUrl) {
      foot.dataset.kind = 'busy';
      foot.append(el('span', 'iptv-badge', 'EPG'), el('span', 'iptv-foot-text', 'FETCHING GUIDE IN BACKGROUND…'));
    } else {
      foot.dataset.kind = 'dim';
      foot.append(el('span', 'iptv-badge dim', 'NO GUIDE'), el('span', 'iptv-foot-text', 'OPEN SOURCES TO ADD AN XMLTV URL'));
    }
  }

  function render() {
    const content = document.querySelector('#content');
    if (!content) return;
    content.replaceChildren();
    content.scrollTop = 0;
    const page = el('div', 'iptv-page');
    document.documentElement.classList.toggle('iptv-fs', Boolean(state.fullscreen));

    if (!bridge()) {
      // Browser preview: no preload bridge. Show a graceful, styled notice.
      page.append(buildPageHeading('DESKTOP APP REQUIRED · BROWSER PREVIEW'));
      page.append(buildUnavailablePanel());
      content.append(page);
      return;
    }
    if (!state.ready) {
      if (!state.loadingLibrary) loadInitial();
      page.append(buildPageHeading('LOADING LIBRARY…'));
      const panel = el('div', 'iptv-hero iptv-hero-loading');
      panel.append(el('span', 'iptv-kicker', 'IPTV · SQLITE LIBRARY'), el('h2', '', 'TUNING THE LIBRARY'), el('p', '', 'Reading subscriptions, channels and EPG cache from the desktop database…'));
      page.append(panel);
      content.append(page);
      return;
    }

    page.append(buildPageHeading(headerMetaText()));

    const workspace = el('div', `iptv-workspace${state.sidebarCollapsed ? ' side-collapsed' : ''}`);

    /* Left: collapsible channel sidebar */
    const side = el('aside', 'iptv-side');
    side.id = 'iptv-side';
    const head = el('div', 'iptv-side-head');
    head.id = 'iptv-side-head';
    side.append(head);

    const searchRow = el('div', 'iptv-search-row');
    const searchLabel = el('label', 'iptv-search');
    searchLabel.append(el('span', 'iptv-search-glyph', '⌕'));
    const input = el('input', 'iptv-search-input');
    input.id = 'iptv-search';
    input.type = 'search';
    input.autocomplete = 'off';
    input.spellcheck = false;
    input.placeholder = 'Search channels…';
    input.setAttribute('aria-label', 'Search channels');
    searchLabel.append(input, el('kbd', 'iptv-search-key', '/'));
    searchRow.append(searchLabel);
    side.append(searchRow);

    const chips = el('div', 'iptv-chips');
    chips.id = 'iptv-chips';
    side.append(chips);

    const listHead = el('div', 'iptv-list-head');
    listHead.append(el('span', '', 'CHANNELS · A WATCH'), el('span', '', ''));
    listHead.lastChild.id = 'iptv-list-count';
    side.append(listHead);

    const channels = el('div', 'iptv-channels');
    channels.id = 'iptv-channels';
    channels.addEventListener('wheel', (event) => {
      if (state.zone !== 'list' || !state.filtered.length || state.fullscreen) return;
      event.preventDefault();
      if (state.searchQuery && document.activeElement === input) return;
      moveSelection(event.deltaY > 0 ? 2 : -2);
    }, { passive: false });
    side.append(channels);

    const foot = el('div', 'iptv-side-foot');
    foot.id = 'iptv-side-foot';
    side.append(foot);

    /* Right: persistent player stage (created once, re-appended on every render) */
    const main = el('section', 'iptv-main');
    main.id = 'iptv-main';
    ensureStage();
    main.append(els.stage);
    els.page = page;
    els.workspace = workspace;
    els.side = side;
    els.channels = channels;
    els.search = input;
    els.chips = chips;

    workspace.append(side, main);
    page.append(workspace);
    content.append(page);
    bindSearchInput(input);
    input.value = state.searchQuery;

    renderSidebarHead();
    renderFilters();
    renderSidebarFoot();
    renderChannels();
    updateHeaderMeta();
    updateHint();
    updateStage();
    applyFullscreenUi();
    applyIptvSelection();
    maybeAutoPlay();
  }

  function buildUnavailablePanel() {
    const panel = el('div', 'iptv-hero');
    panel.append(el('span', 'iptv-kicker', 'RELAY TV · DESKTOP FEATURE'));
    panel.append(el('h2', '', 'IPTV LIVES IN THE DESKTOP APP'));
    panel.append(el('p', '', 'Subscriptions, SQLite storage, EPG parsing and the built-in HLS player are wired through the Electron main process. This browser preview only serves the TV shell, so there is no window.iptv bridge to talk to.'));
    const steps = el('div', 'iptv-hero-steps');
    steps.append(el('code', '', 'npm run electron'), el('span', '', 'or'), el('code', '', 'release\\Relay-TV-0.1.0-portable.exe'));
    panel.append(steps);
    panel.append(el('p', 'iptv-hero-small', 'Home, Watching and Gaming keep working here — open the IPTV tab in the desktop app to add an M3U source.'));
    return panel;
  }

  /* ---------------------------------------------------- sidebar filter chips */

  let searchTimer = null;

  // The sidebar search input is recreated with every full page render, so its
  // listeners are (re)bound at creation time.
  function bindSearchInput(input) {
    input.addEventListener('input', () => {
      state.searchQuery = input.value;
      clearTimeout(searchTimer);
      searchTimer = setTimeout(() => {
        if (state.fullscreen) return;
        applyFilter();
        renderChannels();
        applyIptvSelection();
        updateHint();
      }, 80);
    });
    input.addEventListener('keydown', (event) => {
      event.stopPropagation();
      if (event.key === 'Escape') {
        event.preventDefault();
        if (input.value) {
          input.value = '';
          state.searchQuery = '';
          applyFilter();
          renderChannels();
          applyIptvSelection();
          updateHint();
        }
        input.blur();
      } else if (event.key === 'Enter') {
        event.preventDefault();
        input.blur();
        applyFilter();
        renderChannels();
        applyIptvSelection();
      }
    });
  }

  function renderFilters() {
    const box = document.querySelector('#iptv-chips');
    if (!box) return;
    box.replaceChildren();
    filterItems().forEach((item, index) => {
      const active = filterKey(state.filter) === item.key;
      const chip = el('button', `iptv-filter-chip${active ? ' active' : ''}`);
      chip.type = 'button';
      chip.dataset.index = String(index);
      chip.dataset.key = item.key;
      chip.append(el('span', 'iptv-filter-name', item.label), el('span', 'iptv-filter-count', pad(item.count, item.count > 999 ? 4 : 2)));
      chip.addEventListener('mouseenter', () => {
        if (state.zone === 'filters' && !state.fullscreen && state.chipIndex !== index) { state.chipIndex = index; applyIptvSelection(); }
      });
      chip.addEventListener('click', () => {
        state.chipIndex = index;
        state.zone = 'list';
        applyChip(index);
      });
      box.append(chip);
    });
  }

  function applyChip(index, { sound = true } = {}) {
    const items = filterItems();
    const item = items[clamp(index, 0, items.length - 1)];
    if (!item) return;
    state.chipIndex = clamp(index, 0, items.length - 1);
    state.filter = item.type === 'all' ? { type: 'all', group: null }
      : item.type === 'favorites' ? { type: 'favorites', group: null }
        : { type: 'group', group: item.group };
    state.selected = 0;
    applyFilter();
    renderFilters();
    renderChannels();
    applyIptvSelection();
    if (sound) sfx.confirm();
    setMessage(`IPTV · ${chipLabel(item)} · ${state.filtered.length} CHANNELS`);
  }

  /* --------------------------------------------------- virtual channel list */

  function buildChannelRow(channel, index) {
    const row = el('button', 'iptv-row');
    row.type = 'button';
    row.dataset.index = String(index);
    row.dataset.channelId = String(channel.id);
    if (!channel.playable) row.classList.add('unsupported');
    if (player.open && player.channel && player.channel.id === channel.id) row.classList.add('playing');

    const num = el('span', 'iptv-row-num', pad(index + 1, 3));
    const logo = el('span', 'iptv-row-logo');
    if (channel.tvgLogo) {
      const image = el('img');
      image.alt = '';
      image.loading = 'lazy';
      image.decoding = 'async';
      image.src = channel.tvgLogo;
      image.addEventListener('error', () => {
        image.remove();
        logo.textContent = initials(channel.name);
        logo.classList.add('fallback');
      });
      logo.append(image);
    } else {
      logo.textContent = initials(channel.name);
      logo.classList.add('fallback');
    }

    const main = el('span', 'iptv-row-main');
    const titleLine = el('span', 'iptv-row-title');
    titleLine.append(el('strong', '', channel.name));
    if (channel.favorite) titleLine.append(el('i', 'iptv-pin fav', '★'));
    if (!channel.playable) titleLine.append(el('i', 'iptv-pin warn', `${(channel.protocol || 'N/A').toUpperCase()} · UNSUPPORTED`));
    main.append(titleLine);

    const epg = el('span', 'iptv-row-epg');
    epg.dataset.epgFor = String(channel.id);
    epg.append(el('span', 'iptv-epg-now', 'Loading guide…'), el('span', 'iptv-epg-next', ''));
    main.append(epg);

    const side = el('span', 'iptv-row-side');
    if (player.open && player.channel && player.channel.id === channel.id) side.append(el('span', 'iptv-live-badge', '● LIVE'));
    else if (!channel.playable) side.append(el('span', 'iptv-state-off', 'N/A'));
    else side.append(el('span', 'iptv-row-play', '▶'));

    row.append(num, logo, main, side);

    row.addEventListener('mouseenter', () => {
      if (state.zone === 'list' && !state.fullscreen && state.selected !== index) {
        state.selected = index;
        applyIptvSelection();
      }
    });
    row.addEventListener('click', () => {
      state.zone = 'list';
      state.selected = index;
      applyIptvSelection();
      sfx.confirm();
      playChannel(channel, { user: true });
    });
    return row;
  }

  function renderWindow(container, items, selected, builder) {
    container.replaceChildren();
    const total = items.length;
    if (!total) return { start: 0, end: 0 };
    const viewCount = Math.max(2, Math.floor((container.clientHeight || 500) / ROW_PITCH));
    // Keep the selected row fully visible and let the window fill from the top
    // until the selection is near the bottom of the viewport.
    const start = clamp(selected - Math.max(0, viewCount - 2), 0, Math.max(0, total - viewCount));
    const end = Math.min(total, start + WINDOW_SIZE);
    if (start > 0) {
      const spacer = el('div', 'iptv-spacer');
      spacer.style.height = `${start * ROW_PITCH}px`;
      container.append(spacer);
    }
    for (let index = start; index < end; index += 1) container.append(builder(items[index], index));
    if (end < total) {
      const spacer = el('div', 'iptv-spacer');
      spacer.style.height = `${(total - end) * ROW_PITCH}px`;
      container.append(spacer);
    }
    return { start, end };
  }

  function renderChannels() {
    const list = document.querySelector('#iptv-channels');
    if (!list) return;
    const countNode = document.querySelector('#iptv-list-count');
    if (countNode) countNode.textContent = `${state.filtered.length} / ${state.all.length}`;
    if (!state.filtered.length) {
      list.replaceChildren();
      const empty = el('div', 'iptv-list-empty');
      if (!state.playlists.length) {
        empty.append(el('strong', '', 'NO SOURCE YET'), el('span', '', 'Press A or click ADD SOURCE to subscribe to an M3U playlist.'));
        const cta = el('button', 'iptv-cta small');
        cta.type = 'button';
        cta.append(el('span', '', '＋'), el('strong', '', 'ADD SOURCE'));
        cta.addEventListener('click', () => openSubscriptions());
        empty.append(cta);
      } else if (!state.all.length) {
        empty.append(el('strong', '', 'NO CHANNELS'), el('span', '', 'Open SOURCES and run SYNC to fetch this playlist again.'));
      } else if (state.searchQuery) {
        empty.append(el('strong', '', 'NO MATCHES'), el('span', '', `Nothing matches “${state.searchQuery}”. Clear the search to see all channels.`));
      } else if (state.filter.type === 'favorites') {
        empty.append(el('strong', '', 'NO FAVORITES YET'), el('span', '', 'Open the player controls and choose ★ FAVORITE to pin the selected channel.'));
      } else {
        empty.append(el('strong', '', 'GROUP EMPTY'), el('span', '', 'Pick another group in the filter row above.'));
      }
      list.append(empty);
      return;
    }
    state.selected = clamp(state.selected, 0, state.filtered.length - 1);
    const range = renderWindow(list, state.filtered, state.selected, buildChannelRow);
    paintEpgRows(list);
    requestVisibleEpg(state.filtered.slice(range.start, range.end).map((channel) => channel.id));
  }

  /* ------------------------------------------------------------------- EPG */

  function paintEpgCell(cell, channel) {
    const entry = state.epg.get(epgKey(channel.id));
    const nowEl = cell.querySelector('.iptv-epg-now');
    const nextEl = cell.querySelector('.iptv-epg-next');
    if (!nowEl || !nextEl) return;
    if (!entry) {
      nowEl.textContent = 'Loading guide…';
      nowEl.classList.add('dim');
      nextEl.textContent = '';
      return;
    }
    if (!entry.current && !entry.next) {
      nowEl.textContent = 'No guide data';
      nowEl.classList.add('dim');
      nextEl.textContent = '';
      return;
    }
    nowEl.classList.remove('dim');
    nowEl.textContent = entry.current ? `Now · ${entry.current.title}` : 'Now · —';
    nextEl.textContent = entry.next ? `Next · ${formatClock(entry.next.start)} ${entry.next.title}` : '';
  }

  function paintEpgRows(root = document) {
    root.querySelectorAll('[data-epg-for]').forEach((cell) => {
      const channelId = Number(cell.dataset.epgFor);
      const channel = state.all.find((item) => item.id === channelId);
      if (channel) paintEpgCell(cell, channel);
    });
  }

  function epgFresh(channelId) {
    const entry = state.epg.get(epgKey(channelId));
    return entry && Date.now() - entry.at <= EPG_TTL ? entry : null;
  }

  function requestVisibleEpg(channelIds, { force = false } = {}) {
    const api = bridge();
    const playlistId = state.activeId;
    if (!api || !playlistId || !channelIds.length) return;
    const nowMs = Date.now();
    const wanted = [];
    for (const id of channelIds) {
      const key = epgKey(id);
      const entry = state.epg.get(key);
      if (state.epgPending.has(key)) continue;
      if (force || !entry || nowMs - entry.at > EPG_TTL) wanted.push(id);
    }
    if (!wanted.length) return;
    for (const id of wanted) state.epgPending.add(epgKey(id));
    api.getNowNextBatch(playlistId, wanted.slice(0, 100)).then((res) => {
      for (const id of wanted) state.epgPending.delete(epgKey(id));
      if (state.activeId !== playlistId) return;
      const items = res?.ok ? res.items || {} : {};
      const stamp = Date.now();
      for (const id of wanted) {
        const value = items[String(id)];
        state.epg.set(epgKey(id), { current: value?.current || null, next: value?.next || null, at: stamp });
      }
      if (typeof ui !== 'undefined' && ui.page === 'iptv') {
        paintEpgRows(document.querySelector('#iptv-channels') || document);
        if (fs.open) { paintFsEpgRows(); updateDrawerEpg(); }
        if (player.open && player.channel && wanted.includes(player.channel.id)) {
          const cached = state.epg.get(epgKey(player.channel.id));
          if (cached) { player.epg = { current: cached.current, next: cached.next }; updateEpgBar(); updateFsInfo(); }
        }
      }
    }).catch(() => {
      for (const id of wanted) state.epgPending.delete(epgKey(id));
    });
  }

  /* ------------------------------------------------------------- selection */

  function applyIptvSelection() {
    if (state.fullscreen) { applyFullscreenSelection(); return; }
    const page = document.querySelector('.iptv-page');
    if (!page || !els.side) return;
    const navFocused = typeof ui !== 'undefined' && ui.area === 'nav';
    page.classList.toggle('zone-list', !navFocused && state.zone === 'list');
    page.classList.toggle('zone-filters', !navFocused && state.zone === 'filters');
    page.classList.toggle('zone-controls', !navFocused && state.zone === 'controls');
    if (els.chips) {
      els.chips.querySelectorAll('.iptv-filter-chip').forEach((node, index) => {
        const focused = !navFocused && state.zone === 'filters' && index === state.chipIndex;
        node.classList.toggle('selected', focused);
        if (focused) node.scrollIntoView({ block: 'nearest', inline: 'nearest' });
      });
    }
    const list = document.querySelector('#iptv-channels');
    if (list) {
      list.querySelectorAll('.iptv-row').forEach((node) => {
        node.classList.toggle('selected', !navFocused && state.zone === 'list' && Number(node.dataset.index) === state.selected);
      });
      if (!navFocused && state.zone === 'list') {
        const playing = list.querySelector('.iptv-row.playing.selected');
        const selected = list.querySelector('.iptv-row.selected');
        if (selected && !playing) selected.scrollIntoView({ block: 'nearest' });
      }
    }
    if (els.stage) {
      els.stage.querySelectorAll('.iptv-ctrl').forEach((node) => {
        node.classList.toggle('selected', !navFocused && state.zone === 'controls' && Number(node.dataset.index) === state.controlIndex);
      });
    }
  }

  function focusContent() {
    if (state.fullscreen) { applyFullscreenSelection(); return; }
    state.zone = state.sidebarCollapsed ? 'controls' : 'list';
    if (els.search && document.activeElement === els.search) els.search.blur();
    renderChannels();
    applyIptvSelection();
  }

  function focusSearch() {
    if (state.modal || state.fullscreen) return;
    if (state.sidebarCollapsed) setSidebarCollapsed(false);
    state.zone = 'list';
    applyIptvSelection();
    if (els.search) {
      els.search.focus();
      els.search.select();
    }
    setMessage('IPTV · SEARCH · TYPE TO FILTER · ESC CLEAR');
  }

  /* ------------------------------------------------------------- navigation */

  function moveSelection(delta) {
    if (!state.filtered.length) { sfx.deny(); return; }
    const next = state.selected + delta;
    if (next < 0 || next >= state.filtered.length) { sfx.deny(); return; }
    state.selected = next;
    sfx.move();
    renderChannels();
    applyIptvSelection();
  }

  function moveHorizontal(delta) {
    if (state.modal) { sfx.deny(); return; }
    if (state.fullscreen) { fsMoveHorizontal(delta); return; }
    if (state.zone === 'list') {
      if (delta > 0) {
        // Entering the player controls always starts on FULLSCREEN (the first
        // and most prominent control at the top-right of the player).
        state.zone = 'controls';
        state.controlIndex = 0;
        sfx.move();
        applyIptvSelection();
      } else {
        state.zone = 'filters';
        state.chipIndex = indexForFilter(filterItems(), state.filter);
        sfx.move();
        applyIptvSelection();
      }
      return;
    }
    if (state.zone === 'filters') {
      const items = filterItems();
      const next = state.chipIndex + delta;
      if (next < 0 || next >= items.length) { sfx.deny(); return; }
      state.chipIndex = next;
      sfx.move();
      applyIptvSelection();
      return;
    }
    // controls
    if (delta < 0) {
      if (!state.sidebarCollapsed) {
        state.zone = 'list';
        sfx.move();
        applyIptvSelection();
      } else if (state.controlIndex > 0) {
        state.controlIndex -= 1;
        sfx.move();
        applyIptvSelection();
      } else sfx.deny();
      return;
    }
    const next = state.controlIndex + 1;
    if (next >= CONTROLS.length) { sfx.deny(); return; }
    state.controlIndex = next;
    sfx.move();
    applyIptvSelection();
  }

  function moveVertical(delta) {
    if (state.modal) { sfx.deny(); return 'handled'; }
    if (state.fullscreen) { fsMoveVertical(delta); return 'handled'; }
    if (state.zone === 'filters') {
      if (delta < 0) return 'nav';
      state.zone = 'list';
      sfx.move();
      applyIptvSelection();
      return 'handled';
    }
    if (state.zone === 'controls') {
      const next = state.controlIndex + delta;
      if (next < 0 || next >= CONTROLS.length) { sfx.deny(); return 'handled'; }
      state.controlIndex = next;
      sfx.move();
      applyIptvSelection();
      return 'handled';
    }
    // list
    if (!state.filtered.length) {
      if (delta < 0) {
        if (state.playlists.length) {
          state.zone = 'filters';
          state.chipIndex = indexForFilter(filterItems(), state.filter);
        }
        sfx.move();
        applyIptvSelection();
      } else sfx.deny();
      return 'handled';
    }
    const next = state.selected + delta;
    if (delta < 0 && next < 0) {
      state.zone = 'filters';
      state.chipIndex = indexForFilter(filterItems(), state.filter);
      sfx.move();
      applyIptvSelection();
      return 'handled';
    }
    if (next < 0 || next >= state.filtered.length) { sfx.deny(); return 'handled'; }
    state.selected = next;
    sfx.move();
    renderChannels();
    applyIptvSelection();
    return 'handled';
  }

  function toggleSidebar() {
    if (state.fullscreen) return;
    setSidebarCollapsed(!state.sidebarCollapsed);
  }

  function setSidebarCollapsed(collapsed, { sound = true } = {}) {
    state.sidebarCollapsed = Boolean(collapsed);
    if (els.workspace) els.workspace.classList.toggle('side-collapsed', state.sidebarCollapsed);
    if (state.sidebarCollapsed) {
      state.zone = 'controls';
      state.controlIndex = clamp(state.controlIndex, 0, CONTROLS.length - 1);
      if (els.search && document.activeElement === els.search) els.search.blur();
    } else {
      state.zone = 'list';
      renderChannels();
    }
    updateControlLabels();
    applyIptvSelection();
    if (sound) sfx.navIn();
    setMessage(state.sidebarCollapsed ? 'IPTV · SIDEBAR HIDDEN · ←→ CONTROLS · B SHOW' : 'IPTV · SIDEBAR SHOWN · D-PAD CHANNELS');
  }

  function toggleFavoriteSelected() {
    const channel = (player.open && player.channel) || state.filtered[state.selected] || null;
    if (!channel) { sfx.deny(); return; }
    return toggleFavorite(channel);
  }

  async function toggleFavorite(channel) {
    const api = bridge();
    if (!api || !channel) { sfx.deny(); return; }
    const result = await api.setFavorite(channel.id, !channel.favorite);
    if (!result?.ok) {
      sfx.error();
      setNotice(`FAVORITE FAILED · ${result?.message || 'Unknown error'}`, 'error');
      return;
    }
    channel.favorite = Boolean(result.channel.favorite);
    const playlist = activePlaylist();
    if (playlist) playlist.favoriteCount = state.all.filter((item) => item.favorite).length;
    applyFilter({ keepId: channel.id });
    renderFilters();
    renderChannels();
    renderSidebarHead();
    updateControlLabels();
    applyIptvSelection();
    if (fs.open) { renderDrawerChips(); renderDrawerList(); updateDrawerEpg(); }
    sfx.confirm();
    setNotice(channel.favorite ? `★ PINNED FAVORITE · ${channel.name}` : `☆ REMOVED FAVORITE · ${channel.name}`, 'ok');
    setMessage(channel.favorite ? `IPTV · FAVORITE ADDED · ${channel.name}` : `IPTV · FAVORITE REMOVED · ${channel.name}`);
  }

  function syncActive() {
    const api = bridge();
    const playlist = activePlaylist();
    if (!api || !playlist || state.busy) { sfx.deny(); return; }
    state.busy = 'sync';
    setNotice('SYNCING SUBSCRIPTION…', 'busy');
    setMessage(`IPTV · SYNCING SUBSCRIPTION · ${playlist.name}`);
    api.refreshPlaylist(playlist.id).then(async (result) => {
      if (result?.ok) {
        await reloadLibrary({ keepChannelId: player.channel?.id ?? state.filtered[state.selected]?.id ?? null });
        if (typeof ui !== 'undefined' && ui.page === 'iptv') render();
        sfx.confirm();
        const note = `SYNC OK · ${result.counts?.total ?? result.playlist?.channelCount ?? 0} CHANNELS${result.counts?.added ? ` · +${result.counts.added} NEW` : ''}${result.counts?.removed ? ` · −${result.counts.removed} REMOVED` : ''}`;
        setNotice(note, 'ok');
        setMessage(`IPTV · ${note}`);
        scheduleGuideFollowUp();
      } else if (result?.code === 'INITIALIZING') {
        sfx.error();
        setNotice(`SERVICE INITIALIZING (503) · ${result.message}`, 'warn');
        setMessage('IPTV · SERVICE STILL STARTING');
      } else {
        sfx.error();
        await reloadPlaylistMeta();
        setNotice(`SYNC FAILED · ${result?.message || 'Unknown error'}${result?.playlist?.channelCount ? ' · CACHED CHANNELS KEPT' : ''}`, 'error');
        setMessage(`IPTV · SYNC FAILED · ${result?.message || 'Unknown error'}`);
      }
    }).catch((error) => {
      sfx.error();
      setNotice(`SYNC FAILED · ${error?.message || error}`, 'error');
    }).finally(() => {
      state.busy = null;
      updateHint();
    });
  }

  function refreshGuideActive() {
    const api = bridge();
    const playlist = activePlaylist();
    if (!api || !playlist || state.busy) { sfx.deny(); return; }
    if (!playlist.epgUrl) {
      sfx.deny();
      setNotice('NO EPG URL · OPEN SOURCES TO ADD AN XMLTV GUIDE URL', 'warn');
      return;
    }
    state.busy = 'guide';
    setNotice('REFRESHING EPG GUIDE…', 'busy');
    setMessage(`IPTV · REFRESHING EPG GUIDE · ${playlist.name}`);
    api.refreshEpg(playlist.id).then(async (result) => {
      await reloadPlaylistMeta();
      if (result?.ok) {
        state.epg.clear();
        if (typeof ui !== 'undefined' && ui.page === 'iptv') {
          renderChannels();
          paintFsEpg();
          if (player.open) refreshPlayerEpg();
          else updateStage();
        }
        sfx.confirm();
        const count = result.guide?.programs ?? result.playlist?.epgProgramCount ?? 0;
        setNotice(`GUIDE OK · ${formatCount(count)} PROGRAMMES PARSED`, 'ok');
        setMessage(`IPTV · EPG UPDATED · ${count} PROGRAMMES`);
      } else {
        sfx.error();
        setNotice(`GUIDE FAILED · ${result?.message || 'Unknown error'}${playlist.epgProgramCount ? ' · PREVIOUS GUIDE KEPT' : ''}`, 'error');
        setMessage(`IPTV · EPG FAILED · ${result?.message || 'Unknown error'}`);
      }
    }).catch((error) => {
      sfx.error();
      setNotice(`GUIDE FAILED · ${error?.message || error}`, 'error');
    }).finally(() => {
      state.busy = null;
      updateHint();
    });
  }

  function controlAction(id) {
    if (id === 'fullscreen') { enterFullscreen(); return; }
    if (id === 'favorite') { toggleFavoriteSelected(); return; }
    if (id === 'mute') { toggleMute(); return; }
    if (id === 'sidebar') { toggleSidebar(); return; }
    if (id === 'retry') {
      if (player.open && player.channel) { retryPlayback(); return; }
      const channel = state.filtered[state.selected];
      if (channel) { playChannel(channel, { user: true }); return; }
      sfx.deny();
      return;
    }
    if (id === 'sources') { openSubscriptions(); return; }
  }

  function activate() {
    if (state.modal === 'subscriptions') { sfx.deny(); return; }
    if (state.fullscreen) { fsActivate(); return; }
    if (state.zone === 'filters') {
      const items = filterItems();
      const item = items[state.chipIndex];
      if (!item) { sfx.deny(); return; }
      state.filter = item.type === 'all' ? { type: 'all', group: null }
        : item.type === 'favorites' ? { type: 'favorites', group: null }
          : { type: 'group', group: item.group };
      state.selected = 0;
      applyFilter();
      sfx.confirm();
      setMessage(`IPTV · ${chipLabel(item)} · ${state.filtered.length} CHANNELS`);
      state.zone = 'list';
      renderFilters();
      renderChannels();
      applyIptvSelection();
      return;
    }
    if (state.zone === 'controls') {
      sfx.confirm();
      controlAction(CONTROLS[clamp(state.controlIndex, 0, CONTROLS.length - 1)].id);
      return;
    }
    // list
    const channel = state.filtered[state.selected];
    if (!channel) {
      sfx.confirm();
      if (!state.playlists.length) openSubscriptions();
      else sfx.deny();
      return;
    }
    if (!channel.playable) {
      sfx.deny();
      setNotice(`${channel.name} · ${channel.unsupportedReason}`, 'warn');
      setMessage(`IPTV · UNSUPPORTED SOURCE · ${channel.name}`);
      return;
    }
    sfx.confirm();
    playChannel(channel, { user: true });
  }

  function handleBack() {
    if (state.modal === 'subscriptions') { sfx.back(); closeSubscriptions(); return true; }
    if (state.fullscreen) { fsBack(); return true; }
    if (els.search && document.activeElement === els.search) {
      els.search.blur();
      return true;
    }
    if (state.zone === 'controls') {
      sfx.back();
      if (state.sidebarCollapsed) { setSidebarCollapsed(false, { sound: false }); return true; }
      state.zone = 'list';
      applyIptvSelection();
      return true;
    }
    if (state.zone === 'filters') {
      sfx.back();
      state.zone = 'list';
      applyIptvSelection();
      return true;
    }
    // B never leaves the app from the IPTV page: in the list it collapses the
    // sidebar (player controls become focused); pressing B again brings it back.
    sfx.back();
    setSidebarCollapsed(!state.sidebarCollapsed, { sound: false });
    return true;
  }

  function handleView() {
    if (state.modal) return;
    if (state.fullscreen) { fsToggleDrawer(); return; }
    focusSearch();
  }

  function onEnter() {
    state.needAutoPlay = true;
    if (bridge() && state.ready) {
      state.zone = state.sidebarCollapsed ? 'controls' : 'list';
      state.chipIndex = indexForFilter(filterItems(), state.filter);
      state.selected = clamp(state.selected, 0, Math.max(0, state.filtered.length - 1));
    }
  }

  function onLeave() {
    if (state.modal === 'subscriptions') closeSubscriptions({ silent: true });
    if (state.fullscreen) exitFullscreen({ silent: true });
    if (player.channel) state.lastPlayedId = player.channel.id;
    stopPlayback();
    state.notice = null;
    state.needAutoPlay = true;
  }

  /* --------------------------------------------------------- autoplay picker */

  function looksHevc(channel) {
    return /hevc|h\.?265|x265/i.test(`${channel.name} ${channel.group}`);
  }

  function pickAutoplayChannel() {
    const playable = state.all.filter((channel) => channel.playable);
    if (!playable.length) return null;
    const last = playable.find((channel) => channel.id === state.lastPlayedId);
    if (last) return last;
    const favourite = playable.find((channel) => channel.favorite) || null;
    if (favourite) return favourite;
    const h264 = playable.find((channel) => channel.kind === 'hls' && !looksHevc(channel)) || playable.find((channel) => !looksHevc(channel));
    return h264 || playable[0];
  }

  function maybeAutoPlay() {
    if (!state.needAutoPlay || player.open || !bridge() || !state.ready) return;
    if (typeof ui === 'undefined' || ui.page !== 'iptv' || state.modal) return;
    if (!state.activeId || !state.all.length) return;
    const channel = pickAutoplayChannel();
    if (!channel) return;
    state.needAutoPlay = false;
    playChannel(channel, { auto: true });
  }

  /* ------------------------------------------------------------------ player */

  function createStageDom() {
    if (els.stage) return;
    const stage = el('section', 'iptv-stage');
    stage.id = 'iptv-stage';
    stage.dataset.state = 'idle';
    stage.innerHTML = `
      <div class="iptv-screen" id="iptv-screen">
        <video id="iptv-video" playsinline preload="auto"></video>
        <div class="iptv-screen-shade" aria-hidden="true"></div>
        <div class="iptv-screen-top">
          <div class="iptv-brand">
            <span class="brand-face" aria-hidden="true"><i></i><i></i></span>
            <span class="iptv-brand-word">Relay TV</span>
            <span class="iptv-live-badge"><i></i>LIVE</span>
          </div>
          <div class="iptv-ctrls" id="iptv-ctrls" role="toolbar" aria-label="Player controls"></div>
        </div>
        <div class="iptv-screen-caption">
          <span class="iptv-caption-group" id="iptv-caption-group">IPTV</span>
          <h1 class="iptv-caption-name" id="iptv-caption-name">No channel</h1>
        </div>
        <div class="iptv-screen-status" id="iptv-screen-status" hidden><div class="iptv-status-panel" id="iptv-status-panel"></div></div>
        <div class="iptv-fs-osd" id="iptv-fs-osd">
          <div class="iptv-fs-top">
            <div class="iptv-fs-info">
              <span class="iptv-fs-brand">RELAY TV · LIVE</span>
              <h2 id="iptv-fs-channel">—</h2>
              <div class="iptv-fs-epg" id="iptv-fs-epg"><span id="iptv-fs-now">NOW —</span><span id="iptv-fs-next">NEXT —</span></div>
            </div>
            <div class="iptv-fs-actions">
              <button type="button" class="iptv-pbtn" data-fs-act="drawer">☰ CH LIST</button>
              <button type="button" class="iptv-pbtn primary" data-fs-act="exit">⛶ EXIT FULLSCREEN</button>
            </div>
          </div>
          <div class="iptv-fs-hint" id="iptv-fs-hint">OK / A Channel list · B Exit fullscreen · F Fullscreen</div>
        </div>
        <div class="iptv-drawer" id="iptv-drawer" hidden>
          <div class="iptv-drawer-head">
            <div><span class="iptv-kicker">RELAY TV · CHANNEL LIST</span><h2 id="iptv-drawer-title">Channels</h2></div>
            <span class="iptv-drawer-meta" id="iptv-drawer-meta"></span>
          </div>
          <div class="iptv-chips iptv-drawer-chips" id="iptv-drawer-chips"></div>
          <div class="iptv-drawer-list" id="iptv-drawer-list"></div>
          <div class="iptv-drawer-epg" id="iptv-drawer-epg"></div>
          <div class="iptv-drawer-hint">↑↓ Select · <b>A</b> Watch &amp; close · ←→ Group · <b>B</b> Close panel (B again exits fullscreen)</div>
        </div>
      </div>
      <div class="iptv-epgbar" id="iptv-epgbar">
        <div class="iptv-epg-now-block">
          <div class="iptv-epg-line"><span class="iptv-epg-tag">NOW</span><strong class="iptv-epg-title" id="iptv-epg-title">No programme information</strong><span class="iptv-epg-time" id="iptv-epg-time"></span></div>
          <div class="iptv-epg-desc" id="iptv-epg-desc"></div>
          <div class="iptv-epg-track"><i id="iptv-epg-progress"></i></div>
        </div>
        <div class="iptv-epg-next-block">
          <div class="iptv-epg-line"><span class="iptv-epg-tag next">NEXT</span><strong class="iptv-epg-next-title" id="iptv-epg-next-title">—</strong></div>
          <div class="iptv-epg-next-time" id="iptv-epg-next-time"></div>
        </div>
      </div>
      <div class="iptv-controls-hint" id="iptv-hint">←→ CONTROLS · A WATCH · B HIDE SIDEBAR · F FULLSCREEN</div>`;
    els.stage = stage;
    els.screen = stage.querySelector('#iptv-screen');
    els.video = stage.querySelector('#iptv-video');
    els.ctrls = stage.querySelector('#iptv-ctrls');
    els.captionGroup = stage.querySelector('#iptv-caption-group');
    els.captionName = stage.querySelector('#iptv-caption-name');
    els.status = stage.querySelector('#iptv-screen-status');
    els.panel = stage.querySelector('#iptv-status-panel');
    els.osd = stage.querySelector('#iptv-fs-osd');
    els.fsChannel = stage.querySelector('#iptv-fs-channel');
    els.fsNow = stage.querySelector('#iptv-fs-now');
    els.fsNext = stage.querySelector('#iptv-fs-next');
    els.drawer = stage.querySelector('#iptv-drawer');
    els.drawerMeta = stage.querySelector('#iptv-drawer-meta');
    els.drawerChips = stage.querySelector('#iptv-drawer-chips');
    els.drawerList = stage.querySelector('#iptv-drawer-list');
    els.drawerEpg = stage.querySelector('#iptv-drawer-epg');
    els.epgTitle = stage.querySelector('#iptv-epg-title');
    els.epgTime = stage.querySelector('#iptv-epg-time');
    els.epgDesc = stage.querySelector('#iptv-epg-desc');
    els.epgProgress = stage.querySelector('#iptv-epg-progress');
    els.epgNextTitle = stage.querySelector('#iptv-epg-next-title');
    els.epgNextTime = stage.querySelector('#iptv-epg-next-time');
    els.hint = stage.querySelector('#iptv-hint');

    CONTROLS.forEach((control, index) => {
      const button = el('button', 'iptv-ctrl');
      button.type = 'button';
      button.dataset.ctrl = control.id;
      button.dataset.index = String(index);
      button.textContent = control.label;
      button.addEventListener('mouseenter', () => {
        if (state.zone === 'controls' && !state.fullscreen && state.controlIndex !== index) { state.controlIndex = index; applyIptvSelection(); }
      });
      button.addEventListener('click', () => {
        if (state.fullscreen) return;
        state.zone = 'controls';
        state.controlIndex = index;
        applyIptvSelection();
        controlAction(control.id);
      });
      els.ctrls.append(button);
    });

    stage.querySelectorAll('[data-fs-act]').forEach((button) => {
      button.addEventListener('click', (event) => {
        event.stopPropagation();
        pokeFullscreen();
        if (button.dataset.fsAct === 'drawer') fsToggleDrawer();
        else if (button.dataset.fsAct === 'exit') exitFullscreen();
      });
    });
    stage.addEventListener('mousemove', () => { if (state.fullscreen) pokeFullscreen(); });
    stage.addEventListener('click', (event) => {
      if (!state.fullscreen) return;
      if (event.target.closest('button') || event.target.closest('#iptv-drawer')) return;
      pokeFullscreen();
    });

    els.panel.addEventListener('click', (event) => {
      const button = event.target.closest('[data-panel-act]');
      if (!button) return;
      const action = button.dataset.panelAct;
      if (action === 'retry') controlAction('retry');
      else if (action === 'sources') openSubscriptions();
      else if (action === 'favorite') toggleFavoriteSelected();
      else if (action === 'next') stepChannel(1);
      else if (action === 'prev') stepChannel(-1);
    });

    els.drawerList.addEventListener('wheel', (event) => {
      if (!fs.open) return;
      event.preventDefault();
      fsMoveSelection(event.deltaY > 0 ? 3 : -3);
    }, { passive: false });
    els.drawerChips.addEventListener('wheel', (event) => {
      if (!fs.open) return;
      // Horizontal wheel / shift-wheel scrolls the chip row; plain wheel changes group.
      event.preventDefault();
      fsCycleGroup(event.deltaY > 0 ? 1 : -1);
    }, { passive: false });

    const video = els.video;
    video.addEventListener('playing', () => {
      if (!player.open) return;
      player.started = true;
      clearTimeout(player.loadingTimer);
      if (player.state === 'loading' || player.state === 'buffering') setPlayerState('playing');
    });
    video.addEventListener('waiting', () => {
      if (!player.open || !player.started || player.state !== 'playing') return;
      setPlayerState('buffering');
    });
    video.addEventListener('error', () => {
      if (!player.open || !player.channel || player.channel.kind !== 'native') return;
      failPlayback('native', { nativeCode: video.error?.code || 0 });
    });
  }

  function ensureStage() {
    createStageDom();
  }

  function updateControlLabels() {
    if (!els.ctrls) return;
    els.ctrls.querySelectorAll('.iptv-ctrl').forEach((button) => {
      const id = button.dataset.ctrl;
      if (id === 'fullscreen') button.textContent = state.fullscreen ? '⛶ EXIT FULLSCREEN' : '⛶ FULLSCREEN';
      else if (id === 'mute') button.textContent = state.muted ? '🔇 MUTED' : '♪ SOUND ON';
      else if (id === 'sidebar') button.textContent = state.sidebarCollapsed ? '⟩ SHOW SIDEBAR' : '⟨ HIDE SIDEBAR';
      else if (id === 'favorite') {
        const channel = (player.open && player.channel) || state.filtered[state.selected] || null;
        button.textContent = channel?.favorite ? '★ FAVORITED' : '★ FAVORITE';
      }
      button.classList.toggle('on', id === 'mute' ? state.muted : id === 'sidebar' ? state.sidebarCollapsed : id === 'favorite' ? Boolean(((player.open && player.channel) || state.filtered[state.selected])?.favorite) : false);
    });
  }

  function updateCaption() {
    if (!els.captionName) return;
    const channel = player.open ? player.channel : null;
    if (channel) {
      els.captionGroup.textContent = `${channel.favorite ? '★ ' : ''}${channel.group || 'IPTV'} · ${channel.kind === 'native' ? 'MP4' : 'HLS'}`;
      els.captionName.textContent = channel.name;
    } else if (!state.playlists.length) {
      els.captionGroup.textContent = 'RELAY TV · IPTV';
      els.captionName.textContent = 'No source yet';
    } else if (!state.all.length) {
      els.captionGroup.textContent = 'RELAY TV · IPTV';
      els.captionName.textContent = 'No channels';
    } else {
      els.captionGroup.textContent = currentFilterLabel();
      els.captionName.textContent = 'Press A on a channel to watch';
    }
  }

  function updateEpgBar() {
    if (!els.epgTitle) return;
    const channel = player.open ? player.channel : null;
    if (!channel) {
      els.epgTitle.textContent = state.all.length ? 'Select a channel to see its programme guide' : 'No programme information';
      els.epgTime.textContent = '';
      els.epgDesc.textContent = '';
      els.epgProgress.style.width = '0%';
      els.epgNextTitle.textContent = '—';
      els.epgNextTime.textContent = '';
      return;
    }
    const epg = player.epg;
    if (!epg) {
      els.epgTitle.textContent = 'Loading programme guide…';
      els.epgTime.textContent = '';
      els.epgDesc.textContent = '';
      els.epgProgress.style.width = '0%';
      els.epgNextTitle.textContent = '…';
      els.epgNextTime.textContent = '';
      return;
    }
    if (!epg.current && !epg.next) {
      els.epgTitle.textContent = 'No EPG data for this channel';
      els.epgTime.textContent = '';
      els.epgDesc.textContent = 'The subscription may not include a guide for this channel, or the EPG is still loading.';
      els.epgProgress.style.width = '0%';
      els.epgNextTitle.textContent = '—';
      els.epgNextTime.textContent = '';
      return;
    }
    if (epg.current) {
      els.epgTitle.textContent = epg.current.title;
      els.epgTime.textContent = `${formatClock(epg.current.start)} – ${formatClock(epg.current.stop)}`;
      els.epgDesc.textContent = epg.current.description || '';
      const span = epg.current.stop - epg.current.start;
      els.epgProgress.style.width = `${Math.round((span > 0 ? clamp((Date.now() - epg.current.start) / span, 0, 1) : 0) * 100)}%`;
    } else {
      els.epgTitle.textContent = 'No programme on air';
      els.epgTime.textContent = '';
      els.epgDesc.textContent = '';
      els.epgProgress.style.width = '0%';
    }
    if (epg.next) {
      els.epgNextTitle.textContent = epg.next.title;
      els.epgNextTime.textContent = `${formatClock(epg.next.start)} – ${formatClock(epg.next.stop)}`;
    } else {
      els.epgNextTitle.textContent = 'No upcoming programme';
      els.epgNextTime.textContent = '';
    }
  }

  function updateFsInfo() {
    if (!els.fsChannel) return;
    const channel = player.open ? player.channel : null;
    els.fsChannel.textContent = channel ? channel.name : 'No channel';
    const epg = channel ? player.epg : null;
    if (!channel || !epg || (!epg.current && !epg.next)) {
      els.fsNow.textContent = channel ? 'NOW · No programme information' : 'NOW —';
      els.fsNext.textContent = '';
      return;
    }
    els.fsNow.textContent = epg.current ? `NOW ${formatClock(epg.current.start)}–${formatClock(epg.current.stop)} · ${epg.current.title}` : 'NOW —';
    els.fsNext.textContent = epg.next ? `NEXT ${formatClock(epg.next.start)} · ${epg.next.title}` : '';
  }

  function paintFsEpg() {
    updateFsInfo();
  }

  function setPlayerState(kind, payload = {}) {
    if (!els.stage) return;
    player.state = kind;
    els.stage.dataset.state = kind;
    if (kind === 'playing') {
      els.status.hidden = true;
      els.panel.replaceChildren();
      return;
    }
    els.status.hidden = false;
    els.panel.replaceChildren();
    const panel = els.panel;

    if (kind === 'loading' || kind === 'buffering') {
      const loader = el('div', 'iptv-loader');
      loader.append(el('span', 'iptv-loader-ring'));
      const copy = el('div', 'iptv-loader-copy');
      copy.append(el('span', 'iptv-kicker', kind === 'buffering' ? 'RELAY TV · BUFFERING' : 'RELAY TV · TUNING'));
      copy.append(el('strong', '', payload.title || (kind === 'buffering' ? 'Stream stalled — reconnecting' : 'Connecting to channel')));
      copy.append(el('p', '', payload.text || ''));
      loader.append(copy);
      panel.append(loader);
      return;
    }

    if (kind === 'idle') {
      const block = el('div', 'iptv-idle');
      block.append(el('span', 'iptv-kicker', payload.kicker || 'RELAY TV · IPTV'));
      block.append(el('h2', '', payload.title || 'No channel playing'));
      block.append(el('p', '', payload.text || ''));
      const actions = el('div', 'iptv-status-actions');
      if (payload.action === 'sources') {
        const button = el('button', 'iptv-pbtn primary');
        button.type = 'button';
        button.dataset.panelAct = 'sources';
        button.textContent = '＋ ADD SUBSCRIPTION';
        actions.append(button);
      }
      if (actions.childElementCount) block.append(actions);
      panel.append(block);
      return;
    }

    // error / hevc
    const block = el('div', 'iptv-error');
    block.append(el('span', `iptv-badge ${kind === 'hevc' ? 'cyan' : 'red'}`, payload.badge || (kind === 'hevc' ? 'H.265 / HEVC' : 'STREAM ERROR')));
    block.append(el('h2', '', payload.title || 'Playback error'));
    block.append(el('p', '', payload.message || 'The channel could not be played.'));
    if (payload.detail) {
      const detail = el('code', 'iptv-error-detail', payload.detail);
      detail.title = payload.detail;
      block.append(detail);
    }
    const actions = el('div', 'iptv-status-actions');
    const retry = el('button', 'iptv-pbtn primary'); retry.type = 'button'; retry.dataset.panelAct = 'retry'; retry.textContent = '⟳ RETRY';
    const prev = el('button', 'iptv-pbtn'); prev.type = 'button'; prev.dataset.panelAct = 'prev'; prev.textContent = '◀ PREV CHANNEL';
    const next = el('button', 'iptv-pbtn'); next.type = 'button'; next.dataset.panelAct = 'next'; next.textContent = 'NEXT CHANNEL ▶';
    actions.append(retry, prev, next);
    if (state.fullscreen) {
      const list = el('button', 'iptv-pbtn'); list.type = 'button'; list.dataset.fsAct = 'drawer'; list.textContent = '☰ CH LIST';
      list.addEventListener('click', (event) => { event.stopPropagation(); fsToggleDrawer(); });
      actions.append(list);
    }
    block.append(actions);
    panel.append(block);
  }

  function idleState() {
    if (!state.playlists.length) {
      return { kind: 'idle', kicker: 'IPTV · NO SOURCE YET', title: 'ADD YOUR FIRST PLAYLIST', text: 'Paste an M3U subscription URL (parameters such as ?relay=2 are stored exactly as written) and an optional XMLTV guide URL. Channels, favourites and EPG stay on this PC.', action: 'sources' };
    }
    if (!state.all.length) {
      return { kind: 'idle', kicker: 'IPTV · EMPTY LIBRARY', title: 'NO CHANNELS IN THIS SOURCE', text: 'Open SOURCES and run SYNC to fetch the playlist again, or choose another subscription.', action: 'sources' };
    }
    return { kind: 'idle', kicker: 'RELAY TV · IPTV', title: 'PICK A CHANNEL TO START WATCHING', text: 'Move through the channel list on the left and press A (or click a channel). The player stays here and switches streams without leaving this page.', action: null };
  }

  function updateStage() {
    if (!els.stage) return;
    updateControlLabels();
    updateCaption();
    if (!player.open || !player.channel) {
      if (!player.open) setPlayerState('idle', idleState());
      updateEpgBar();
      updateFsInfo();
      applyFullscreenUi();
      return;
    }
    updateEpgBar();
    updateFsInfo();
    applyFullscreenUi();
  }

  /* ---------------------------------------------------------- streaming core */

  function extractServerMessage(body) {
    if (typeof body !== 'string') {
      if (body == null) return '';
      try { body = typeof body === 'object' ? JSON.stringify(body) : String(body); } catch { body = String(body); }
    }
    const text = body.replace(/\u0000+$/g, '').replace(/^\uFEFF/, '').trim();
    if (!text) return '';
    if (text.startsWith('{') || text.startsWith('[') || text.startsWith('"')) {
      try {
        const parsed = JSON.parse(text);
        if (typeof parsed === 'string') return parsed.trim();
        const message = parsed.message || parsed.error || parsed.msg || parsed.desc || parsed.detail || parsed.reason;
        if (typeof message === 'string' && message.trim()) return message.trim();
        return text;
      } catch {}
    }
    if (text.startsWith('<')) return text.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim();
    return text;
  }

  /**
   * Turn an hls.js / native / timeout failure into a readable, classified
   * message. Also exposed as window.RelayIptv.describeFailure for tests.
   */
  function describeFailure(kind, data) {
    if (kind === 'timeout') {
      return {
        badge: 'TIMEOUT · 20S',
        title: 'STREAM TIMEOUT',
        message: 'No video started within 20 seconds. The channel may be offline, the IPTV server may still be resolving it, or the network is slow. Press Retry — after a server restart the first attempt often needs one retry.',
        detail: '',
      };
    }
    if (kind === 'no-hls') {
      return {
        badge: 'HLS UNAVAILABLE',
        title: 'PLAYER NOT SUPPORTED',
        message: 'HLS playback is not available in this runtime. Open Relay TV in Electron to watch HLS channels.',
        detail: '',
      };
    }
    if (kind === 'play') {
      const name = data?.name || 'Error';
      return {
        badge: 'AUTOPLAY',
        title: 'STREAM DID NOT START',
        message: `The player refused to start this channel (${name}). Press Retry to try again.`,
        detail: String(data?.message || '').slice(0, 300),
      };
    }
    if (kind === 'native' && data?.nativeCode) {
      const code = Number(data.nativeCode);
      const map = { 1: 'loading was aborted', 2: 'network error', 3: 'video decoding failed', 4: 'the source format is not supported' };
      return {
        badge: 'MEDIA ERROR',
        title: 'STREAM COULD NOT BE DECODED',
        message: `The built-in player could not play this file (${map[code] || `code ${code}`}). It may be offline, geo-blocked or use an unsupported codec.`,
        detail: '',
      };
    }

    const response = data?.response || {};
    const status = Number(response.code || response.status || 0);
    const statusText = String(response.text || '').replace(/\s+/g, ' ').trim();
    let body = response.data;
    if (body instanceof ArrayBuffer) {
      try { body = new TextDecoder().decode(body); } catch { body = ''; }
    } else if (ArrayBuffer.isView(body)) {
      try { body = new TextDecoder().decode(body); } catch { body = ''; }
    }
    const raw = extractServerMessage(body || response.body || '').replace(/\s+/g, ' ').slice(0, 400);
    const details = String(data?.details || data?.reason || data?.message || '').replace(/\s+/g, ' ').slice(0, 300);
    const haystack = `${raw} ${details}`;

    if (/批量探测|暂停解析|疑似播放器/.test(haystack)) {
      return {
        badge: 'ANTI-PROBE GUARD',
        title: 'SERVER PAUSED CHANNEL RESOLUTION',
        message: 'The IPTV server paused channel resolution because too many different channels were opened in a short time (its anti-bulk-probe guard). Stop switching for about 5–10 seconds, then press RETRY. Relay TV never probes channels in the background.',
        detail: raw || details,
      };
    }
    if (/error\s*code[:\s]*1034|["']?code["']?\s*[:=]\s*["']?1034|^\s*1034\b/i.test(haystack)) {
      return {
        badge: 'ERROR 1034',
        title: 'PLAYBACK IP REJECTED',
        message: 'The stream server rejected this playback with error code 1034: the player IP does not match the signing IP (or the region is restricted). Use the fully relayed subscription URL (?relay=2), then run SYNC from SOURCES.',
        detail: raw || details,
      };
    }
    if (/版权|copyright|region|geo[- ]?block|地区|區域/.test(haystack)) {
      return {
        badge: 'COPYRIGHT / REGION',
        title: 'PROGRAMME BLOCKED BY PROVIDER',
        message: `The provider blocked this stream (copyright or region restriction): ${raw || details}`,
        detail: '',
      };
    }
    if (raw) {
      return {
        badge: status ? `HTTP ${status}` : 'STREAM MESSAGE',
        title: 'CHANNEL COULD NOT BE PLAYED',
        message: raw,
        detail: details && details !== raw ? details : '',
      };
    }
    if (status) {
      return {
        badge: `HTTP ${status}`,
        title: 'STREAM SERVER ERROR',
        message: `The stream server returned HTTP ${status}${statusText ? ` ${statusText}` : ''}. The channel may be offline or temporarily unavailable. Press Retry.`,
        detail: details,
      };
    }
    const type = data?.type ? String(data.type).replace(/_/g, ' ') : kind;
    return {
      badge: 'STREAM ERROR',
      title: 'CHANNEL COULD NOT BE PLAYED',
      message: `The stream could not be played (${type}${data?.details ? `: ${data.details}` : ''}). The channel may be offline, use an unsupported codec, or need the ?relay=2 subscription.`,
      detail: '',
    };
  }

  function stopStream() {
    player.generation += 1;
    clearTimeout(player.loadingTimer);
    player.loadingTimer = null;
    const hls = player.hls;
    player.hls = null;
    if (hls) { try { hls.destroy(); } catch {} }
    const video = els.video;
    if (!video) return;
    try { video.pause(); } catch {}
    try { video.removeAttribute('src'); video.srcObject = null; video.load(); } catch {}
  }

  function failPlayback(kind, data) {
    if (!player.open) return;
    const channel = player.channel;
    stopStream();
    player.started = false;
    setPlayerState('error', describeFailure(kind, data));
    sfx.error();
    setMessage(`IPTV · PLAYBACK ERROR · ${channel?.name || ''}`);
  }

  function startLoadTimer(generation) {
    clearTimeout(player.loadingTimer);
    player.loadingTimer = setTimeout(() => {
      if (!player.open || generation !== player.generation || player.state === 'playing') return;
      failPlayback('timeout', null);
    }, LOAD_TIMEOUT_MS);
  }

  function loadStream() {
    stopStream();
    const channel = player.channel;
    if (!channel || !els.video) return;
    const generation = player.generation;
    const video = els.video;
    video.muted = state.muted;
    player.started = false;
    setPlayerState('loading', { title: 'Tuning channel', text: `${channel.name}${channel.group ? ` · ${channel.group}` : ''} — resolving the stream. Playback starts automatically.` });
    startLoadTimer(generation);

    if (channel.kind === 'native') {
      video.src = channel.url;
      video.play().catch((error) => {
        if (!player.open || generation !== player.generation || player.started) return;
        failPlayback('play', error);
      });
      return;
    }

    const HlsCtor = window.Hls;
    if (typeof HlsCtor === 'undefined' || !HlsCtor.isSupported()) {
      failPlayback('no-hls', null);
      return;
    }
    const hls = new HlsCtor({
      enableWorker: true,
      lowLatencyMode: false,
      backBufferLength: 30,
      maxBufferLength: 24,
      manifestLoadingTimeOut: 15000,
      manifestLoadingMaxRetry: 1,
      manifestLoadingRetryDelay: 800,
      levelLoadingTimeOut: 15000,
      levelLoadingMaxRetry: 1,
      levelLoadingRetryDelay: 800,
      fragLoadingTimeOut: 20000,
      fragLoadingMaxRetry: 1,
      fragLoadingRetryDelay: 800,
    });
    player.hls = hls;
    hls.on(HlsCtor.Events.ERROR, (_event, data) => {
      if (!player.open || generation !== player.generation) return;
      if (!data?.fatal) return;
      // Fatal HLS errors end this attempt: destroy the instance so it cannot
      // keep retrying in the background, then show a readable message + Retry.
      failPlayback('hls', data);
    });
    hls.on(HlsCtor.Events.MANIFEST_PARSED, () => {
      if (!player.open || generation !== player.generation) return;
      video.play().catch((error) => {
        if (!player.open || generation !== player.generation || player.started) return;
        failPlayback('play', error);
      });
    });
    try {
      hls.loadSource(channel.url);
      hls.attachMedia(video);
    } catch (error) {
      if (generation === player.generation) failPlayback('hls', error);
    }
  }

  function startPlayerTimers() {
    stopPlayerTimers();
    player.hevcTimer = setInterval(() => {
      if (!player.open || player.state !== 'playing') return;
      const video = els.video;
      if (!video) return;
      // HEVC/H.265 on MSE: audio and the timeline advance, but no video frame is
      // ever decoded, so videoWidth stays 0 while readyState looks healthy.
      if (video.currentTime > 1.5 && video.readyState >= 2 && video.videoWidth === 0) {
        const channel = player.channel;
        stopStream();
        player.started = false;
        setPlayerState('hevc', {
          badge: 'H.265 / HEVC · NO VIDEO DECODER',
          title: 'This channel is H.265 / HEVC',
          message: 'Playback is advancing but no video frame is being decoded (videoWidth = 0). The built-in player cannot decode HEVC: use an H.264 source, ask the IPTV server for an H.264 variant, or play this channel in an external player such as mpv or VLC. If this is an audio-only channel, this notice is expected.',
          detail: `${channel?.name || ''}${channel?.group ? ` · ${channel.group}` : ''}`,
        });
        sfx.error();
        setMessage(`IPTV · HEVC NOT SUPPORTED · ${channel?.name || ''}`);
      }
    }, 400);
    player.epgTimer = setInterval(() => { refreshPlayerEpg(); }, 30000);
    player.progressTimer = setInterval(() => {
      if (!player.open) return;
      const cached = player.channel ? state.epg.get(epgKey(player.channel.id)) : null;
      if (cached && Date.now() - cached.at > EPG_TTL) requestVisibleEpg([player.channel.id], { force: true });
      updateEpgBar();
      updateFsInfo();
      if (fs.open) updateDrawerEpg();
    }, 5000);
  }

  function stopPlayerTimers() {
    clearInterval(player.hevcTimer); player.hevcTimer = null;
    clearInterval(player.epgTimer); player.epgTimer = null;
    clearInterval(player.progressTimer); player.progressTimer = null;
  }

  async function refreshPlayerEpg() {
    const api = bridge();
    const channel = player.channel;
    if (!api || !channel || !player.open) return;
    try {
      const res = await api.getNowNext(channel.playlistId || state.activeId, channel.id);
      if (!res?.ok || !player.channel || player.channel.id !== channel.id) return;
      player.epg = { current: res.current || null, next: res.next || null };
      state.epg.set(epgKey(channel.id), { current: player.epg.current, next: player.epg.next, at: Date.now() });
      updateEpgBar();
      updateFsInfo();
      if (fs.open) updateDrawerEpg();
    } catch {}
  }

  function updateChannelCapture() {
    if (!player.channel) {
      player.epg = null;
    } else {
      const cached = state.epg.get(epgKey(player.channel.id));
      player.epg = cached ? { current: cached.current, next: cached.next } : null;
    }
  }

  function stopPlayback() {
    stopStream();
    stopPlayerTimers();
    player.open = false;
    player.channel = null;
    player.state = 'idle';
    player.epg = null;
    player.started = false;
    if (els.stage) {
      setPlayerState('idle', idleState());
      updateStage();
    }
  }

  function playChannel(channel, options = {}) {
    if (!channel) return;
    if (!channel.playable) {
      sfx.deny();
      setNotice(`${channel.name} · ${channel.unsupportedReason}`, 'warn');
      return;
    }
    const same = player.open && player.channel && player.channel.id === channel.id;
    if (same && ['loading', 'playing', 'buffering'].includes(player.state) && !options.force) {
      updateStage();
      return;
    }
    const wasStopped = !player.open;
    player.open = true;
    player.channel = channel;
    state.needAutoPlay = false;
    state.lastPlayedId = channel.id;
    if (wasStopped) startPlayerTimers();
    const mainIndex = state.filtered.findIndex((item) => item.id === channel.id);
    if (mainIndex >= 0) state.selected = mainIndex;
    // Keep the drawer selection in sync when zapping from fullscreen.
    if (fs.open) {
      const drawerIndex = drawerItems().findIndex((item) => item.id === channel.id);
      if (drawerIndex >= 0) fs.listIndex = drawerIndex;
    }
    updateChannelCapture();
    state.notice = null;
    updateHint();
    setPlayerState('loading', { title: 'Tuning channel', text: `${channel.name}${channel.group ? ` · ${channel.group}` : ''} — resolving the stream. Playback starts automatically.` });
    updateControlLabels();
    updateCaption();
    updateEpgBar();
    updateFsInfo();
    loadStream();
    renderChannels();
    if (fs.open) { renderDrawerList(); updateDrawerEpg(); }
    applyIptvSelection();
    setMessage(`IPTV · NOW PLAYING · ${channel.name}${channel.group ? ` · ${channel.group}` : ''}`);
    const api = bridge();
    if (api) api.setSettings({ lastPlaylistId: state.activeId, lastChannelId: channel.id }).catch(() => {});
    refreshPlayerEpg();
  }

  function stepChannel(delta) {
    if (!state.fullscreen && !state.filtered.length) return;
    const list = state.fullscreen && fs.open ? drawerItems() : state.filtered;
    const base = list.findIndex((item) => item.id === player.channel?.id);
    if (base < 0) { sfx.deny(); return; }
    const next = base + delta;
    if (next < 0 || next >= list.length) { sfx.deny(); return; }
    sfx.move();
    playChannel(list[next], { user: true });
  }

  function retryPlayback() {
    if (!player.open || !player.channel) {
      const channel = state.filtered[state.selected];
      if (channel) playChannel(channel, { user: true });
      else sfx.deny();
      return;
    }
    if (player.state === 'loading') { sfx.deny(); return; }
    sfx.confirm();
    setMessage(`IPTV · RETRY · ${player.channel.name}`);
    setPlayerState('loading', { title: 'Retrying channel', text: `${player.channel.name} — requesting a fresh stream from the server.` });
    loadStream();
  }

  function toggleMute() {
    state.muted = !state.muted;
    if (els.video) els.video.muted = state.muted;
    updateControlLabels();
    const api = bridge();
    if (api) api.setSettings({ muted: state.muted }).catch(() => {});
    sfx.navTick();
    setMessage(state.muted ? 'IPTV · SOUND MUTED' : 'IPTV · SOUND ON');
  }

  /* ---------------------------------------------------------------- fullscreen */

  function listVisible() {
    return !state.sidebarCollapsed && !state.fullscreen;
  }

  function pokeFullscreen() {
    const now = Date.now();
    fs.osdUntil = now + FS_OSD_MS;
    fs.idleUntil = now + FS_IDLE_MS;
    applyFullscreenUi();
  }

  function applyFullscreenUi() {
    if (!els.stage) return;
    document.documentElement.classList.toggle('iptv-fs', Boolean(state.fullscreen));
    const now = Date.now();
    const osdVisible = state.fullscreen && (now < fs.osdUntil || fs.open);
    els.stage.classList.toggle('is-fullscreen', state.fullscreen);
    els.stage.classList.toggle('osd-visible', Boolean(osdVisible));
    els.stage.classList.toggle('drawer-open', Boolean(state.fullscreen && fs.open));
    els.drawer.hidden = !(state.fullscreen && fs.open);
  }

  function enterFullscreen() {
    if (!bridge() || state.fullscreen) return;
    if (state.modal) return;
    if (els.search && document.activeElement === els.search) els.search.blur();
    state.returnZone = state.zone;
    state.fullscreen = true;
    fs.open = false;
    const now = Date.now();
    fs.osdUntil = now + FS_OSD_MS;
    fs.idleUntil = now + FS_IDLE_MS;
    applyFullscreenUi();
    sfx.navIn();
    setMessage('IPTV · FULLSCREEN · OK CHANNEL LIST · B EXIT FULLSCREEN');
  }

  function exitFullscreen({ silent = false } = {}) {
    if (!state.fullscreen) return;
    state.fullscreen = false;
    fs.open = false;
    fs.osdUntil = 0;
    fs.idleUntil = 0;
    applyFullscreenUi();
    // Restore the focus that was active before fullscreen; the sidebar
    // collapsed state is untouched, so the two-pane layout returns as it was.
    state.zone = state.sidebarCollapsed ? 'controls' : (['list', 'filters', 'controls'].includes(state.returnZone) ? state.returnZone : 'list');
    if (state.zone === 'list') renderChannels();
    applyIptvSelection();
    if (!silent) {
      sfx.back();
      setMessage(`IPTV · FULLSCREEN OFF · ${player.channel ? `PLAYING ${player.channel.name}` : 'READY'}`);
    }
  }

  function toggleFullscreen() {
    if (state.fullscreen) exitFullscreen();
    else enterFullscreen();
  }

  function drawerItems() {
    return channelsForFilter(fs.filter, '');
  }

  function fsChipItems() {
    return filterItems();
  }

  function openDrawer() {
    if (!state.fullscreen) return;
    const items = drawerItems();
    // Start the drawer on the currently playing channel when it belongs to the
    // active sidebar filter; otherwise open on that same group's list.
    const playingId = player.channel?.id;
    let baseFilter = state.filter;
    if (baseFilter.type === 'group' && !state.groups.some((group) => group.name === baseFilter.group)) baseFilter = { type: 'all', group: null };
    if (playingId && !channelsForFilter(baseFilter, '').some((channel) => channel.id === playingId) && state.all.some((channel) => channel.id === playingId)) {
      baseFilter = { type: 'all', group: null };
    }
    fs.filter = baseFilter.type === 'all' ? { type: 'all', group: null } : baseFilter.type === 'favorites' ? { type: 'favorites', group: null } : { type: 'group', group: baseFilter.group };
    const current = drawerItems();
    fs.listIndex = clamp(current.findIndex((channel) => channel.id === playingId), 0, Math.max(0, current.length - 1));
    fs.open = true;
    pokeFullscreen();
    renderDrawerChips();
    renderDrawerList();
    requestDrawerEpg();
    updateDrawerEpg();
    sfx.navIn();
  }

  function closeDrawer({ silent = false, auto = false } = {}) {
    if (!fs.open) return;
    fs.open = false;
    if (auto) {
      fs.osdUntil = Date.now() + 3000;
      fs.idleUntil = Date.now() + FS_OSD_MS;
    }
    applyFullscreenUi();
    if (!silent) sfx.back();
  }

  function fsToggleDrawer() {
    if (!state.fullscreen) return;
    if (fs.open) closeDrawer();
    else openDrawer();
  }

  function renderDrawerChips() {
    if (!els.drawerChips) return;
    els.drawerChips.replaceChildren();
    const activeKey = filterKey(fs.filter);
    fsChipItems().forEach((item, index) => {
      const chip = el('button', `iptv-filter-chip${item.key === activeKey ? ' active' : ''}`);
      chip.type = 'button';
      chip.dataset.index = String(index);
      chip.dataset.key = item.key;
      chip.append(el('span', 'iptv-filter-name', item.label), el('span', 'iptv-filter-count', pad(item.count, item.count > 999 ? 4 : 2)));
      chip.addEventListener('click', () => {
        fs.filter = item.type === 'all' ? { type: 'all', group: null } : item.type === 'favorites' ? { type: 'favorites', group: null } : { type: 'group', group: item.group };
        fs.listIndex = 0;
        pokeFullscreen();
        renderDrawerChips();
        renderDrawerList();
        requestDrawerEpg();
        updateDrawerEpg();
      });
      els.drawerChips.append(chip);
    });
    const active = els.drawerChips.querySelector('.iptv-filter-chip.active');
    if (active) active.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }

  function buildDrawerRow(channel, index) {
    const row = buildChannelRow(channel, index);
    row.classList.add('iptv-drawer-row');
    // In the drawer, clicking a row zaps immediately and closes the drawer.
    row.addEventListener('mouseenter', () => {
      if (!fs.open || fs.listIndex === index) return;
      fs.listIndex = index;
      applyFullscreenSelection();
      updateDrawerEpg();
      pokeFullscreen();
    });
    row.addEventListener('click', (event) => {
      event.stopPropagation();
      fs.listIndex = index;
      fsActivate();
    });
    return row;
  }

  function renderDrawerList() {
    if (!els.drawerList) return;
    const items = drawerItems();
    if (els.drawerMeta) {
      els.drawerMeta.textContent = `${items.length} CHANNELS · ${fs.filter.type === 'favorites' ? 'FAVORITES' : fs.filter.type === 'group' ? fs.filter.group : 'ALL'} · PLAYING ${player.channel?.name || '—'}`;
    }
    if (!items.length) {
      els.drawerList.replaceChildren();
      const empty = el('div', 'iptv-list-empty');
      empty.append(el('strong', '', 'NO CHANNELS HERE'), el('span', '', 'Use ← → to pick another group.'));
      els.drawerList.append(empty);
      return;
    }
    fs.listIndex = clamp(fs.listIndex, 0, items.length - 1);
    const range = renderWindow(els.drawerList, items, fs.listIndex, buildDrawerRow);
    // buildChannelRow marks the row that is actually playing; the drawer cursor
    // is a separate dotted outline so both states stay visible.
    els.drawerList.querySelectorAll('.iptv-row').forEach((node) => {
      node.classList.toggle('selected', Number(node.dataset.index) === fs.listIndex);
    });
    const slice = items.slice(range.start, range.end).map((channel) => channel.id);
    paintEpgRows(els.drawerList);
    if (slice.length) { requestVisibleEpg(slice); requestDrawerEpg(slice); }
  }

  function requestDrawerEpg(channelIds = null) {
    const ids = channelIds || drawerItems().slice(0, 60).map((channel) => channel.id);
    if (ids.length) requestVisibleEpg(ids);
  }

  function updateDrawerEpg() {
    if (!els.drawerEpg || !fs.open) return;
    const items = drawerItems();
    const channel = items[fs.listIndex];
    if (!channel) { els.drawerEpg.replaceChildren(); return; }
    const entry = state.epg.get(epgKey(channel.id));
    els.drawerEpg.replaceChildren();
    const head = el('div', 'iptv-drawer-epg-head');
    head.append(el('strong', '', channel.name));
    if (player.open && player.channel?.id === channel.id) head.append(el('span', 'iptv-live-badge', '● LIVE NOW'));
    els.drawerEpg.append(head);
    if (!entry) {
      els.drawerEpg.append(el('p', 'iptv-drawer-epg-empty', 'Loading programme guide…'));
      return;
    }
    const block = (label, program, cls) => {
      const row = el('div', `iptv-drawer-program ${cls}`);
      row.append(el('span', 'iptv-program-tag', label));
      const copy = el('div', 'iptv-program-copy');
      if (program) {
        copy.append(el('strong', '', program.title));
        copy.append(el('span', 'iptv-program-time', `${formatClock(program.start)} – ${formatClock(program.stop)}`));
        if (program.description) copy.append(el('p', '', program.description));
      } else {
        copy.append(el('span', 'iptv-program-empty', `No ${label === 'NOW' ? 'current' : 'upcoming'} programme information`));
      }
      row.append(copy);
      return row;
    };
    els.drawerEpg.append(block('NOW', entry.current, 'now'), block('NEXT', entry.next, 'next'));
  }

  function applyFullscreenSelection() {
    if (!els.drawerList) return;
    els.drawerList.querySelectorAll('.iptv-row').forEach((node) => {
      node.classList.toggle('selected', Number(node.dataset.index) === fs.listIndex);
    });
    const selected = els.drawerList.querySelector('.iptv-row.selected');
    if (selected) selected.scrollIntoView({ block: 'nearest' });
  }

  function fsMoveSelection(delta) {
    const items = drawerItems();
    if (!items.length) { sfx.deny(); return; }
    const next = fs.listIndex + delta;
    if (next < 0 || next >= items.length) { sfx.deny(); return; }
    fs.listIndex = next;
    sfx.move();
    renderDrawerList();
    updateDrawerEpg();
    pokeFullscreen();
  }

  function fsCycleGroup(direction) {
    if (!state.fullscreen || !fs.open) { sfx.deny(); return; }
    const items = fsChipItems();
    const current = indexForFilter(items, fs.filter);
    const next = clamp(current + direction, 0, items.length - 1);
    if (next === current) { sfx.deny(); return; }
    const item = items[next];
    fs.filter = item.type === 'all' ? { type: 'all', group: null } : item.type === 'favorites' ? { type: 'favorites', group: null } : { type: 'group', group: item.group };
    fs.listIndex = 0;
    sfx.move();
    renderDrawerChips();
    renderDrawerList();
    updateDrawerEpg();
    pokeFullscreen();
  }

  function fsMoveHorizontal(delta) {
    // In fullscreen Left/Right switch the drawer's group. With the drawer
    // closed they just wake the OSD/hint.
    pokeFullscreen();
    if (fs.open) fsCycleGroup(delta);
  }

  function fsMoveVertical(delta) {
    if (!fs.open) {
      // Up with the drawer closed opens the channel navigator (TV habit);
      // Down just wakes the OSD.
      if (delta < 0) openDrawer();
      else pokeFullscreen();
      return;
    }
    fsMoveSelection(delta);
  }

  function fsActivate() {
    pokeFullscreen();
    if (!fs.open) { openDrawer(); return; }
    const items = drawerItems();
    const channel = items[fs.listIndex];
    if (!channel) { sfx.deny(); return; }
    if (!channel.playable) {
      sfx.deny();
      setMessage(`IPTV · UNSUPPORTED SOURCE · ${channel.name}`);
      return;
    }
    sfx.confirm();
    const targetIndex = fs.listIndex;
    closeDrawer({ silent: true });
    playChannel(channel, { user: true });
    // Keep the drawer cursor on the chosen channel for the next time it opens.
    fs.listIndex = targetIndex;
  }

  function fsBack() {
    if (!state.fullscreen) return;
    if (fs.open) {
      closeDrawer();
      return;
    }
    exitFullscreen();
  }

  function pokeLoop() {
    if (!state.fullscreen) return;
    const now = Date.now();
    if (fs.open && now > fs.idleUntil) {
      closeDrawer({ auto: true });
    } else {
      applyFullscreenUi();
    }
  }

  /* ------------------------------------------------------- subscriptions modal */

  function createSubscriptionsModal() {
    const root = el('div', 'iptv-modal');
    root.id = 'iptv-subscriptions';
    root.hidden = true;
    root.innerHTML = `
      <div class="iptv-modal-card" role="dialog" aria-modal="true" aria-label="IPTV subscriptions">
        <header class="iptv-modal-head">
          <div class="iptv-modal-title">
            <span class="iptv-kicker">IPTV · SOURCES</span>
            <h2>Subscriptions</h2>
          </div>
          <div class="iptv-modal-head-meta"><span class="iptv-badge cyan">M3U + XMLTV</span><button type="button" class="iptv-x" data-sub-action="close">✕ ESC</button></div>
        </header>
        <div class="iptv-modal-body">
          <div class="iptv-sub-list" id="iptv-sub-list"></div>
          <div class="iptv-sub-editor">
            <div class="iptv-sub-editor-title"><span id="iptv-sub-form-title">ADD SUBSCRIPTION</span><small>URLs kept verbatim · local only</small></div>
            <label class="iptv-field"><span>NAME</span><input id="iptv-sub-name" type="text" autocomplete="off" spellcheck="false" placeholder="Living room IPTV"></label>
            <label class="iptv-field"><span>PLAYLIST URL · M3U</span><input id="iptv-sub-url" type="url" autocomplete="off" spellcheck="false" placeholder="http://host:1905/interface.m3u?relay=2"></label>
            <label class="iptv-field"><span>EPG URL · XMLTV · OPTIONAL</span><input id="iptv-sub-epg" type="url" autocomplete="off" spellcheck="false" placeholder="http://host:1905/playback.xml"></label>
            <div class="iptv-sub-actions">
              <button type="button" class="iptv-btn primary" id="iptv-sub-submit">＋ ADD SOURCE</button>
              <button type="button" class="iptv-btn" id="iptv-sub-cancel" hidden>CANCEL EDIT</button>
            </div>
            <div class="iptv-sub-status" id="iptv-sub-status" hidden></div>
          </div>
        </div>
        <footer class="iptv-modal-foot">PRIVATE NETWORK / LOCALHOST EPG URLS ARE ALLOWED · PRESS B OR ESC TO CLOSE · PLAYLISTS ARE NEVER PROBED CHANNEL-BY-CHANNEL</footer>
      </div>`;
    document.body.append(root);
    els.subRoot = root;
    els.subList = root.querySelector('#iptv-sub-list');
    els.subName = root.querySelector('#iptv-sub-name');
    els.subUrl = root.querySelector('#iptv-sub-url');
    els.subEpg = root.querySelector('#iptv-sub-epg');
    els.subSubmit = root.querySelector('#iptv-sub-submit');
    els.subCancel = root.querySelector('#iptv-sub-cancel');
    els.subStatus = root.querySelector('#iptv-sub-status');
    els.subFormTitle = root.querySelector('#iptv-sub-form-title');

    root.addEventListener('click', (event) => { if (event.target === root) closeSubscriptions(); });
    root.addEventListener('keydown', (event) => {
      if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); sfx.back(); closeSubscriptions(); }
    });
    root.querySelector('[data-sub-action="close"]').addEventListener('click', () => closeSubscriptions());
    els.subList.addEventListener('click', (event) => {
      const button = event.target.closest('[data-sub-action]');
      if (!button) return;
      handleSubscriptionAction(button.dataset.subAction, button.dataset.id || '');
    });
    els.subSubmit.addEventListener('click', () => submitSubscriptionForm());
    els.subCancel.addEventListener('click', () => resetSubscriptionForm());
    for (const input of [els.subName, els.subUrl, els.subEpg]) {
      input.addEventListener('keydown', (event) => {
        if (event.key === 'Enter') { event.preventDefault(); event.stopPropagation(); submitSubscriptionForm(); }
        else if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); sfx.back(); closeSubscriptions(); }
        else event.stopPropagation();
      });
    }
  }

  function openSubscriptions() {
    if (!bridge() || state.modal) return;
    if (state.fullscreen) return;
    state.modal = 'subscriptions';
    resetSubscriptionForm();
    renderSubscriptions();
    els.subRoot.hidden = false;
    sfx.navIn();
    setMessage('IPTV · SOURCES · ADD OR REFRESH M3U SUBSCRIPTIONS · B/ESC CLOSE');
  }

  function closeSubscriptions({ silent = false } = {}) {
    if (state.modal !== 'subscriptions') return;
    clearSubCountdown();
    state.modal = null;
    state.subForm.pending = false;
    state.subForm.editingId = null;
    els.subRoot.hidden = true;
    if (!silent) sfx.back();
    if (typeof ui !== 'undefined' && ui.page === 'iptv') {
      applyIptvSelection();
      maybeAutoPlay();
    }
  }

  let subCountdownTimer = null;

  function clearSubCountdown() {
    if (subCountdownTimer) { clearInterval(subCountdownTimer); subCountdownTimer = null; }
  }

  function setSubStatus(kind, html) {
    if (!els.subStatus) return;
    els.subStatus.hidden = !html;
    els.subStatus.dataset.kind = kind || 'info';
    els.subStatus.innerHTML = html || '';
  }

  function escapeHtml(value) {
    return String(value == null ? '' : value).replace(/[&<>"']/g, (char) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[char]));
  }

  function resetSubscriptionForm() {
    clearSubCountdown();
    state.subForm.editingId = null;
    state.subForm.autoRetries = 0;
    state.subForm.pending = false;
    els.subName.value = '';
    els.subUrl.value = '';
    els.subEpg.value = '';
    els.subFormTitle.textContent = 'ADD SUBSCRIPTION';
    els.subSubmit.textContent = '＋ ADD SOURCE';
    els.subSubmit.disabled = false;
    els.subCancel.hidden = true;
    setSubStatus('info', '');
  }

  function fillSubscriptionForm(playlist) {
    clearSubCountdown();
    state.subForm.editingId = playlist.id;
    state.subForm.autoRetries = 0;
    state.subForm.pending = false;
    els.subName.value = playlist.name || '';
    els.subUrl.value = playlist.url || '';
    els.subEpg.value = playlist.epgUrl || '';
    els.subFormTitle.textContent = `EDIT SUBSCRIPTION · ${playlist.name.toUpperCase()}`;
    els.subSubmit.textContent = '✓ SAVE CHANGES';
    els.subSubmit.disabled = false;
    els.subCancel.hidden = false;
    setSubStatus('info', '<strong>EDITING</strong><span>Changing the playlist URL fetches the new list before saving. EPG URL can be left empty.</span>');
  }

  function renderSubscriptions() {
    if (!els.subList) return;
    els.subList.replaceChildren();
    if (!state.playlists.length) {
      const empty = el('div', 'iptv-sub-empty');
      empty.append(el('strong', '', 'NO SUBSCRIPTIONS YET'), el('span', '', 'Use the editor on the right to add an M3U playlist URL. It is fetched once, parsed and stored locally.'));
      els.subList.append(empty);
      return;
    }
    for (const playlist of state.playlists) {
      const card = el('article', `iptv-sub-card${playlist.id === state.activeId ? ' active' : ''}`);
      card.dataset.id = playlist.id;
      const head = el('div', 'iptv-sub-card-head');
      head.append(el('h3', '', playlist.name));
      const badges = el('div', 'iptv-sub-badges');
      if (playlist.id === state.activeId) badges.append(el('span', 'iptv-badge cyan', 'ACTIVE'));
      if (playlist.lastError) badges.append(el('span', 'iptv-badge red', 'SYNC ERROR'));
      else if (playlist.updatedAt) badges.append(el('span', 'iptv-badge ok', 'SYNCED'));
      head.append(badges);
      card.append(head);

      const url = el('code', 'iptv-sub-url', playlist.url);
      url.title = playlist.url;
      card.append(url);
      card.append(el('code', `iptv-sub-epg${playlist.epgUrl ? '' : ' dim'}`, playlist.epgUrl ? `EPG · ${playlist.epgUrl}` : 'EPG · NOT CONFIGURED'));

      const meta = el('div', 'iptv-sub-meta');
      meta.append(
        el('span', '', `${String(playlist.channelCount).padStart(4, '0')} CHANNELS`),
        el('span', '', `★ ${playlist.favoriteCount}`),
        el('span', '', `${formatCount(playlist.epgProgramCount)} EPG PROGRAMMES`),
        el('span', '', `SYNCED ${formatDateTime(playlist.updatedAt)}`),
      );
      card.append(meta);

      if (playlist.lastError) {
        const error = el('div', 'iptv-sub-error');
        error.append(el('strong', '', playlist.lastErrorCode || 'ERROR'), el('span', '', playlist.lastError));
        card.append(error);
      }
      if (playlist.epgLastError) {
        const error = el('div', 'iptv-sub-error warn');
        error.append(el('strong', '', 'EPG'), el('span', '', `${playlist.epgLastError}${playlist.epgProgramCount ? ' · previous guide kept' : ''}`));
        card.append(error);
      }

      const actions = el('div', 'iptv-sub-card-actions');
      const addButton = (action, label, variant = '') => {
        const button = el('button', `iptv-btn small${variant ? ` ${variant}` : ''}`, label);
        button.type = 'button';
        button.dataset.subAction = action;
        button.dataset.id = playlist.id;
        actions.append(button);
      };
      if (playlist.id !== state.activeId) addButton('use', 'USE');
      addButton('sync', '⟳ SYNC');
      addButton('guide', '▤ GUIDE');
      addButton('edit', 'EDIT');
      const deleting = state.subForm.pendingDeleteId === playlist.id;
      addButton('delete', deleting ? 'CONFIRM DELETE?' : 'DELETE', deleting ? 'danger armed' : 'danger');
      card.append(actions);
      els.subList.append(card);
    }
  }

  async function handleSubscriptionAction(action, id) {
    const api = bridge();
    if (!api) return;
    const playlist = state.playlists.find((item) => item.id === id);
    if (action === 'edit') {
      if (playlist) fillSubscriptionForm(playlist);
      return;
    }
    if (action === 'delete') {
      if (!playlist) return;
      if (state.subForm.pendingDeleteId !== id) {
        state.subForm.pendingDeleteId = id;
        renderSubscriptions();
        setSubStatus('warn', `<strong>DELETE ${escapeHtml(playlist.name)}?</strong><span>Click CONFIRM DELETE? to remove the subscription, its channels, favourites and cached guide.</span>`);
        setTimeout(() => {
          if (state.subForm.pendingDeleteId === id) { state.subForm.pendingDeleteId = null; if (state.modal === 'subscriptions') renderSubscriptions(); }
        }, 5000);
        return;
      }
      state.subForm.pendingDeleteId = null;
      setSubStatus('info', '<strong>REMOVING…</strong><span>Deleting subscription from the local database.</span>');
      const result = await api.removePlaylist(id);
      if (!result?.ok) { setSubStatus('error', `<strong>DELETE FAILED</strong><span>${escapeHtml(result?.message || 'Unknown error')}</span>`); return; }
      if (state.subForm.editingId === id) resetSubscriptionForm();
      await reloadLibrary();
      if (typeof ui !== 'undefined' && ui.page === 'iptv') render();
      renderSubscriptions();
      sfx.confirm();
      setSubStatus('ok', `<strong>REMOVED</strong><span>${escapeHtml(playlist.name)} was deleted.</span>`);
      return;
    }
    if (action === 'use') {
      if (!playlist) return;
      state.activeId = playlist.id;
      state.filter = { type: 'all', group: null };
      state.searchQuery = '';
      state.selected = 0;
      api.setSettings({ lastPlaylistId: playlist.id }).catch(() => {});
      await loadPlaylistData();
      state.needAutoPlay = true;
      if (typeof ui !== 'undefined' && ui.page === 'iptv') render();
      else maybeAutoPlay();
      renderSubscriptions();
      sfx.confirm();
      setSubStatus('ok', `<strong>ACTIVE SOURCE</strong><span>${escapeHtml(playlist.name)} · ${state.all.length} channels loaded.</span>`);
      return;
    }
    if (action === 'sync' || action === 'guide') {
      if (!playlist) return;
      setSubStatus('busy', action === 'sync'
        ? `<strong>SYNCING…</strong><span>Fetching M3U from ${escapeHtml(hostOf(playlist.url) || 'source')}. Channel favourites, hidden flags and order are preserved.</span>`
        : `<strong>REFRESHING GUIDE…</strong><span>Fetching and parsing XMLTV (60s timeout). The previous guide is kept if this fails.</span>`);
      const result = action === 'sync' ? await api.refreshPlaylist(id) : await api.refreshEpg(id);
      await reloadLibrary({ keepChannelId: player.channel?.id ?? state.filtered[state.selected]?.id ?? null });
      await reloadPlaylistMeta();
      if (typeof ui !== 'undefined' && ui.page === 'iptv') {
        if (action === 'guide') state.epg.clear();
        render();
      }
      renderSubscriptions();
      if (result?.ok) {
        sfx.confirm();
        const text = action === 'sync'
          ? `${result.counts?.total ?? result.playlist?.channelCount ?? 0} channels · +${result.counts?.added ?? 0} new · −${result.counts?.removed ?? 0} removed`
          : `${formatCount(result.guide?.programs ?? result.playlist?.epgProgramCount ?? 0)} programmes parsed`;
        setSubStatus('ok', `<strong>${action === 'sync' ? 'SYNC OK' : 'GUIDE OK'}</strong><span>${escapeHtml(playlist.name)} · ${escapeHtml(text)}</span>`);
        if (action === 'sync') scheduleGuideFollowUp();
      } else {
        sfx.error();
        const kept = action === 'sync' ? 'Existing channels kept.' : 'Previous guide kept.';
        if (result?.code === 'INITIALIZING') setSubStatus('warn', `<strong>SERVICE INITIALIZING · 503</strong><span>${escapeHtml(result.message)} ${kept}</span>`);
        else setSubStatus('error', `<strong>${action === 'sync' ? 'SYNC' : 'GUIDE'} FAILED${result?.code ? ` · ${escapeHtml(result.code)}` : ''}</strong><span>${escapeHtml(result?.message || 'Unknown error')} ${kept}</span>`);
      }
    }
  }

  async function submitSubscriptionForm({ auto = false } = {}) {
    const api = bridge();
    if (!api || state.subForm.pending) return;
    if (!auto) { clearSubCountdown(); state.subForm.autoRetries = 0; }
    const name = els.subName.value.trim();
    const url = els.subUrl.value.trim();
    const epgUrl = els.subEpg.value.trim();
    if (!url) { setSubStatus('error', '<strong>PLAYLIST URL REQUIRED</strong><span>Paste the M3U subscription URL, for example http://host:1905/interface.m3u?relay=2</span>'); els.subUrl.focus(); return; }
    if (!/^https?:\/\//i.test(url)) { setSubStatus('error', '<strong>INVALID PLAYLIST URL</strong><span>The URL must start with http:// or https://</span>'); els.subUrl.focus(); return; }
    if (epgUrl && !/^https?:\/\//i.test(epgUrl)) { setSubStatus('error', '<strong>INVALID EPG URL</strong><span>Leave the guide field empty or use an http(s):// XMLTV URL.</span>'); els.subEpg.focus(); return; }
    const editing = state.subForm.editingId;
    state.subForm.pending = true;
    els.subSubmit.disabled = true;
    els.subSubmit.textContent = editing ? 'SAVING…' : 'FETCHING PLAYLIST…';
    setSubStatus('busy', editing
      ? '<strong>SAVING…</strong><span>Validating and fetching the subscription before saving changes.</span>'
      : '<strong>FETCHING PLAYLIST…</strong><span>Downloading M3U, parsing channels and storing them locally. The EPG is fetched in the background.</span>');
    setMessage(editing ? 'IPTV · SAVING SUBSCRIPTION…' : 'IPTV · FETCHING M3U PLAYLIST…');
    let result;
    try {
      result = editing
        ? await api.updatePlaylist(editing, { name, url, epgUrl })
        : await api.addPlaylist({ name, url, epgUrl });
    } catch (error) {
      result = { ok: false, code: 'INTERNAL', message: error?.message || String(error) };
    }
    state.subForm.pending = false;
    els.subSubmit.disabled = false;
    els.subSubmit.textContent = editing ? '✓ SAVE CHANGES' : '＋ ADD SOURCE';

    if (result?.ok) {
      state.subForm.autoRetries = 0;
      const playlist = result.playlist;
      if (!editing) {
        state.activeId = playlist.id;
        state.filter = { type: 'all', group: null };
        state.searchQuery = '';
        state.selected = 0;
        api.setSettings({ lastPlaylistId: playlist.id }).catch(() => {});
      }
      await reloadLibrary();
      state.needAutoPlay = true;
      if (typeof ui !== 'undefined' && ui.page === 'iptv') render();
      sfx.confirm();
      if (!editing) {
        closeSubscriptions({ silent: true });
        const note = `SOURCE ADDED · ${playlist.name.toUpperCase()} · ${playlist.channelCount} CHANNELS${playlist.epgUrl ? ' · EPG FETCHING IN BACKGROUND' : ''}`;
        setNotice(note, 'ok');
        setMessage(`IPTV · ${note}`);
        scheduleGuideFollowUp();
        maybeAutoPlay();
      } else {
        if (state.subForm.editingId === playlist.id) resetSubscriptionForm();
        renderSubscriptions();
        setSubStatus('ok', `<strong>SAVED</strong><span>${escapeHtml(playlist.name)} · ${playlist.channelCount} channels${result.epgQueued ? ' · EPG refreshing in background' : ''}${result.refreshed ? ' · playlist re-fetched' : ''}</span>`);
        if (result.epgQueued) scheduleGuideFollowUp();
        maybeAutoPlay();
      }
      return;
    }

    const code = result?.code || 'ERROR';
    const message = result?.message || 'Unknown error';
    if (code === 'INITIALIZING' || code === 'RATE_LIMITED') {
      const seconds = Math.max(1, Number(result?.retryAfter) || 30);
      sfx.error();
      if (!editing && state.subForm.autoRetries < 1) {
        state.subForm.autoRetries += 1;
        let remaining = seconds;
        const paint = () => setSubStatus('warn', `<strong>IPTV SERVICE INITIALIZING · HTTP 503</strong><span>First start can take 3–5 minutes while the server grabs sources. Automatic retry in <b>${remaining}s</b> — no rapid retries. You can also press RETRY NOW.</span><button type="button" class="iptv-btn small" data-sub-action="retry-form">⟳ RETRY NOW</button>`);
        paint();
        clearSubCountdown();
        subCountdownTimer = setInterval(() => {
          remaining -= 1;
          if (state.modal !== 'subscriptions' || state.subForm.pending || state.subForm.editingId) { clearSubCountdown(); return; }
          if (remaining <= 0) {
            clearSubCountdown();
            submitSubscriptionForm({ auto: true });
          } else paint();
        }, 1000);
      } else {
        setSubStatus('warn', `<strong>${escapeHtml(code === 'INITIALIZING' ? 'IPTV SERVICE INITIALIZING · HTTP 503' : 'SERVER BUSY · HTTP 429')}</strong><span>${escapeHtml(message)}</span><button type="button" class="iptv-btn small" data-sub-action="retry-form">⟳ RETRY</button>`);
      }
      return;
    }
    sfx.error();
    setSubStatus('error', `<strong>${escapeHtml(code)}</strong><span>${escapeHtml(message)}</span><button type="button" class="iptv-btn small" data-sub-action="retry-form">⟳ RETRY</button>`);
    setMessage(`IPTV · ${code} · ${message}`);
  }

  /* ---------------------------------------------------------------- periodic */

  function startPeriodicRefresh() {
    setInterval(() => {
      if (typeof ui === 'undefined' || ui.page !== 'iptv' || !state.ready || !state.activeId) return;
      pokeLoop();
      if (state.modal === 'subscriptions') return;
      const list = document.querySelector('#iptv-channels');
      if (list) {
        const rows = [...list.querySelectorAll('.iptv-row')].map((node) => Number(node.dataset.channelId)).filter(Boolean);
        if (rows.length) {
          requestVisibleEpg(rows, { force: true });
          paintEpgRows(list);
        }
      }
      if (fs.open) {
        const visible = [...els.drawerList.querySelectorAll('.iptv-row')].map((node) => Number(node.dataset.channelId)).filter(Boolean);
        if (visible.length) { requestVisibleEpg(visible, { force: true }); paintEpgRows(els.drawerList); }
        updateDrawerEpg();
      }
    }, 500);
  }

  /* ------------------------------------------------------------------- init */

  function init() {
    if (els.stage) return;
    ensureStage();
    createSubscriptionsModal();

    // retry-form buttons live inside dynamically rendered status HTML.
    document.addEventListener('click', (event) => {
      const button = event.target.closest?.('[data-sub-action="retry-form"]');
      if (!button || state.modal !== 'subscriptions' || state.subForm.pending) return;
      clearSubCountdown();
      state.subForm.autoRetries = 1;
      submitSubscriptionForm();
    });

    startPeriodicRefresh();
  }

  window.RelayIptv = {
    init,
    render,
    onEnter,
    onLeave,
    focusContent,
    focusSearch,
    moveHorizontal,
    moveVertical,
    activate,
    handleBack,
    handleView,
    toggleSidebar,
    toggleFullscreen,
    enterFullscreen,
    exitFullscreen,
    cycleDrawerGroup: (direction) => fsCycleGroup(direction),
    isFullscreen: () => state.fullscreen,
    openSubscriptions,
    describeFailure,
    extractServerMessage,
    // Test hooks used by the scripted verification, not by app.js.
    _state: state,
    _player: player,
    _fs: fs,
  };
})();
