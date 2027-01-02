// Frame fixture - data only. No markup, no classes, no sizes.
//
// v0.2 · 61 Retro, cannot start: the retro row dimmed as a whole behind a dialog
// that names the missing piece. No emulator is named anywhere. The words and the
// four games are ../61-retro-blocked.html's.
//
// `underDialog` (frozen API §3): the retro row in `screen.behind`, dimmed as a whole
// by the view, and the notice in `screen.dialog` — this one is a `cover` dialog.
export default {
  id: '61-retro-blocked',
  documentTitle: 'v0.2 · 61 Retro game blocked',
  view: 'underDialog',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 61',
    name: 'Retro — cannot start',
    note: 'Nothing starts into a black screen: the hub names the missing piece (missing-core / missing-bios) at cataloguing. Back returns.',
  },
  screen: {
    behind: {
      dimmed: true,
      topBar: { clock: '21:15' },
      // The same four games as frame 60, but no focus and no review pill, and Pixel
      // Kingdoms carries different art here (wallpapers/mixed-2.jpg), as in the frame.
      rows: [
        {
          title: 'Retro',
          meta: 4,
          cards: [
            { variant: 'retro', art: 'artwork/hdmi-sports.jpg', title: 'Harbour Run ’94' },
            {
              variant: 'retro no-core',
              art: 'wallpapers/lake.jpg',
              title: 'Castle Maze',
              reason: 'missing-core',
              state: 'Missing core',
            },
            {
              variant: 'retro no-bios',
              art: 'wallpapers/city.jpg',
              title: 'Night Racer',
              reason: 'missing-bios',
              state: 'Missing BIOS',
            },
            { variant: 'retro', art: 'wallpapers/mixed-2.jpg', title: 'Pixel Kingdoms' },
          ],
        },
      ],
    },
    // The cover is the game's own art, not the console's. One action, Back; the
    // remote's Back key closes the panel too. There is no "install the core"
    // action: V0.2-WIRE has no endpoint for it.
    dialog: {
      variant: 'cover',
      icon: 'error',
      cover: 'wallpapers/city.jpg',
      title: 'Night Racer can’t start',
      body: 'This console needs a BIOS file and the hub has none. It checked when the game was added, so the card already says Missing BIOS, and the game will start once the file is in place.',
      action: { label: 'Back', focus: { id: 'dialog:back', flag: 'Focus' } },
    },
  },
};
