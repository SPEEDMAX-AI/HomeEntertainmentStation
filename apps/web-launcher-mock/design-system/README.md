# Speed Design System (vendored)

Visual source of truth for HomeEntertainmentStation v0.1. Copied from the designer's delivery package (`Speed-Design-System.zip`, style tile v4) so the repo — the v0.1 screen mocks in `docs/product/mocks` and the shell's `hes-shell/appearance.rs` tokens — all read the same values.

## What is here

| Path | What it is |
| --- | --- |
| `speed.css` | tokens (`:root`, light theme, cobalt accent, quiet dot mode) + shared primitives (panels, buttons, chips, inputs, switches, the top bar, the four-corner focus brackets) |
| `tokens.json` | the same tokens in W3C Design Tokens form, for Figma / Tokens Studio |
| `tokens-studio.json` | Tokens Studio flavour of the same file |
| `fonts/` | Instrument Sans (titles, labels), Doto (dot-matrix emphasis), Libre Caslon Condensed (body; public fallback for the proprietary NType 82), each with its OFL licence |
| `assets/wallpapers/` | `wallpaper-crop.jpg` (default dark red/orange collage), `wallpaper-cobalt.jpg`, `wallpaper-light.jpg` |

Not vendored: the package's PDF brief, style tile, six 2× example scenes and sample media. They are design references, not runtime assets.

## The rules behind the tokens

- Usability first, personality second. About nine tenths of a screen stays quiet; dot-matrix type and large areas of accent are spent on one or two moments per screen.
- **Accent red `#C7102C` means “this is it”** — the active tab dot, the selected option, the primary action, playback progress. An error always pairs an **icon with text**.
- Content sits on **translucent rounded panels that hug their content**; the default wallpaper is a red/orange abstract collage and stays visible.
- **Type roles:** Doto (dot-matrix emphasis, `.dot-txt` / `--font-dot`) is for the wordmark (34 px), the clock (26 px) and at most one hero per screen - never for row heads (visual design review 2027-01-01, P0-5). Content-row heads are **Instrument Sans** 500, sentence case, 28 px, `--ink`. Card titles, page titles, dialog titles and group headings are **Instrument Sans** 500 in natural case, and labels are the same family at 450. Body copy and form values stay in the narrow serif. The old uppercase *serif* headings and labels stay retired (dropped 2027-01-01); uppercase dot type is not part of that retirement.
- **One focus per screen**, marked by four-corner dot-matrix half-brackets: 32 px arms on a card, panel or dialog, 15 px arms on a button or choice.
- `data-theme="light"`, `data-accent="cobalt"`, `data-dot="quiet"` switch theme, accent and dot intensity in HTML.

## Using it

- From the v0.1 mocks: `docs/product/mocks/mock.css` starts with `@import url('../../../apps/web-launcher-mock/design-system/speed.css')` and keeps only layout and TV-scale sizes on top.
- From the launcher app: import `speed.css` and pull the token values into the shell's `appearance.rs`; `docs/product/mocks/README.md` has the field-by-field mapping.

## One edit from the package

`speed.css` ships with every `url()` written relative to the delivery package's folder layout (`../06-fonts/…`, `../05-source/assets/wallpapers/…`). Since the fonts and wallpapers live next to the stylesheet here, those paths were rewritten to `fonts/…` and `assets/wallpapers/…`. Nothing else in the file was changed.
