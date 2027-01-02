/* v0.2 · 52 — Live source is not answering.
   Data only, transcribed from docs/product/mocks/52-live-error.html (reference PNG:
   52-live-error.png). No markup decisions here: which element renders what, and with
   which of the nine frozen components, is the frozen API's business.
   Asset paths follow the src/data/launcher.js idiom (app-root relative). */

export default {
  id: '52-live-error',

  // The review annotation under the frame. Preserved verbatim.
  caption: {
    pill: 'SPEC',
    num: 'v0.2 · 52',
    screen: 'Live — source is not answering',
    sentence:
      'A readable notice, not a blank row. OK tries the source again; Back closes it. Channels from the last scan stay playable.',
  },

  // Same top bar as every other home frame (01–51); stage 0 may hoist it into one shared
  // chrome fixture — until then each of my frames carries its own copy.
  topBar: {
    brand: { wordmark: 'Station', logo: 'design-system/assets/logo_avatar.png' },
    entries: [
      { id: 'search', label: 'Search', icon: 'search' },
      { id: 'settings', label: 'Settings', icon: 'settings' },
    ],
    network: { state: 'online', label: 'Online' },
    // the mock draws the colon as two dots (.dcolon), not as a colon glyph
    clock: '21:15',
  },

  // Focus sits on the dialog's only button, not on the page behind it.
  focused: 'retry',

  // The live home page, dimmed as a whole (wallpaper included) behind the dialog.
  // Live data is the last successful scan: HomeRow.kind = LIVE, one row here.
  rows: [
    {
      id: 'favourites',
      kind: 'live',
      title: 'Favourites',
      meta: 5, // hub metaCount; the row shows four cards
      items: [
        { id: 'ch-1', kind: 'live', name: 'News 24', number: 1, icon: 'tv', now: 'News at nine', progress: 55 },
        { id: 'ch-12', kind: 'live', name: 'Sport 1', number: 12, icon: 'tv', now: 'Harbour derby', progress: 30 },
        { id: 'ch-20', kind: 'live', name: 'Cinema One', number: 20, icon: 'tv', now: 'Late feature', progress: 8 },
        { id: 'ch-31', kind: 'live', name: 'Nature HD', number: 31, icon: 'tv', now: 'Rivers of the north', progress: 72 },
      ],
    },
  ],

  dialog: {
    id: 'dialog',
    tone: 'error', // red circled “!” — the notice never leans on colour alone
    title: 'Live source is not answering',
    // The source name and the channel count are baked into the copy, as in the mock
    // (locale formatting of the count is the mock's own wording, not the shell's).
    body:
      'Home IPTV did not answer. The 1,026 channels and their programmes from the last scan are still here, and they still play.',
    cover: null, // 52 has no cover; 61 puts the game's own art here
    actions: [
      { id: 'retry', label: 'Try again', role: 'primary', focusFlag: 'Focus' },
    ],
    // One action only; the remote's Back key closes the panel.
    dismiss: 'back',
  },

  live: null,
};
