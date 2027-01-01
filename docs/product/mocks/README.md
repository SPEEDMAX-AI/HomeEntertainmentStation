# v0.1 screens (12.0)

1920×1080 frames for a 10-foot remote UI. Open `index.html` in a browser for the gallery, or any screen file on its own. Screenshots of each frame sit next to it as `.png`.

The magenta strip along the bottom edge of each frame is a review annotation, not UI. Pink tags are spec marks. A cream dotted ring is focus; a thin dotted ring is the weaker focus on a card that can be reached but cannot run.

Artwork and fonts come from `apps/web-launcher-mock/public` and its Doto/DM Sans setup, so the mocks stay in the launcher's visual language. `mock.css` is the only stylesheet.

The layout, wording and focus behaviour in these frames are the v0.1 spec; the visual tokens in `mock.css` (colors, type, corner radius) are provisional and borrowed from the launcher until the design system lands. Swapping tokens in `mock.css` restyles all 12 frames without touching the HTML.

| File | 12.0 | What to check |
| --- | --- | --- |
| [01-home.html](01-home.html) | 1 | Content rows. Focus on one poster. Settings is not on the home focus path; Menu / Start opens it. |
| [02-same-title.html](02-same-title.html) | 2 | One item listed in two rows. Focus stays on its own card. |
| [03-no-sources.html](03-no-sources.html) | 3 | Only “Go add content”. Empty rows are hidden. OK opens Settings › Content sources. |
| [04-game-states.html](04-game-states.html) | 4 | Installed, not installed, downloading. Only the first starts; the others dim and carry a short reason badge. |
| [05-playback.html](05-playback.html) | 5 | Fullscreen playback, no persistent controls. |
| [05-return.html](05-return.html) | 5 | Back returns focus to the card that was playing. |
| [06-unsupported.html](06-unsupported.html) | 6 | Item cover stays behind the message, never black. Focus on Back. |
| [07-movie-folders.html](07-movie-folders.html) | 7 | Content sources list. Removing stops scanning and never deletes files. Folder picker, not path typing. |
| [08-appearance.html](08-appearance.html) | 8 | Theme, wallpaper, icons, restore defaults. Titles and the focus ring sit above the wallpaper. |
| [09-plugin-on.html](09-plugin-on.html) | 9 | One plugin tab (D-pad reachable) and one widget shorter than a row. |
| [10-plugin-off.html](10-plugin-off.html) | 10 | Tab and widget gone. No tab bar. |
| [11-search.html](11-search.html) | 11 | Search entry in the top bar. A movie and a game, focus on one result. |

No live TV, smart home, or NAS. Home is not an app grid. Assumptions outside the written rules are printed on each frame's magenta strip.
