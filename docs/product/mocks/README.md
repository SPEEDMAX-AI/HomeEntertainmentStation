# v0.1 screens (12.0)

1920×1080 frames for a 10-foot remote UI. Open `index.html` in a browser for the gallery, or any screen file on its own. Screenshots of each frame sit next to it as `.png`.

The strip along the bottom edge of each frame is a review annotation, not UI, and the light pill tags (`Focus`, `Plugin tab`, …) are spec marks; both are drawn from design-system tokens, not from a colour of their own.

## Visual layer: the Speed Design System

`mock.css` starts with `@import url('../../../apps/web-launcher-mock/design-system/speed.css')`. Colours, type, radius, the wallpaper, the fonts and the focus mark all come from that one file, vendored here from the design package:

```
apps/web-launcher-mock/design-system/
  speed.css          tokens + primitives (the single source of truth)
  tokens.json        the same tokens in W3C form, for Figma
  tokens-studio.json Tokens Studio flavour
  fonts/             Instrument Sans, Doto, Libre Caslon Condensed + OFL licences
  assets/wallpapers/ wallpaper-crop.jpg (default dark), -cobalt, -light
```

`mock.css` adds only what the frames need on top of that: layout, TV-scale type sizes, and the two annotations above. One deviation is marked in the file: `--wallpaper` in `speed.css` is a URL relative to that sheet, and these pages are opened straight from disk, so `mock.css` points `--frame-wallpaper` at the same file from here.

**Focus** is the design system's four-corner dot-matrix half-bracket: `bk bk-lg` (32 px arms) on a card, panel or dialog, the smaller `bk` (15 px arms) on a button or a choice. One focus per screen. A card that can be reached but not run keeps the same mark smaller and at 45 % (`--focus_weak_alpha`) — the design system has no weak focus, so that rule is ours. **Accent** (`#C7102C`) means “this is it”: the active search entry, the selected option, playback progress. A green `ok-dot` and the word `Online` are the non-focusable network status.

## What the frames follow from the v0.1 shell

These match `apps/shell/crates/hes-shell` (model in `home.rs`, `focus.rs`, `appearance.rs`, `plugin_view.rs`) and the architect's decisions, not guesses:

- Top bar: brand wordmark, the enabled plugin tab(s), the `Search` entry, then the non-focusable network status and clock. `FocusId::in_top_bar` covers only `Tab` and `Search`; Settings is **not** in the top bar — the Menu key opens it (D5), and the `Add content` card on 12.0·3 is the other way in.
- A row heading carries the hub's `metaCount` to its right (`5`, `4`, `42`). `STALE` exists in the model but the v0.1 hub never sets it, so it is not drawn.
- `viewAll` cards are in the contract but v0.1 emits no route and no card; rows scroll sideways. Not drawn.
- A plugin widget is its own strip, not a content row: the widget's name sits inside its block (`widgets` row has `title: ""`).
- Empty state copy is the hub's slot strings: `Add content` / `No movie folder is connected yet.`
- An error always carries an icon **and** text (design system rule): the red circled `!` next to the title on 12.0·6. Focus sits on `Back`, and the remote's Back key does the same, so the button is not the only way out.
- Wallpaper sits under titles and focus brackets. The frames veil it at 80–88 %, which is what the shell's adaptive scrim lands on for this bright collage (D10); the colour is the design system's `--scrim` colour.

Assumptions still ours, printed on each frame's bottom annotation where they matter: progress bars on Continue watching, the sample `Reminders` plugin, and the film/game titles used as placeholder library content.

## Checklist for `apps/shell/crates/hes-shell/src/appearance.rs`

The dev side changed to the new design system is one file. Current values there are the provisional ones from the earlier mock; these are the replacements, taken from `design-system/speed.css` and `mock.css`.

