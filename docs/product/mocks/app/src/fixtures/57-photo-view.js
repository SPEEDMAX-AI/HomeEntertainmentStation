// Frame fixture - data only. No markup, no classes, no colour, no font size, no
// radius.
//
// 57-photo-view (v0.2 · 57): the full-screen state behind 30-photos. OK on a photo
// in the album's grid opens the photograph on its own, with the date and place
// its file carries (EXIF) in the corner and next/previous either side.
//
// view 'photo-view' is src/views/photo-view.jsx. The photograph is 30's photo-4
// (`wallpapers/lake.jpg`, 3:2) and keeps its own ratio: the view contains it
// rather than cropping it, because a photo view exists to show the photograph,
// and 30 already draws each tile at its own ratio.
//
// `photo.focus` is the focus ring on the frame - the photograph's own box, so the
// brackets and the Focus pill wrap the picture (API.md §8 A1). Its id is the
// same row-scoped `summer-2024/photo-N` the grid photo carries on 30, so opening
// a photo keeps its own copy's identity. The two chevrons are not focus stops:
// `nav` says the album has a photograph on that side, and the frame draws that
// chevron.
//
// `exif` is the two lines the corner prints: the date with the shot's time, and
// the place. It is invented for the mock - the repo's photographs carry no EXIF.
//
export default {
  id: '57-photo-view',
  documentTitle: 'v0.2 · 57 Photo view',
  view: 'photo-view',
  sheets: ['media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 57',
    name: 'Photo view',
    note: 'v0.2 — OK on a photo in 30 opens this: the photograph whole, EXIF date and place in the corner, next/previous either side. Focus stays on the frame.',
  },
  screen: {
    // the plain viewing surface: src/css/photo.css owns what `.screen.photo-view` is
    variant: 'photo-view',
    photo: {
      art: 'wallpapers/lake.jpg',
      focus: { id: 'summer-2024/photo-4', flag: 'Focus' },
    },
    exif: { date: '14 July 2024', time: '18:42', place: 'Lake Braies, Italy' },
    // the album has a photograph on both sides of this one
    nav: { prev: true, next: true },
  },
};
