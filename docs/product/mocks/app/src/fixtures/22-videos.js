// Frame fixture - data only. No markup, no class names, no colour, no font size,
// no radius.
//
// 22-videos (v0.2 · 22): personal videos are a home row, not a tab - the row's
// view is its head plus five list rows with thumb, title, "Added ..." line,
// unfinished bar and duration.
//
// Frozen API (API.md): the `rows` view with `container: 'vlist'` (A3) and the
// `videos` view components for the rows; `RowHead` takes `title`, `meta`,
// `specTag`; focus is data on the row that draws it (`focus: true` + `flag`,
// A1). `items` is the list body key (DEMAND-batch-i.md re-raise 2).
//
// `progress` is the hub's userState.progress: present only for an unfinished
// video and drawn as the thin bar - never a percentage, never "time left"
// (README confirmed 1). A row without `progress` draws no track.
// `thumbPosition` is the artwork crop (two wallpaper scenes, five crops) and
// belongs to the fixture like the art path does.
export default {
  id: '22-videos',
  documentTitle: 'v0.2 · 12.0 · 14 Videos',
  view: 'rows',
  sheets: ['media'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 22',
    name: 'Videos',
    note: "v0.2 — personal videos are a home row, not a tab; this is that row's view. The bar marks unfinished ones, same rule as films.",
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    rows: [
      {
        title: 'Videos',
        meta: 12,
        specTag: "Progress = the hub's userState.progress · bar only, no percentage",
        container: 'vlist',
        items: [
          {
            thumb: 'wallpapers/lake.jpg',
            thumbPosition: 'center top',
            title: 'Lakeside, July',
            sub: 'Added 3 May',
            progress: 38,
            duration: '12:41',
            focus: true,
            flag: 'Focus',
          },
          {
            thumb: 'wallpapers/lake.jpg',
            thumbPosition: 'center bottom',
            title: 'The boathouse',
            sub: 'Added 12 April',
            duration: '4:05',
          },
          {
            thumb: 'wallpapers/city.jpg',
            thumbPosition: 'center top',
            title: 'Downtown, morning',
            sub: 'Added 2 April',
            progress: 62,
            duration: '8:22',
          },
          {
            thumb: 'wallpapers/city.jpg',
            thumbPosition: 'center center',
            title: 'Walking home',
            sub: 'Added 19 March',
            duration: '21:30',
          },
          {
            thumb: 'wallpapers/city.jpg',
            thumbPosition: 'center bottom',
            title: 'After the rain',
            sub: 'Added 8 February',
            progress: 15,
            duration: '1:58',
          },
        ],
      },
    ],
  },
};
