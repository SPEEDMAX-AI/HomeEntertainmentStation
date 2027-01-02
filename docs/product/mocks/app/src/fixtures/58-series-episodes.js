// Frame fixture - data only. No markup, no classes, no colour, no font size, no
// radius.
//
// 58-series-episodes (v0.2 · 58): one season as its own page - the series name
// and byline, the season selector, then that season's episodes. 21-item-detail
// carries the season chips but only has room for four episode rows under its
// hero; this is the longer list the detail page points at.
//
// view 'series-episodes' is src/views/series-episodes.jsx. `seasons` is the
// season selector as a strip of tabs - the launcher build's tab skin, first
// season active (podcast/SeasonTabs.jsx); `episodes.head` is the RowHead over
// the list, and `episodes.items` are EpisodeRow props - the row 55 draws a
// podcast's episode group with, so the watched state is the same `played` mark
// (check + quiet title) and the part-watched episode the same accent bar. The
// hub lists ten episodes in this season; the frame draws the seven that fit and
// says so in the head's review pill.
//
// The one focus ring is on S01E05, the first episode not yet watched: focus is
// `{ id, flag }` on the row that draws it (API.md §8 A1), row-scoped as the
// content's identity is.
//
// The series is the mock's own (as 'Harbour Run' and 'Night Signal' are), so the
// episode names are invented and nothing here has to match a real season.
export default {
  id: '58-series-episodes',
  documentTitle: 'v0.2 · 58 Series episodes',
  view: 'series-episodes',
  sheets: ['media'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 58',
    name: 'Series episodes',
    note: 'v0.2 — a season as its own page: the season selector, then its episodes, the watched ones carrying the check. Assumption: the list scrolls.',
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    page: { title: 'Northern Reach' },
    meta: ['2022', 'Series', '2 seasons', 'Drama'],
    seasons: [
      { label: 'Season 1', active: true },
      { label: 'Season 2' },
    ],
    episodes: {
      head: {
        title: 'Season 1',
        meta: 10,
        // The same v0.2 rule as 21-item-detail's episode list: rows are
        // read-only, focusable rows with OK to play are a v0.3 candidate.
        specTag: 'Scroll · 7 of 10 drawn · episode rows are read-only in v0.2',
      },
      items: [
        { index: 'S01E01', title: 'Low Tide', duration: '48 min', played: true },
        { index: 'S01E02', title: 'The Ferryman', duration: '51 min', played: true },
        { index: 'S01E03', title: 'Salt and Timber', duration: '46 min', progress: 62 },
        { index: 'S01E04', title: 'The Long Night', duration: '54 min' },
        {
          index: 'S01E05',
          title: 'North of the Line',
          duration: '49 min',
          focus: { id: 'season-1/s01e05', flag: 'Focus' },
        },
        { index: 'S01E06', title: 'What the Water Took', duration: '52 min' },
        { index: 'S01E07', title: 'The Quiet Coast', duration: '45 min' },
      ],
    },
  },
};