| `Tokens` field | was | now |
| --- | --- | --- |
| `background` | `0x0b0d0e` | `0x0b0c0c` (`--bg`) |
| `surface` | `0x141819` | `0x131615` (`--surface`) |
| `surface_raised` | `0x16191b` | `0x141817` (`--dropdown-bg`) |
| `text_primary` | `0xf3f5f1` | `0xf2f1ec` (`--ink`) |
| `text_secondary` | `0xc8cfcc` | `0xb3b6b2` (`--ink-2`) |
| `text_muted` | `0xb7bebf` | `0x7e827f` (`--ink-3`) |
| `text_idle` | `0xaeb6b6` | `0xb3b6b2` (`--ink-2`; `.card.inert .title`) |
| `focus_ring` | `0xf0f0ec` | `0xf2f1ec` (`--bracket-ink`) |
| `focus_weak_alpha` | `0.45` | `0.45` (unchanged, architect's call) |
| `accent` | `0xed3038` | `0xc7102c` (`--accent`) |
| `success` | `0x3fb96b` | `0x7ad49b` (`--status-ok`) |
| `warning` | `0xe6a23c` | `0xe0a33a` (`--status-warn`) |
| `danger` | `0xe2504b` | `0xe0314b` (`--status-err`) |
| `info` | `0x4c9bee` | no design-system token; keep only if a badge needs it |
| `badge_background` | `0x0e1113` | `rgba(12, 13, 12, 0.78)` over the artwork, 10 px blur |
| `badge_text` | `0xeef2f1` | `0xf2f1ec` |
| `progress_track_alpha` | `0.28` | `0.28` (unchanged) |
| `card_radius` | `10.0` | `12.0` (`--r-card`) |
| `surface_radius` | `12.0` | `14.0` (rows, choices) |
| `dialog_radius` | `18.0` | `18.0` (`--r-panel`) |
| `ring_radius` / `ring_width` / `ring_offset` | `14` / `3` / `5` | replaced by the bracket geometry below |
| `card_shadow_alpha` | `0.45` | no shadow token in the design system; cards are flat on a bordered panel |
| `scrim_base_alpha` | `0.25` | `0.16` (`--scrim`); the adaptive scrim still decides the real value |
| — (new) | | `panel = rgba(16, 19, 18, 0.88)`, `panel_blur = 20`, `panel_border = rgba(255,255,255,0.13)`, `border = rgba(255,255,255,0.11)`, `border_strong = rgba(255,255,255,0.24)`, `input_bg = 0x0d0f0e`, `track_bg = rgba(255,255,255,0.09)`, `danger_ink = 0xf05268` |

| `metrics` | was | now |
| --- | --- | --- |
| `TOP_BAR_H` | `64.0` | `76.0`, with `TOP_BAR_TOP 44.0` and `TOP_BAR_INSET_X 88.0` |
| `BRAND_SIZE` | `34.0` | `30.0` (Doto, `.06em`) |
| `CLOCK_SIZE` | `30.0` | `26.0` |
| `TAB_SIZE` / `TAB_H` / `TAB_RADIUS` | `22` / `52` / `10` | tabs are plain text with an accent dot under the active one; no chip, no radius |
| `ROW_TITLE_SIZE` | `24.0` | `32.0` (dense rows `26.0`), weight 500, `-0.025em` |
| `CARD_W` / `CARD_ART_H` / `CARD_GAP` | `300` / `156` / `40` | unchanged |
| `SCROLLER_PAD_TOP` / `_BOTTOM` | `40` / `34` | `30` / `18` (dense `16` / `18`) |
| `CARD_TITLE_SIZE` | `26.0` | `23.0` (dense `21.0`) |
| `CARD_SUB_SIZE` | `22.0` | `19.0` |
| `PROGRESS_H` / `PROGRESS_INSET` | `6` / `12` | `6` / `14` |
| `BADGE_SIZE` | `18.0` | `18.0` |
| `WIDGET_BODY_H` / `WIDGET_BODY_SIZE` | `78` / `30` | `84` / `30` (dense `70` / `26`); the widget's name is a 21 px label inside the block |
| `EMPTY_TITLE_SIZE` / `EMPTY_BODY_SIZE` | `64` / `32` | unchanged |
| `PAGE_TITLE_SIZE` / `DIALOG_TITLE_SIZE` / `DIALOG_BODY_SIZE` | `52` / `56` / `32` | `52` / `54` / `32` |
| `KICKER_SIZE` | `24.0` | `20.0` |
| `HINT_SIZE` / `KIND_SIZE` | `22` / `18` | unchanged |
| `SCREEN_PAD_TOP` / `_X` / `_BOTTOM` | `22` / `72` / `60` | `148` (44 + 76 top bar) / `88` / `60`; settings pages without a top bar start at `88` |
| `FOCUS_SCALE` | `1.045` | `1.0` — the bracket carries focus, no scale |
| — (new) | | `BRACKET_ARM_LG 32`, `BRACKET_ARM 15`, `BRACKET_GRID_LG 8`, `BRACKET_GRID 5`, `BRACKET_DOT_LG 2.2`, `BRACKET_DOT 1.5`, `BRACKET_INSET_LG 12`, `BRACKET_INSET 8`, `ROW_META_SIZE 20`, `SEARCH_LABEL_SIZE 20` |

Fonts: titles and labels `Instrument Sans` (500 titles, 450 labels, natural case — no uppercase), body and values `Libre Caslon Condensed` (the public fallback for NType 82), dot-matrix emphasis `Doto` (wordmark and clock only, at most once or twice per screen).

## Screens

| File | 12.0 | What to check |
| --- | --- | --- |
| [01-home.html](01-home.html) | 1 | Content rows. Focus on one poster. Settings is not on the home focus path; Menu / Start opens it. |
| [02-same-title.html](02-same-title.html) | 2 | One item listed in two rows. Focus stays on its own card. |
| [03-no-sources.html](03-no-sources.html) | 3 | Only “Add content”. Empty rows are hidden. OK opens Settings › Content sources. |
| [04-game-states.html](04-game-states.html) | 4 | Installed, not installed, downloading. Only the first starts; the others dim, carry a short reason badge and the weaker bracket. |
| [05-playback.html](05-playback.html) | 5 | Fullscreen playback, no persistent controls. |
| [05-return.html](05-return.html) | 5 | Back returns focus to the card that was playing. |
| [06-unsupported.html](06-unsupported.html) | 6 | Item cover stays behind the message, never black. Icon + text, focus on Back. |
| [07-movie-folders.html](07-movie-folders.html) | 7 | Content sources list. Removing stops scanning and never deletes files. Folder picker, not path typing. |
| [08-appearance.html](08-appearance.html) | 8 | Theme, wallpaper, icons, restore defaults. Titles and focus brackets sit above the wallpaper. |
| [09-plugin-on.html](09-plugin-on.html) | 9 | One plugin tab (D-pad reachable) and one widget shorter than a row. |
| [10-plugin-off.html](10-plugin-off.html) | 10 | Tab and widget gone. No tab bar. |
| [11-search.html](11-search.html) | 11 | Search entry in the top bar. A movie and a game, focus on one result. |

No live TV, smart home, or NAS. Home is not an app grid. Films and games are placeholder library content for the frames.
