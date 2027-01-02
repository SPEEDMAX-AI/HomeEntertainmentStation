// Frame fixture - data only. No markup, no class names, no colour, no font size,
// no radius.
//
// 21-item-detail (v0.2 · 21): one series' detail page - poster, title, meta,
// synopsis, the one primary action, the season picker, the episode rows and the
// read-only Versions rail.
//
// Frozen API (API.md): view `item-detail` (A3; owned by this batch as
// `src/views/DetailView.jsx`, API.md §9); the backdrop art goes through the
// screen's `backdrop` and the veil stays media.css - never a fixture colour;
// the rail is `Rail` + `VersionRow`; the season picker is `Chip`; the action
// reuses the Dialog action shape (`label`, `focus: { id, flag }`, A1); the
// poster is `Poster`'s `detail` variant.
//
// The rail is read-only: Versions only. Tracks belong to a playback session and
// are never listed here (V0.2-WIRE §7); the rail says so in its last note. Its
// `blocks` stay in on-screen order because the notes straddle the version list.
export default {
  id: '21-item-detail',
  documentTitle: 'v0.2 · 12.0 · 13 Item detail',
  view: 'item-detail',
  sheets: ['media'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 21',
    name: 'Item detail',
    note: 'v0.2 — Continue S01E03 resumes. Focus a version and OK plays that file (default preselected). Tracks live in the playback menu, not here.',
  },
  screen: {
    variant: 'backdrop',
    backdrop: 'artwork/the-last-of-us.jpg',
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    poster: {
      src: 'artwork/the-last-of-us.jpg',
      alt: 'The Last of Us poster',
    },
    title: 'The Last of Us',
    // joined with the separator dot; no content rating field exists (NOTES-media.md §13)
    meta: ['2023', 'Series', '2 seasons', 'Drama, Horror'],
    overview:
      'Twenty years after a fungal outbreak, a hardened survivor is hired to carry a teenager out of a quarantine zone. What starts as a small favour becomes a journey across the country.',
    // the screen's one focus ring sits on the primary action
    action: { label: 'Continue S01E03', focus: { id: 'action:continue', flag: 'Focus' } },
    // seasons are structure, not items: a picker, then one season's episodes.
    // The head names the season the picker has active, the way 58-series-episodes
    // does: `Episodes` is the podcast show's word (R4 #60, manager's wording
    // ruling) and a series never draws it.
    seasons: [
      { label: 'Season 1', active: true },
      { label: 'Season 2' },
    ],
    episodes: {
      head: {
        title: 'Season 1',
        meta: 9,
        // v0.2: the detail page's episode list is read-only (nothing can focus
        // into it); focusable episode rows with OK to play are a v0.3
        // interaction candidate, not a v0.2 behaviour. Focus sits on the action.
        specTag: 'Episode rows are read-only in v0.2',
      },
      items: [
        {
          index: 'S01E01',
          title: 'When You’re Lost in the Darkness',
          duration: '53 min',
        },
        {
          index: 'S01E02',
          title: 'Infected',
          duration: '52 min',
        },
        {
          index: 'S01E03',
          title: 'Long, Long Time',
          duration: '76 min',
          progress: 38,
        },
        {
          index: 'S01E04',
          title: 'Kin',
          duration: '46 min',
        },
      ],
    },
    rail: {
      heading: 'Versions',
      specTag: 'Focus a version · OK plays it',
      blocks: [
        { kind: 'note', text: 'S01E03 · 2 files' },
        {
          kind: 'versions',
          items: [
            { label: '2160p', detail: 'HDR · Default', default: true },
            { label: '1080p', detail: 'SDR' },
          ],
        },
        {
          kind: 'note',
          text: 'Not watching: the default is preselected. Focus 1080p and OK plays that file.',
        },
        {
          kind: 'note',
          text: 'Track choice happens in the playback menu.',
        },
      ],
    },
  },
};
