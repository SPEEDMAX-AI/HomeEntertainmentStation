// Frame fixture - data only. No markup, no classes, no colour, no font size, no
// radius.
//
// 55-podcast-show (v0.2 · 55): one show's page - the 1:1 cover, the author on
// the byline, the description, the one primary action, and the episode group.
// The item model is ruled option A (kinds Podcast / PodcastEpisode), so this is
// the item detail page of a Podcast item and its episodes are a seasons-shaped
// episode group: a chip row, then that group's episodes.
//
// view 'podcast-show' is src/views/podcast-show.jsx; it reuses 21's page - the
// same `.detail-title` / `.detail-meta` / `.detail-overview` / `.actions` /
// `.seasons` / `.ep-list` and the same ActionButton and Chip - with a square
// cover (`artwork`, a thumbnail tile) instead of a 2:3 poster, and no rail.
//
// `meta` is the byline line joined with ` · `: the author leads it, where a
// series puts its year (a show is written by someone). `groups` are the chips of
// the seasons-shaped episode group - for a Podcast the hub's group key is the
// year, since a podcast has no seasons. `episodes.items` are EpisodeRow props:
// the index column carries the date a podcast episode is listed by, then the
// running time, `played: true` for an episode listened to the whole way (quiet
// title + the check) and `progress` for the one left part-way (the thin accent
// bar, as on 21's S01E03).
//
// The screen's one focus ring sits on the primary action, as on 21.
export default {
  id: '55-podcast-show',
  documentTitle: 'v0.2 · 55 Podcast show',
  view: 'podcast-show',
  sheets: ['media', 'media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 55',
    name: 'Podcast show',
    note: 'v0.2 — a Podcast item (option A): 1:1 cover, author, description, episodes as a season group. Played rows carry the check. Assumption: the group key is the year.',
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    // the same tile crop the show's card carries on 54
    artwork: { art: 'wallpapers/original-2.jpg', sheetTile: 1 },
    title: 'The Slow Signal',
    meta: ['Nadia Okonjo', 'Podcast', '128 episodes', 'Society & Culture'],
    overview:
      'A weekly conversation about the things we build and the places we leave behind, recorded at a kitchen table on the north coast. New episodes every Thursday.',
    action: { label: 'Play latest episode', focus: { id: 'action:play-latest', flag: 'Focus' } },
    // the seasons-shaped episode group: chips, then the active group's episodes
    groups: [
      { label: '2024', active: true },
      { label: '2023' },
      { label: '2022' },
    ],
    episodes: {
      head: {
        title: 'Episodes',
        meta: 128,
        specTag: 'Episode rows are focusable · OK plays the episode',
      },
      items: [
        // the episode 56 has playing: 12:04 of about 48 minutes in
        { index: '14 Mar', title: 'The bridge that nobody crosses', duration: '48 min', progress: 25 },
        { index: '7 Mar', title: 'A harbour in four winters', duration: '52 min', played: true },
        { index: '29 Feb', title: 'Letters from the night shift', duration: '41 min', played: true },
        { index: '22 Feb', title: 'Salt in the walls', duration: '55 min' },
      ],
    },
  },
};
