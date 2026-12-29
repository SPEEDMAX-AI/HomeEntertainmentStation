# Speed TV native launcher v1 — implementation design

**Status:** implementation-ready native v1 design  
**Target:** Google TV / Android TV, landscape, remote-first D-pad, 1920 × 1080 reference canvas  
**Android module:** `android-tv/`  
**Application ID / root package:** `com.speedtv.launcher`  
**Canonical visual reference:** `src/App.jsx`, `src/components/`, `src/data/launcher.js`, `src/styles.css`, `src/widgets.css`, and `src/final.css`  
**Implementation constraint:** local, deterministic mock content only; no live network APIs

This document resolves the layered prototype CSS into one native contract. Where older CSS rules disagree, the final behavior in `final.css` and the current component/data structure wins. The browser-only television bezel, responsive phone layouts, hover behavior, and unused dense-widget CSS are not part of native v1.

## 1. Product definition

### 1.1 v1 scope

Native v1 is an installable, offline-capable Android TV launcher **visual mock** with:

- A full-bleed wallpaper, graphite surfaces, Speed TV branding, two top tabs, a system toolbar, and a persistent seven-tile Dock.
- A **Home** tab containing two local HDMI preview cards and an optional, vertically scrolling widget board.
- A **Continue Watching** tab containing exactly four full-width-row media cards from local artwork and fixed metadata.
- Twelve opt-in widgets. Weather, markets, news, music, Kanji, AI, and gallery content are static; clock/date/calendar content comes from the device clock.
- A Dock that expands when any Dock tile has focus. Its last tile opens a full-screen, seven-column App Library containing nineteen mock apps.
- A 450 ms hold on D-pad Down that opens the same App Library. Back closes it and restores focus to the Dock's App Library tile.
- Right-side Wallpaper and Widgets panels with a dimmed/blurred backdrop, trapped focus, immediate changes, and reliable return focus.
- Five bundled mixed-image wallpapers plus **Blank / wallpaper off**.
- Persistence of the selected wallpaper and ordered enabled-widget list across process death.
- Clear dotted focus, semantic roles/state descriptions, focus auto-scroll, reduced-motion handling, and no touch requirement.
- Local mock feedback for activation, such as `Opening Netflix`, `Resuming Dune: Part Two`, or `Switching to HDMI 1 · PlayStation 5`.

### 1.2 Explicit non-goals

V1 does **not** include:

- Network calls, `INTERNET` permission, account sign-in, downloadable fonts, remote configuration, or live weather/market/news/AI data.
- Real HDMI switching, playback/resume, media-session integration, voice search, or actual Grok prompts.
- Installed-package discovery, launching real third-party packages, app install/uninstall, or favorite editing. All app entries are local mock records.
- Registering as the device's default Android `HOME` launcher. V1 is launchable through Android TV's app launcher; the system Home button still returns to the stock launcher.
- Search or Settings screens. Their toolbar buttons remain visible and show an explanatory toast.
- Real Wi-Fi status. The Wi-Fi glyph is a decorative connected-state mock and is not focusable.
- Wallpaper slideshows, user-selected photos, wallpaper cropping, or wallpaper downloads. “6 images,” “5 images,” etc. describe the already-composited static artwork.
- Drag/reorder, resize, multiple widget instances, Android `AppWidget` hosting, or third-party widgets.
- Promotional heroes, autoplay, sponsored rows, animated carousel rotation, or a web view.
- Phone, tablet, portrait, mouse-first, or touch-first layouts.
- Production rights clearance for movie artwork or third-party brand marks. Existing assets remain private-mock placeholders.

## 2. Information architecture and behavior

### 2.1 Root layers

`LauncherScreen` is one activity and one Compose scene. It renders these layers in order:

1. `WallpaperLayer` — full bleed, never focusable.
2. `HomeLayer` — toolbar, selected tab content, and Dock.
3. `AppLibraryScreen` — full-screen modal destination when open; visually covers Home and Dock.
4. `ModalBackdrop` — only for Wallpaper or Widgets panels.
5. `WallpaperPanel` or `WidgetPanel` — right-aligned and mutually exclusive.
6. `LauncherToastHost` — topmost, non-focusable.

Only one overlay can be active. Opening a right panel is impossible while App Library is open; hold-Down is ignored while any overlay is open or closing. Underlying Home controls must not receive focus, key events, or accessibility focus while an overlay is active.

### 2.2 Home tab

Default state after first launch:

- Selected tab: Home.
- Selected wallpaper: Spectrum (`mixed-6` artwork).
- Enabled widgets: none.
- Initial focused control: HDMI 1.

Home contains, in vertical order:

1. `InputsSection`, left aligned to two of the eight grid columns. It has the heading **Inputs**, metadata `02 SOURCES`, and two side-by-side 16:9 cards:
   - HDMI 1 / PlayStation 5 / Playing / `hdmi-gaming` artwork.
   - HDMI 2 / Live TV / Live / `hdmi-sports` artwork.
2. `WidgetsSection`, only when at least one widget is enabled. It has the heading **Widgets**, metadata such as `03 ACTIVE`, and the eight-column grid defined below.

Continue Watching cards do not also appear on Home. With no enabled widgets, no empty Widgets heading or placeholder card is shown.

### 2.3 Continue Watching tab

This tab has the heading **Continue watching**, metadata `04 ITEMS`, and exactly four cards in one full-content-width row. It does not show Inputs or Widgets.

Order and fixed data:

| ID | Title | Source | Remaining/detail for semantics | Progress |
|---|---|---|---|---:|
| `dune` | Dune: Part Two | Max | `2h 1m left`; `2024 · Sci-Fi` | 32% |
| `last-of-us` | The Last of Us | Max | `S1 E6 · 18m left`; `Kin` | 68% |
| `batman` | The Batman | Max | `1h 12m left`; `2022 · Crime` | 61% |
| `interstellar` | Interstellar | Prime Video | `48m left`; `2014 · Sci-Fi` | 74% |

Artwork is 16:9 with a 22 dp radius, bottom gradient, source badge, overlaid title, and a 3 dp red progress track. A play badge appears on focus. At the 1080p reference size all four cards are visible without horizontal scrolling.

### 2.4 Toolbar and remote order

Visual order, left to right:

- Non-focusable Speed TV mark and wordmark.
- Home tab.
- Continue Watching tab.
- Flexible space.
- Non-focusable 24-hour clock.
- Search.
- Widgets.
- Wallpaper.
- Non-focusable Wi-Fi glyph.
- Settings.

**D-pad Left/Right focus order is exactly:**

```text
Home → Continue Watching → Search → Widgets → Wallpaper → Settings
```

The wordmark, time, and Wi-Fi glyph are skipped. Movement clamps at either end; it does not wrap.

Tab behavior matches the prototype's efficient top-rail navigation:

- Moving horizontally onto Home or Continue Watching selects that tab while keeping focus on the tab.
- D-pad Center on a tab selects it and moves focus to its default/last content card.
- Home's initial content target is HDMI 1; Continue Watching's is Dune.
- Up from a content card focuses the selected tab.
- Search and Settings show their not-implemented toast.
- Widgets and Wallpaper open their respective panels and remember the invoking toolbar focus ID.

### 2.5 Dock

The Dock uses the same 5% content margins as the rest of Home and has seven equal columns:

```text
Netflix → YouTube → Prime Video → Plex → Disney+ → Spotify → App library
```

- Left/Right follows that exact order and clamps at the ends.
- Collapsed: 80 dp tile height, 72 dp icon box, labels hidden.
- Expanded: 118 dp tile height, 72 dp icon box, 12 dp labels visible.
- Expanded is derived, not independently stored: `overlay == None && focusedId is DockFocus`.
- Expansion/collapse animates for 180 ms. The root reserves the expanded Dock slot so the main content does not jump or change its scroll position.
- Up returns to the last content focus for the selected tab, falling back to HDMI 1 or Dune.
- Center shows an `Opening <app>` toast for an app. App library opens the full-screen library.
- App Library remains visible after mock app activation, matching the prototype.

### 2.6 Full-screen App Library

`AppLibraryScreen` slides up from the bottom over 360 ms and slides down over 240 ms on close. Its surface is opaque `#050606`; there is no expensive live backdrop blur in this destination.

Header: eyebrow `APP LIBRARY`, title `All apps`, count `19`, and a focusable Close button. Content is a seven-column, row-major grid with 32 dp gaps, 136 dp tile heights, and 72 dp icon boxes. Nineteen entries produce three rows. The grid scrolls vertically if actual density/font metrics require it.

Order:

```text
Netflix, YouTube, Prime Video, Plex, Disney+, Spotify, Apple TV
VLC, Jellyfin, Steam Link, Moonlight, Browser, App manager, Preferences
Play Store, YouTube Music, TV inputs, Downloads, Help & feedback
```

Focus and keys:

- Initial focus is always Netflix.
- Left/Right moves within the visual row without wrapping.
- Up/Down moves by grid column; a short final row chooses the nearest valid column.
- Up from the first row focuses Close; Down from Close focuses Netflix.
- Back or Close starts the exit transition, blocks further input while closing, then restores Dock / App library focus.
- Center shows an app-opening toast and does not close the library.

### 2.7 Wallpaper right panel

- Width 346 dp, right edge aligned to the 5% content margin, top/bottom 24 dp, internal padding 24 dp, radius 14 dp.
- Header: `PERSONALIZE`, `Wallpaper`, Close.
- Six vertically scrolling choices in this order:
  1. Spectrum · 6 images
  2. Quintet · 5 images
  3. Quartet · 4 images
  4. Triad · 3 images
  5. Duo · 2 images
  6. Blank · Wallpaper off
- Each choice has a 16:9 thumbnail above its label. The selected choice has an 8 dp red dot; focus is separately indicated by a dotted ring.
- Initial focus is the currently selected wallpaper, not necessarily the first item.
- Up/Down traverses choices; Up from the first reaches Close; Down from Close enters the selected/first choice. Left/Right does nothing.
- Center immediately applies and persists the choice but leaves the panel open.
- Back or Close dismisses and restores `ToolbarWallpaper` focus.

### 2.8 Widgets right panel

The panel geometry and focus containment are identical to Wallpaper. Header: `HOME SCREEN`, `Widgets`, Close.

It lists all twelve definitions in catalog order. Each row has name, short detail, and an `ADD` or `REMOVE` action label. Initial focus is Weather. Center toggles the row, updates Home immediately, and persists the new ordered list without closing the panel. Back/Close restores `ToolbarWidgets` focus.

Adding appends a widget ID; removing preserves the relative order of the others. There is no drag/reorder in v1. If the currently focused Home widget is removed by another action, focus falls back to HDMI 1 before the panel closes.

### 2.9 Modal backdrop and toast

For either right panel:

- Home, toolbar, and Dock are dimmed with a full-screen black 64% scrim.
- On Android 12/API 31+, the underlying Home layer is blurred by 7 dp once while the panel is visible.
- On API 23–30, use the same dim scrim without blur. No custom real-time blur engine is added.
- Backdrop entrance is 200 ms; panel entrance is a 30 dp horizontal slide plus fade over 220 ms.
- Pointer clicks outside a panel may close it, but pointer support is not required for completion.

Toasts are Compose surfaces, not Android system `Toast` windows. They are centered above the Dock, non-focusable, use a small red play icon, last 2200 ms, and replace prior messages. A new message resets the timer.

## 3. Visual system and 1080p geometry

### 3.1 Density contract

The tables below use a **1920 × 1080 design-unit reference**, with one design unit corresponding to one dp for token definition. Native code must not hardcode physical pixels or assume a particular TV density.

- Percentage/fraction geometry comes from `BoxWithConstraints` or the parent's actual constraints.
- **4K physical-TV contract:** the primary living-room target is an 85-inch 3840 × 2160 Google/Android TV. Native layout must compute a density-independent canvas scale from `BoxWithConstraints`: `scale = min(maxWidth / (1920.dp / 1.35f), maxHeight / (1080.dp / 1.35f))`. The 1.35 TV composition factor enlarges the web-authored 1920-unit canvas to a 10-foot viewing scale on physical 1080p/4K TVs. Design-token `Dp` values (row heights, gaps, radii, icons, typography) are multiplied by this scale; percentage geometry (5% side margins) follows the actual content width. This keeps proportions identical whether Android reports a 4K panel as 1920 × 1080 dp (xhdpi) or another density bucket. Do not use raw pixels or assume the 1080p emulator's density.
- The 1920 × 1080 dp Compose preview remains a convenient arithmetic reference; QA must also validate 3840 × 2160 behavior and density independence.
- A 1920 × 1080 dp Compose preview validates the design arithmetic; a physical-resolution 1080p `tvdpi` emulator separately validates real density behavior.
- Wallpaper extends to the physical screen edges. All focusable content respects the 5% title/action-safe side margins.
- Do not apply an additional global overscan inset or scale the entire scene as a bitmap.

### 3.2 Horizontal content and eight-column grid

At reference width `W = 1920`:

```text
Side margin M       = 4% × W = 76.8 dp (approximately 77 dp)
Content width C     = W - 2M = 1728 dp (90% of screen)
Columns             = 8
Horizontal gutter G = 18 dp
Vertical row gap R  = 20 dp
Base row height H   = 188 dp
Unit column U       = (C - 7G) / 8 = 200.25 dp
Span width S(n)     = nU + (n - 1)G
Span height T(n)    = nH + (n - 1)R
```

Resulting reference dimensions:

| Element | Span/formula | Reference size |
|---|---|---:|
| Mini widget | 1 column × 1 row | 205.05 × 188 dp |
| Standard widget / Inputs section | 2 columns × 1 row | 428.10 × 188 dp |
| Photo gallery widget | 4 columns × 2 rows | 874.20 × 396 dp |
| Each Input card | `(S(2) - 12) / 2`, 16:9 | 208.05 × 117.03 dp |
| Continue Watching card | `(C - 3 × 20) / 4`, 16:9 | 426.60 × 239.96 dp |
| Dock/App Library column | `(C - 6 × 32) / 7` | 224.91 dp wide |

The gallery therefore has **two distinct 2 × 2-related contracts**: it spans four of eight columns and two 188 dp base rows, and inside it displays a 2-column × 2-row photo collage with 2 dp seams.

Implementation must distribute integer-pixel rounding remainders across columns rather than allowing the final column to overflow. Visual tolerance for the reference arithmetic is 2 physical pixels.

### 3.3 Vertical frame at 1920 × 1080 reference

| Region | Y / height contract |
|---|---|
| Toolbar | `y = 24`, `height = 100` |
| Toolbar → main gap | 24 dp |
| Main scroll viewport | Starts below toolbar gap; ends at Dock top minus 16 dp |
| Main → Dock gap | 16 dp |
| Dock | Pinned flush to the bottom screen edge; height animates with expansion (collapsed 72 dp, expanded 108 dp) |
| Root bottom inset | 0 dp |

The main viewport alone scrolls and includes 16 dp of bottom content padding so the final Widgets row can scroll fully clear of the viewport edge. Toolbar and Dock remain fixed; the Dock stays flush against the bottom edge, and focusing it grows it upward only (the content viewport shrinks by the same amount). There is no reserved empty band between collapsed Dock and content. Focused cards use `BringIntoViewRequester` with at least 8 dp of internal focus-ring clearance. Continue Watching starts at the top of the viewport; it is not vertically centered.

### 3.4 Widget placement and custom layout

Do not use `LazyVerticalGrid` for the widget board: standard lazy grids do not provide the required two-row gallery span. There are at most twelve cheap, local cards, so a non-lazy custom layout is simpler and more predictable.

`WidgetGridPlanner` is a pure Kotlin first-fit, row-dense packer:

1. Keep an occupancy matrix of eight columns and as many rows as needed.
2. Visit widgets in `enabledWidgetIds` order.
3. For each widget, scan rows top-to-bottom and columns left-to-right.
4. Place it at the first rectangle that fits its `columnSpan × rowSpan` without overlap.
5. Mark all occupied cells. Later mini widgets may backfill earlier holes, matching CSS `grid-auto-flow: row dense`.
6. Return `WidgetPlacement(id, column, row, columnSpan, rowSpan)` and total row count.

`WidgetGridLayout` consumes those placements and measures each child to exact span width/height using `Constraints.fixed`. Its total height is `rows × 188 + (rows - 1) × 20`. The same placement rectangles feed spatial focus tests and navigation. No runtime network, intrinsic measuring, or content-dependent row heights are allowed.

### 3.5 Color tokens

Define these in `ui/theme/Color.kt`; do not scatter hex values through composables.

| Kotlin token | Value | Use |
|---|---|---|
| `Graphite` | `#090B0B` | Wallpaper-off/root background |
| `LibraryBlack` | `#050606` | Full-screen App Library |
| `WidgetSurface` | `#111313` | Widgets and media fallback |
| `RaisedSurface` | `#151919` | App tiles and picker rows |
| `DockSurface` | `#101313` | Dock shell |
| `PanelSurface` | `#0A0B0B` at 97% | Right panels |
| `TextPrimary` | `#F0F0EC` | Primary text and light focus |
| `TextSecondary` | `#AEB4B0` | Supporting copy/icons |
| `TextMuted` | `#929995` | Metadata |
| `TextSubtle` | `#777D79` | Disabled/subordinate details |
| `FocusIvory` | `#DCD7D2` | Light selected app surface where needed |
| `TextInverse` | `#111313` | Text/dots on light focused surfaces |
| `SpeedRed` | `#C8102E` | Selection dots, progress, small accent only |
| `Outline` | `#3A3C3B` | Panel/control outline |
| `StockDown` | `#FF5969` | Negative market value |
| `WallpaperScrim` | Black at 28% | Normal wallpaper readability |
| `ModalScrim` | Black at 64% | Right-panel backdrop |
| `IdleDottedBorder` | `#F0F0EC` at 30% | Unfocused widget outline |

Media source colors remain data: Dune `#E5A00D`, The Last of Us `#9DB7A0`, Batman `#E47442`, Interstellar `#C5D9E8`. Brand icon colors follow `src/data/launcher.js`. Red is not the only focus indicator.

### 3.6 Shape and spacing tokens

`ui/theme/Dimens.kt` exposes a `LauncherDimens` immutable data class and `LocalLauncherDimens`; defaults:

```text
space1 = 4 dp    space2 = 8 dp    space3 = 12 dp   space4 = 16 dp
space5 = 20 dp   space6 = 24 dp   space8 = 32 dp
contentSideFraction = 0.05f
widgetRow = 188 dp
widgetHorizontalGap = 18 dp
widgetVerticalGap = 20 dp
widgetRadius = 18 dp
mediaRadius = 22 dp
panelRadius = 14 dp
controlRadius = 12 dp
appIconBox = 72 dp
toolbarButton = 56 dp
focusClearance = 8 dp
holdDownThreshold = 450 ms
toastDuration = 2200 ms
```

Standard widget padding is 20 dp vertical / 22 dp horizontal; mini widgets use 16 dp; calendar may use 14 dp vertical to fit five week rows. Gallery padding is zero.

### 3.7 Typography

`ui/theme/Type.kt` defines three families:

- `DisplayFontFamily`: bundled Doto Bold/ExtraBold when assets are present; v1 fallback is `FontFamily.Monospace`, Bold, with slight positive letter spacing. This is the Doto-like fallback and must work entirely offline.
- `BodyFontFamily`: bundled DM Sans Regular/Medium/SemiBold/Bold, falling back to `FontFamily.SansSerif` if the font assets are not delivered.
- `MetaFontFamily`: `FontFamily.Monospace` (Cascadia Mono-like), tabular numbers for clock and market data.

Do not use Compose downloadable-font APIs. Kanji uses `FontFamily.SansSerif` so the platform can select a CJK fallback glyph.

| Style | Reference size / line height | Use |
|---|---|---|
| Brand | 30 / 34 sp, Doto-like 800 | Speed TV wordmark |
| Toolbar clock | 25 / 30 sp, Doto-like 700 | `HH:mm` |
| Top tab | 22 / 28 sp, Doto-like 700 | Home, Continue Watching |
| Section title | 30 / 36 sp, Doto-like 700 | Inputs, Widgets, Continue watching |
| Panel title | 32 / 38 sp, Doto-like 700 | Wallpaper, Widgets |
| Library title | 36 / 42 sp, Doto-like 700 | All apps |
| Media title | 25 / 30 sp, Doto-like 700 | Artwork overlay, one-line ellipsis |
| Seconds display | 76 / 68 sp, Doto-like 700 | Seconds clock |
| Weather display | 72 / 65 sp, Doto-like 700 | 22° |
| Kanji display | 64 / 64 sp, Sans 700 | 汉字 |
| Body | 15 / 20 sp, DM Sans-like 500 | Picker/body copy |
| Dock label | 12 / 14 sp, Doto-like 700 | Expanded app names |
| Metadata | 11 / 14 sp, monospace | Eyebrows, counts, details |

Respect system font scale; fixed-height cards ellipsize nonessential metadata before primary labels. Test at default scale and 1.15×. Primary labels and focus rings must not clip.

### 3.8 Dotted focus language

Implement `Modifier.dottedFocusBorder` in `ui/components/DottedFocus.kt` using `drawWithCache`, a rounded-rectangle `Path`, and `PathMeasure` to stamp circular dots. Do not fake it with a dashed solid rectangle and do not draw two concentric focus rings.

Defaults:

- Dot diameter 2.5 dp, center-to-center gap 5 dp.
- Standard focused ring equivalent to 2 dp visual weight; media/input artwork uses 3 dp.
- Ring is inset enough to stay inside the component's allocated focus clearance.
- Idle widget border is 1 dp dotted `IdleDottedBorder`; focused widget border is 2 dp dotted `TextPrimary`.
- Only the actually focused item gets the ring. Selected tab, selected wallpaper, and enabled widget states remain visually separate.

Component treatment:

| Component | Focused treatment |
|---|---|
| Widget | White dotted border, `translateY(-4 dp)`, stronger shadow; surface stays `#111313` |
| Media | 3 dp white dotted artwork border, 1.025 outer scale, play badge, stronger shadow |
| Input | 3 dp white dotted border, up to 1.06 scale, brighter artwork |
| Toolbar button | Ivory fill, inverse icon, 2 dp inverse dotted border, 1.08 scale |
| Dock tile | Dotted border and elevation; expanded label remains readable |
| Library app | Ivory surface, inverse icon/text, white dotted ring against dark focus clearance |
| Wallpaper choice | One white dotted outline around thumbnail/label group |
| Widget choice | White dotted border and slightly raised dark surface |

Focus animations last 150 ms. With system animations disabled, all translations/scales/slides are removed but dotted focus and selection indicators remain.

## 4. Data and content contracts

### 4.1 Model definitions

Place these types in `data/LauncherModels.kt`. Resource references belong in the local catalog, not in persistence. Colors are stored as `Long` ARGB values to keep models independent of Compose `Color`.

```kotlin
enum class HomeTab { HOME, CONTINUE_WATCHING }

enum class WallpaperId(val storageKey: String) {
  SPECTRUM("spectrum"),
  QUINTET("quintet"),
  QUARTET("quartet"),
  TRIAD("triad"),
  DUO("duo"),
  GRAPHITE("graphite"),
}

enum class WidgetId(
  val storageKey: String,
  val columnSpan: Int,
  val rowSpan: Int = 1,
) {
  WEATHER("widget-weather", 2),
  CALENDAR("widget-calendar", 2),
  SECONDS_CLOCK("widget-clock", 2),
  STOCKS("widget-stocks", 2),
  KANJI("widget-kanji", 2),
  GROK("widget-ai", 2),
  HACKER_NEWS("widget-news", 2),
  MINI_WEATHER("widget-mini-weather", 1),
  MINI_CLOCK("widget-mini-clock", 1),
  MINI_DATE("widget-mini-date", 1),
  MINI_MUSIC("widget-mini-music", 1),
  PHOTO_GALLERY("widget-gallery", 4, rowSpan = 2),
}

data class Wallpaper(
  val id: WallpaperId,
  val name: String,
  @DrawableRes val backgroundRes: Int?,
  @DrawableRes val thumbnailRes: Int?,
)

enum class WidgetContentKind {
  WEATHER, CALENDAR, SECONDS_CLOCK, STOCKS, KANJI, GROK, NEWS,
  MINI_WEATHER, MINI_CLOCK, MINI_DATE, MINI_MUSIC, GALLERY,
}

data class WidgetDefinition(
  val id: WidgetId,
  val name: String,
  val detail: String,
  val kind: WidgetContentKind,
)

data class LauncherApp(
  val id: String,
  val name: String,
  val icon: AppIconModel,
  val brandColorArgb: Long,
)

sealed interface AppIconModel {
  data class Resource(@DrawableRes val resId: Int) : AppIconModel
  data class BrandMark(val brand: Brand) : AppIconModel
}

enum class Brand { NETFLIX, YOUTUBE, PRIME, PLEX, DISNEY, SPOTIFY }

data class InputSource(
  val id: String,
  val name: String,
  val source: String,
  val status: String,
  @DrawableRes val artworkRes: Int,
  @DrawableRes val iconRes: Int,
)

data class MediaItem(
  val id: String,
  val title: String,
  val source: String,
  val remaining: String,
  val detail: String,
  @DrawableRes val artworkRes: Int,
  val progress: Float,
  val sourceColorArgb: Long,
)

data class LauncherContent(
  val dockApps: List<LauncherApp>,
  val libraryApps: List<LauncherApp>,
  val inputs: List<InputSource>,
  val continueWatching: List<MediaItem>,
  val wallpapers: List<Wallpaper>,
  val widgets: List<WidgetDefinition>,
)

data class LauncherPreferences(
  val wallpaperId: WallpaperId = WallpaperId.SPECTRUM,
  val enabledWidgetIds: List<WidgetId> = emptyList(),
)
```

Validate media progress into `0f..1f` in the catalog. IDs are stable lower-case strings; never persist list indices, resource IDs, or display names.

### 4.2 Static widget content

| Widget | Content contract | Activation toast |
|---|---|---|
| Weather | London, 22°, partly cloudy, H 24° / L 16°, wind 12 km/h, humidity 58%; date from clock | Weather summary |
| Date & calendar | Current local weekday/day/month/year, Monday-first month grid, today red dot | Current full date |
| Seconds clock | Current seconds, `HH:mm`, local time | Current `HH:mm:ss` |
| Stock market | S&P 500 5,842.16 +0.62%; NASDAQ 19,218.40 +1.08%; NIKKEI 40,281.55 −0.34% | Static market summary |
| Kanji | `汉字`, `hàn zì`, `Chinese character` | Kanji reading |
| Grok AI | `Ask anything.` and static `What should we watch tonight?` prompt | `Grok is ready for your question` |
| Hacker News | Three fixed titles from the prototype with ranks 01–03 | `Hacker News · Top stories` |
| Mini weather | Static cloud/sun, 22°, London | Weather summary |
| Mini clock | Current `HH:mm`, seconds, weekday | Current time |
| Mini date | Current day, short weekday/month | Current date |
| Mini now playing | Static Nightcall / Kavinsky | `Now playing · Nightcall · Kavinsky` |
| Photo gallery | Interstellar, The Last of Us, The Batman, HDMI gaming in a 2 × 2 collage | `Photo gallery · 4 photos` |

None of these actions opens a browser, input field, or external activity in v1.

### 4.3 Clock model

Put clock code in `clock/LauncherClock.kt`:

```kotlin
data class CalendarCell(val day: Int?, val isToday: Boolean)

data class ClockSnapshot(
  val epochMillis: Long,
  val time: String,       // HH:mm, 24-hour
  val seconds: String,    // two digits
  val shortDate: String,  // e.g. Tue, Dec 29
  val weekday: String,
  val monthYear: String,
  val calendarCells: List<CalendarCell>,
)

interface LauncherClock {
  val ticks: Flow<Long>
  fun snapshot(epochMillis: Long): ClockSnapshot
}
```

`SystemLauncherClock` emits immediately and then at the next wall-clock second boundary, recalculating drift instead of blindly adding one second. Use `System.currentTimeMillis()`, `Calendar`, `TimeZone`, `Locale`, and `SimpleDateFormat`; this preserves minSdk 23 without Java 8 library desugaring. Calendar uses Monday as the first weekday. A fake clock supplies fixed epoch/locale/time zone in tests. Ticks stop when the UI state is no longer collected or the activity is destroyed.

## 5. State, events, navigation, and focus

### 5.1 Single-owner unidirectional flow

`ui/LauncherViewModel.kt` owns all session state. Composables render state and send actions; they do not write DataStore, mutate widget order, choose a wallpaper, or independently change tabs.

```text
D-pad / focus / Center
        ↓
LauncherAction
        ↓
LauncherViewModel reducer + serialized side effects
        ↓
MutableStateFlow<LauncherUiState> → StateFlow
        ↓
LauncherContent(state, onAction)

DataStore initial load → ViewModel state
ViewModel preference writes → DataStore
LauncherClock ticks ───────→ ViewModel state
ViewModel one-shot effects ─→ LauncherToastHost
```

No Hilt or repository framework is required. `MainActivity` constructs the ViewModel with `LauncherViewModelFactory`, the application-context DataStore store, and `SystemLauncherClock`.

### 5.2 UI state and overlay types

Place these in `ui/LauncherState.kt`:

```kotlin
data class LauncherUiState(
  val isReady: Boolean = false,
  val content: LauncherContent,
  val selectedTab: HomeTab = HomeTab.HOME,
  val wallpaperId: WallpaperId = WallpaperId.SPECTRUM,
  val enabledWidgetIds: List<WidgetId> = emptyList(),
  val clock: ClockSnapshot? = null,
  val focusedId: FocusId = FocusId.Input("hdmi1"),
  val lastHomeContentFocus: FocusId = FocusId.Input("hdmi1"),
  val lastWatchingContentFocus: FocusId = FocusId.Media("dune"),
  val overlay: LauncherOverlay = LauncherOverlay.None,
)

sealed interface LauncherOverlay {
  data object None : LauncherOverlay
  data object AppLibrary : LauncherOverlay
  data class WallpaperPanel(val returnFocus: FocusId) : LauncherOverlay
  data class WidgetPanel(val returnFocus: FocusId) : LauncherOverlay
}

val LauncherUiState.dockExpanded: Boolean
  get() = overlay == LauncherOverlay.None && focusedId.isDockFocus
```

`isReady` becomes true only after the initial DataStore read. Before then, show only a graphite root; do not flash the default wallpaper/widgets and do not show a spinner. Navigation/overlay/focus state is session-only and resets to Home/HDMI 1 after process recreation. Wallpaper and widgets restore from persistence.

### 5.3 Actions and effects

Place in `ui/LauncherActions.kt`:

```kotlin
sealed interface LauncherAction {
  data class FocusChanged(val id: FocusId) : LauncherAction
  data class NavigateToolbar(val delta: Int) : LauncherAction
  data class SelectTab(val tab: HomeTab, val moveToContent: Boolean) : LauncherAction
  data object OpenAppLibrary : LauncherAction
  data object OpenWallpaperPanel : LauncherAction
  data object OpenWidgetPanel : LauncherAction
  data object CloseOverlay : LauncherAction
  data class OverlayExitFinished(val returnFocus: FocusId) : LauncherAction
  data class ChooseWallpaper(val id: WallpaperId) : LauncherAction
  data class ToggleWidget(val id: WidgetId) : LauncherAction
  data class ActivateApp(val id: String) : LauncherAction
  data class ActivateInput(val id: String) : LauncherAction
  data class ActivateMedia(val id: String) : LauncherAction
  data class ActivateWidget(val id: WidgetId) : LauncherAction
  data object SearchUnavailable : LauncherAction
  data object SettingsUnavailable : LauncherAction
}
```

`ui/LauncherEffects.kt` defines `LauncherEffect.ShowToast(val message: String)`. Expose effects through a buffered `Channel` consumed once by `LauncherScreen`. Toasts must not be modelled as permanent navigation state.

Preference changes update in-memory state immediately, then write through in ViewModel scope. A `Mutex` serializes widget/wallpaper writes so rapid Center presses cannot reorder writes. Write failure leaves the session change visible, logs the error, and emits `Could not save · change lasts for this session`.

### 5.4 Focus identity and controller

`ui/focus/FocusId.kt` defines stable IDs shared by state, focus restoration, semantics, and tests:

```kotlin
sealed interface FocusId {
  data object TabHome : FocusId
  data object TabWatching : FocusId
  data object ToolbarSearch : FocusId
  data object ToolbarWidgets : FocusId
  data object ToolbarWallpaper : FocusId
  data object ToolbarSettings : FocusId
  data class Input(val id: String) : FocusId
  data class Media(val id: String) : FocusId
  data class HomeWidget(val id: WidgetId) : FocusId
  data class DockApp(val id: String) : FocusId
  data object DockLibrary : FocusId
  data class LibraryApp(val id: String) : FocusId
  data object LibraryClose : FocusId
  data class WallpaperChoice(val id: WallpaperId) : FocusId
  data class WidgetChoice(val id: WidgetId) : FocusId
  data object PanelClose : FocusId
}
```

`LauncherFocusController` owns a `MutableMap<FocusId, FocusRequester>` and `request(id)`. `Modifier.launcherFocus(id, ...)` registers the requester, applies `focusRequester`, `onFocusChanged`, `focusable`, `Role.Button`, and a stable `testTag`. `FocusChanged` is sent only on real `isFocused` transitions, not on every recomposition.

A `LaunchedEffect` keyed by `isReady`, overlay identity, and `focusedId` requests the current ID after composition. Dynamic lists retry only when their required item has composed; never loop indefinitely if an ID is stale. Invalid saved/widget focus falls back to HDMI 1 or the first visible panel item.

`LauncherFocusNavigator` contains pure direction logic:

- Explicit ordered lists for toolbar, Dock, Continue Watching, App Library, and panel lists.
- Placement rectangles for widgets and visible content. Directional candidates must lie at least 8 dp in the requested direction.
- Spatial score is `primaryAxisDistance + crossAxisDistance × 3.0` for Left/Right and `× 1.35` for Up/Down, matching the prototype.
- No wrap at rails/grid edges. Hidden/disabled/underlying-overlay controls are not candidates.

Every focused item calls its `BringIntoViewRequester` before focus animation completes. The scroll must be limited to the main content or active panel, never the whole root.

### 5.5 Hold-Down contract

Implement `HoldDownTracker` in `ui/focus/HoldDownTracker.kt` and invoke it from root `onPreviewKeyEvent`. Its threshold is 450 ms and it is testable with a fake time source.

- On initial Down `ACTION_DOWN`, with no overlay, arm the tracker but allow normal focus navigation.
- Repeated Down events do not restart the timer.
- If Down remains held at 450 ms, consume the event, cancel normal repeat handling, set the Dock lift/enter animation, and send `OpenAppLibrary` once.
- Down `ACTION_UP` before threshold cancels the hold and preserves the short-press move.
- Down `ACTION_UP` after opening is consumed.
- Focus changes during the hold do not cancel it. Back, another non-repeat key, panel opening, lifecycle STOP, or disposing the root cancels it.
- When App Library or a right panel is already open/closing, the tracker is disabled.
- The Dock's optional lift is at most 22 dp over 480 ms and is fully covered by the App Library slide-up; reduced motion removes it.

Back priority is: closing overlay (consume/ignore) → right panel (close/return toolbar focus) → App Library (close/return Dock Library focus) → root (consume, no-op). Root Back must not accidentally finish this launcher mock.

## 6. Persistence

Use **Preferences DataStore**, not a database and not platform wallpaper APIs.

`data/DataStoreLauncherPreferencesStore.kt`:

- Context extension: `private val Context.launcherDataStore by preferencesDataStore(name = "launcher_preferences")`.
- `selected_wallpaper_id`: `stringPreferencesKey`, default `spectrum`.
- `enabled_widget_ids_ordered`: `stringPreferencesKey`, default empty string.

The ordered widget value is a comma-separated list of `WidgetId.storageKey`. The fixed enum keys contain no commas. Decode by splitting, mapping known IDs, removing unknown values and duplicates, and preserving decoded order. Encode from the validated enum list. This deliberately avoids `stringSetPreferencesKey`, which does not preserve insertion order.

`data/LauncherPreferencesStore.kt` exposes:

```kotlin
interface LauncherPreferencesStore {
  suspend fun read(): LauncherPreferences
  suspend fun setWallpaper(id: WallpaperId)
  suspend fun setEnabledWidgets(ids: List<WidgetId>)
}
```

Read once during ViewModel initialization, then use ViewModel state as the single session owner with write-through saves. Multiple launcher processes and external preference edits are not supported. On read/corruption/type failure, log and fall back to Spectrum/no widgets rather than crash. Unknown wallpaper IDs fall back to Spectrum. Never clear all preferences because one value is unknown.

DataStore may be included in Android Auto Backup using the existing backup rules. No wallpaper image, artwork, clock value, focus node, or toast is persisted.

## 7. Compose structure and source layout

### 7.1 Component tree

```text
MainActivity
└── SpeedTvTheme
    └── LauncherScreen(viewModel)                    // state/effect collection
        └── LauncherContent(state, onAction)         // stateless, previewable
            ├── WallpaperLayer(wallpaper)
            ├── HomeLayer(enabled = overlay == None)
            │   └── ContentShell
            │       └── Column
            │           ├── LauncherToolbar
            │           │   ├── SpeedTvWordmark
            │           │   ├── TopTab × 2
            │           │   ├── SystemTime
            │           │   ├── ToolbarButton × 4
            │           │   └── WifiStatusGlyph
            │           ├── MainContentViewport
            │           │   ├── HomeContent
            │           │   │   ├── InputsSection
            │           │   │   │   ├── SectionHeading
            │           │   │   │   └── InputCard × 2
            │           │   │   └── WidgetsSection? 
            │           │   │       ├── SectionHeading
            │           │   │       └── WidgetGridLayout
            │           │   │           └── WidgetCard × enabled count
            │           │   └── ContinueWatchingContent
            │           │       ├── SectionHeading
            │           │       └── MediaCard × 4
            │           └── LauncherDock
            │               ├── DockAppTile × 6
            │               └── DockLibraryTile
            ├── OverlayHost
            │   ├── AppLibraryScreen?
            │   │   ├── AppLibraryHeader / Close
            │   │   └── AppLibraryGrid / LibraryAppTile × 19
            │   ├── ModalBackdrop?
            │   ├── WallpaperPanel?
            │   │   └── WallpaperChoice × 6
            │   └── WidgetPanel?
            │       └── WidgetChoiceRow × 12
            └── LauncherToastHost
```

`?` denotes conditional composition. `OverlayHost` owns enter/exit transitions and an `isFocusBlocked` flag. It keeps the outgoing overlay composed until exit completes, ignores input during exit, then sends `OverlayExitFinished(returnFocus)`. Underlying focus cannot be restored before that callback.

### 7.2 Required package/file layout

Replace the template implementation under `android-tv/app/src/main/kotlin/com/speedtv/launcher/` with this structure. Small related composables may share a file; public/class names and package ownership should remain as listed.

```text
com/speedtv/launcher/
├── MainActivity.kt
├── clock/
│   └── LauncherClock.kt                 # LauncherClock, SystemLauncherClock, snapshots
├── data/
│   ├── LauncherModels.kt
│   ├── LauncherCatalog.kt               # all local apps/art/widget/wallpaper records
│   ├── LauncherPreferencesStore.kt
│   └── DataStoreLauncherPreferencesStore.kt
└── ui/
    ├── LauncherScreen.kt                # stateful route + stateless LauncherContent
    ├── LauncherViewModel.kt
    ├── LauncherViewModelFactory.kt
    ├── LauncherState.kt
    ├── LauncherActions.kt
    ├── LauncherEffects.kt
    ├── components/
    │   ├── AppIcon.kt                   # local vectors and BrandMark rendering
    │   ├── ContentShell.kt
    │   ├── DottedFocus.kt
    │   ├── LauncherCards.kt             # InputCard, MediaCard, SectionHeading
    │   └── LauncherToast.kt
    ├── dock/
    │   └── LauncherDock.kt
    ├── focus/
    │   ├── FocusId.kt
    │   ├── LauncherFocus.kt             # controller + launcherFocus modifier
    │   ├── LauncherFocusNavigator.kt
    │   └── HoldDownTracker.kt
    ├── home/
    │   ├── HomeContent.kt
    │   ├── InputsSection.kt
    │   ├── ContinueWatchingContent.kt
    │   └── widgets/
    │       ├── WidgetGridPlanner.kt
    │       ├── WidgetGridLayout.kt
    │       ├── WidgetCards.kt           # dispatcher + standard/mini card content
    │       └── WidgetGalleryCard.kt
    ├── library/
    │   └── AppLibraryScreen.kt
    ├── overlay/
    │   ├── OverlayHost.kt
    │   ├── ModalBackdrop.kt
    │   ├── WallpaperPanel.kt
    │   └── WidgetPanel.kt
    ├── theme/
    │   ├── Color.kt
    │   ├── Dimens.kt
    │   ├── Theme.kt
    │   └── Type.kt
    └── toolbar/
        └── LauncherToolbar.kt
```

The template `Navigation.kt`, `NavigationKeys.kt`, `ui/main/*`, and list-based `DataRepository.kt` are not part of this design. Navigation 3 is unnecessary for one scene with mutually exclusive overlays; do not create parallel Nav3 and ViewModel navigation sources.

### 7.3 Key composable signatures

```kotlin
@Composable
fun LauncherScreen(
  viewModel: LauncherViewModel,
  modifier: Modifier = Modifier,
)

@Composable
internal fun LauncherContent(
  state: LauncherUiState,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
)

@Composable
fun HomeContent(
  inputs: List<InputSource>,
  widgets: List<WidgetDefinition>,
  clock: ClockSnapshot?,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
)

@Composable
fun ContinueWatchingContent(
  items: List<MediaItem>,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
)

@Composable
fun WidgetGridLayout(
  placements: List<WidgetPlacement>,
  modifier: Modifier = Modifier,
  content: @Composable () -> Unit,
)

@Composable
fun LauncherDock(
  apps: List<LauncherApp>,
  expanded: Boolean,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
)

@Composable
fun WallpaperPanel(
  wallpapers: List<Wallpaper>,
  selectedId: WallpaperId,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
)

@Composable
fun WidgetPanel(
  definitions: List<WidgetDefinition>,
  enabledIds: List<WidgetId>,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
)
```

Use existing Compose Foundation/UI and Material 3 primitives. No TV Material dependency is required for v1; custom `focusable`, focus properties, key handlers, and semantics are deliberate because the dotted visual language and navigation are bespoke. Do not add Coil/Glide for bundled resources; `Image(painterResource(...))` is sufficient.

Add `androidx.datastore:datastore-preferences` to the version catalog/app dependencies. Keep the existing coroutine, lifecycle, Compose UI test, and AndroidX test dependencies. No JSON, network, media, or image-loading library is needed.

## 8. Android TV manifest and activity theme

`app/src/main/AndroidManifest.xml` must contain the equivalent of:

```xml
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
  <uses-feature
      android:name="android.software.leanback"
      android:required="true" />
  <uses-feature
      android:name="android.hardware.touchscreen"
      android:required="false" />

  <application
      android:allowBackup="true"
      android:banner="@drawable/speed_tv_banner"
      android:icon="@mipmap/ic_launcher"
      android:label="@string/app_name"
      android:supportsRtl="true"
      android:theme="@style/Theme.SpeedTV">
    <activity
        android:name=".MainActivity"
        android:exported="true"
        android:launchMode="singleTask"
        android:screenOrientation="landscape">
      <intent-filter>
        <action android:name="android.intent.action.MAIN" />
        <category android:name="android.intent.category.LAUNCHER" />
        <category android:name="android.intent.category.LEANBACK_LAUNCHER" />
      </intent-filter>
    </activity>
  </application>
</manifest>
```

Requirements and rationale:

- `LEANBACK_LAUNCHER` is mandatory; retaining regular `LAUNCHER` also makes debug launches straightforward.
- `android.software.leanback` is required because v1 intentionally targets TV only.
- Touchscreen is explicitly not required. Every action is available with D-pad/Center/Back.
- The application banner includes the Speed TV name; it is not a generic blank icon.
- Landscape is fixed. Do not add portrait layouts or orientation-dependent navigation.
- Do not add `android.intent.category.HOME` in v1; this avoids replacing the stock Home experience during testing.
- Do not add `INTERNET`, location, media, package-query, HDMI, or accessibility-service permissions.
- `Theme.SpeedTV` should extend a dark NoActionBar platform/Material theme, use `Graphite` as the window background, and request fullscreen/no title. Do not use the current light template theme.
- `MainActivity` may use edge-to-edge drawing; the Compose content still owns its 4% safe margins.

## 9. Asset plan

### 9.1 Wallpapers

The five existing mixed files are already 1920 × 1080. Copy/rename them losslessly into `app/src/main/res/drawable-nodpi/`:

| Prototype source | Android resource |
|---|---|
| `public/wallpapers/mixed-6.jpg` | `wallpaper_spectrum.jpg` |
| `public/wallpapers/mixed-5.jpg` | `wallpaper_quintet.jpg` |
| `public/wallpapers/mixed-4.jpg` | `wallpaper_quartet.jpg` |
| `public/wallpapers/mixed-3.jpg` | `wallpaper_triad.jpg` |
| `public/wallpapers/mixed-2.jpg` | `wallpaper_duo.jpg` |

Create separate 384 × 216 WebP thumbnails (`wallpaper_*_thumb.webp`, quality approximately 80) so the picker never decodes five full-HD bitmaps. Graphite has no bitmap; its thumbnail is a Compose `#111313` surface with `OFF`.

Only the selected full-HD wallpaper is decoded at once. Release/replace the previous painter when selection changes. `ContentScale.Crop`, alpha 0.96, approximately 1.015 scale, and 2 dp blur on API 31+ match the final treatment; apply the normal 28% black scrim over it. On older APIs omit blur. Wallpaper off shows Graphite without a wallpaper scrim.

### 9.2 Artwork and gallery

Copy/rename to `drawable-nodpi/`:

```text
dune-part-two.jpg   → media_dune_part_two.jpg
the-last-of-us.jpg  → media_the_last_of_us.jpg
the-batman.jpg      → media_the_batman.jpg
interstellar.jpg    → media_interstellar.jpg
hdmi-gaming.jpg     → input_hdmi_gaming.jpg
hdmi-sports.jpg     → input_hdmi_sports.jpg
```

Use center crop for all cards. The two 1280 × 853 input sources are cropped to 16:9 by the card, not stretched. Gallery reuses media resources; do not bundle duplicate gallery images. Artwork `contentDescription` is null because the parent card supplies the accessible label.

### 9.3 Icons, banner, and fonts

- Provide `res/drawable/ic_app_*.xml` vectors for generic app/input/toolbar glyphs. Provide simple local vector/text marks for Netflix, YouTube, Prime, Plex, Disney+, and Spotify in `AppIcon.kt` or matching vector resources. All icons render in a 72 dp app box; toolbar buttons are 56 dp.
- Use `ic_app_library`, `ic_search`, `ic_widgets`, `ic_wallpaper`, `ic_settings`, `ic_wifi`, `ic_close`, `ic_play`, `ic_gamepad`, and `ic_tv` consistently. Avoid the large Material Icons Extended dependency for a handful of glyphs.
- Supply `@drawable/speed_tv_banner` at **320 × 180 dp**, including a legible Speed TV wordmark and safe internal margins. A 640 × 360 px `drawable-xhdpi` export satisfies the logical size; optional density-specific exports may be added.
- Keep launcher mipmaps and create a matching red/graphite `S` mark. Do not use the Android template icon in the final v1 build.
- Bundle static Doto 700/800 and DM Sans 400/500/600/700 font files under `res/font/` if approved assets are available, plus their OFL texts under `app/src/main/assets/licenses/`. Until then use the specified system fallback families; the build and visual preview must never depend on Google Fonts network access.

All current artwork and trademarks remain placeholders from the private React mock and retain their original ownership notices.

## 10. Accessibility, performance, and resilience

- Every actionable composable has `Role.Button`, a concise label, and `onClick` semantics. Wallpaper choices expose selected state; widget rows expose `Add`/`Remove`; tabs expose selected state.
- Media labels include title, source, remaining time, and progress. Input labels include input and source. Decorative images/icons have null descriptions to avoid duplicate speech.
- Overlay roots set a pane title and trap keyboard/accessibility focus. On close, accessibility focus follows the restored D-pad focus target.
- Toast text exposes a polite live region but is never the only way to discover a persistent state change.
- Focus is visible by shape/dots/elevation, not color alone. Minimum toolbar target is 56 dp.
- Keep recompositions cheap: stable immutable lists, keys based on IDs, no allocations of bitmaps in layout, and no blur animation on every clock tick. Clock changes should skip unaffected cards where practical.
- Pause hold timers and animations on lifecycle STOP. Cancel ViewModel work through `viewModelScope`; cancel pointer/key hold tracking in `DisposeEffect`.
- If artwork is missing, use a graphite placeholder and keep the card focusable; never crash the whole launcher for a decorative asset.
- Respect zero animator scale/reduced motion. The UI remains fully usable without transitions.

## 11. Test strategy

### 11.1 Local unit tests

Use JUnit 4 and `kotlinx-coroutines-test`. Suggested files under `app/src/test/kotlin/com/speedtv/launcher/`:

| File | Required coverage |
|---|---|
| `ui/LauncherViewModelTest.kt` | Ready/default state, tabs, mutual overlay exclusion, open/close return focus, app/input/media/widget toasts, optimistic state, failed writes |
| `ui/focus/LauncherFocusNavigatorTest.kt` | Exact toolbar/Dock order, edge clamping, four media cards, seven-column library, hidden controls excluded, spatial scores |
| `ui/focus/HoldDownTrackerTest.kt` | 449 ms short hold, 450 ms open, repeats fire once, early key-up cancellation, STOP/overlay cancellation |
| `home/widgets/WidgetGridPlannerTest.kt` | All spans, gallery two-row occupancy, mini backfill, no overlap, deterministic order, empty/all-twelve layouts |
| `data/DataStoreLauncherPreferencesStoreTest.kt` | Defaults, round trip, order, duplicate/unknown sanitization, corrupt value fallback, wallpaper-off round trip |
| `clock/LauncherClockTest.kt` | Fixed epoch `HH:mm:ss`, second padding, Monday-first leading cells, month lengths/leap year, today marker, time-zone/locale determinism |

Use fake preference/clock implementations for ViewModel tests; DataStore instrumented tests may use a temporary context/file. Advance virtual time rather than sleeping.

### 11.2 Compose UI tests

Suggested files under `app/src/androidTest/kotlin/com/speedtv/launcher/`:

- `ui/LauncherScreenTest.kt`
  - Ready Home shows two Inputs, Dock, Spectrum, and no Widgets section.
  - HDMI 1 receives initial focus.
  - Continue Watching shows exactly four cards and no Inputs/Widgets.
  - Toolbar remote order and selected/focused semantics are correct.
  - Dock labels appear on Dock focus and collapse on content focus.
  - App Library contains nineteen tiles; Back restores Dock Library focus.
  - Search/Settings and mock activations produce the expected toast.
- `ui/WidgetPanelTest.kt`
  - Panel opens from toolbar, traps focus, and initial focus is Weather.
  - Add Weather updates Home immediately; Back restores Widgets toolbar focus.
  - Remove hides the widget; ordering matches add order.
  - Every definition can be enabled; focused cards auto-scroll into view.
  - Gallery width/height matches four columns × two 188 dp rows, including the 20 dp row gap, and has four images.
- `ui/WallpaperPanelTest.kt`
  - Initial focus follows selection, selecting a new wallpaper updates immediately, selected dot is separate from focus, Off works, Back restores Wallpaper toolbar focus.
- `ui/HoldDownNavigationTest.kt`
  - Short Down moves focus without opening; long Down opens once; Back collapses and restores focus.
- `ui/FocusTraversalTest.kt`
  - A scripted traversal reaches every enabled control without a trap, duplicate ring, focus behind a modal, or stale removed-widget target.
- `ManifestTvTest.kt`
  - Leanback feature/filter, banner resource, landscape orientation, touchscreen not required, and no `INTERNET` permission.

Use stable tags derived from `FocusId`, such as `focus/toolbar_widgets`, `focus/widget/widget-gallery`, and `focus/library/netflix`; do not locate core controls by pixel coordinate. Keep a small set of same-emulator screenshot goldens for Home, Continue Watching, expanded Dock, all-widgets grid, App Library, and each right panel. Cross-GPU pixel-perfect goldens are not a CI gate; semantic and bounds assertions are.

### 11.3 Emulator/device parity pass

Run at minimum:

1. Google TV/Android TV API 35 image at 1920 × 1080, remote controls only.
2. Android TV API 31 at 1080p to validate blur and font rendering.
3. A minSdk/API 23 TV-compatible image at 1280 × 720 to validate the dim-only fallback and smaller canvas.

Checklist:

- Cold launch, debug launcher icon/banner, landscape, no light-theme flash.
- D-pad/Center/Back only; no mouse. Test long Down with a real remote and `adb shell input keyevent --longpress KEYCODE_DPAD_DOWN`.
- All five wallpapers and Off; panel scrolling; light/dark artwork contrast; no focus ring clipping at screen/scroll edges.
- All twelve widgets enabled together, gallery occupancy, scroll performance, and one-second clock updates without visible layout jumps.
- Force-stop/relaunch preserves wallpaper/widget choices but resets navigation to Home/HDMI 1.
- Airplane mode produces identical content; there are no loading spinners or failed-network states.
- Default and 1.15× font scale; reduced-motion/animator scale zero; optional accessibility service focus pass.
- Compare captures against the React reference at the same aspect ratio, allowing native font rasterization differences.
- Inspect `adb shell dumpsys gfxinfo com.speedtv.launcher` during focus/scroll. Target responsive focus feedback within one frame where possible, no repeated multi-frame stalls, and no continuous background rendering while idle except the one-second clock update.

Expected verification commands from `android-tv/`:

```text
.\gradlew.bat testDebugUnitTest
.\gradlew.bat connectedDebugAndroidTest
```

## 12. Acceptance criteria

V1 is complete only when all of the following are true:

### Visual and layout

- [ ] Native Compose replaces the template screen; no browser/web view, TV bezel, or template greeting remains.
- [ ] The 1080p reference uses 5% side margins, 92% content width, eight widget columns, 18 dp horizontal gaps, 20 dp row gaps, and fixed 188 dp base rows.
- [ ] Standard widgets span two columns, minis one, and gallery four columns × two rows (396 dp tall), with a 2 × 2 internal photo collage.
- [ ] Inputs occupy the two-column left region with two 16:9 previews. Continue Watching uses the entire content row with exactly four 16:9 cards.
- [ ] Toolbar, main viewport, and fixed/reserved Dock match the vertical contract; expanded Dock does not resize the main viewport.
- [ ] Graphite/ivory/red colors, local artwork, Doto-like typography, and one dotted focus ring per focused element match the approved prototype direction.
- [ ] Wallpaper is full bleed and readable; Blank removes it. Right panels use the dim backdrop and API-gated blur.

### Interaction and navigation

- [ ] Initial launch focuses HDMI 1 on Home with no enabled widgets.
- [ ] Toolbar Left/Right order is Home, Continue Watching, Search, Widgets, Wallpaper, Settings; Wi-Fi/time/wordmark are skipped.
- [ ] Both tabs, all cards, Dock, panels, and App Library are fully operable using only D-pad, Center, and Back.
- [ ] Dock expands whenever one of its seven tiles is focused and collapses when focus leaves.
- [ ] Holding Down for 450 ms opens the full-screen nineteen-app library once; a short Down performs ordinary focus movement.
- [ ] Back closes App Library and restores Dock Library focus. Back closes a right panel and restores its invoking toolbar button.
- [ ] Focus never escapes into underlying content during an overlay or its closing transition, and removed/hidden controls never retain stale focus.
- [ ] Search, Settings, app, media, input, and widget activations show deterministic local mock feedback and perform no real external operation.

### Data and persistence

- [ ] Exactly twelve opt-in widget definitions and five mixed wallpapers plus Off are present in catalog order.
- [ ] No widgets are enabled by default. Adding appends; removing preserves remaining order; Home updates immediately.
- [ ] Wallpaper and ordered enabled-widget IDs survive force-stop/relaunch through DataStore. Unknown persisted values are safely ignored/defaulted.
- [ ] Clock/date/calendar widgets use local device time and update correctly; all other dynamic-looking data is fixed local content.
- [ ] The APK requests no network permission and behaves identically offline.

### TV integration and quality

- [ ] Manifest includes `LEANBACK_LAUNCHER`, a branded banner, touchscreen-not-required, TV/leanback feature declaration, exported main activity, and fixed landscape.
- [ ] Default-theme launch is dark, fullscreen, and has no action bar.
- [ ] Unit tests and Compose UI tests pass; the emulator parity checklist is recorded for at least one 1080p Google TV/Android TV image.
- [ ] No clipped primary labels/focus indicators, focus traps, wallpaper picker bitmap OOMs, or persistent jank occur with all widgets enabled.
- [ ] Reduced motion preserves clear focus and all functionality; API 23–30 gracefully omit blur.

## 13. Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| TV physical pixels differ from dp at `tvdpi` | A literal 1920 px screenshot and 1920 dp preview can disagree | Keep percentage geometry plus dp tokens; test both coordinate systems; never scale the whole UI from physical pixels |
| Variable spans/two-row gallery in Compose | Lazy grids can misplace cards or break focus | Use the pure planner + small custom `WidgetGridLayout`; share placement rectangles with focus tests |
| D-pad hold conflicts with normal Down repeat | Accidental library opening or missed short moves | Isolate/test `HoldDownTracker`, fire once at 450 ms, cancel on key-up/STOP/overlay, and verify on hardware |
| Focus restoration during exit animations | Focus falls behind a visible modal or gets lost | `OverlayHost` blocks focus until `OverlayExitFinished`; stable `FocusId` map and explicit fallbacks |
| `Modifier.blur` is unavailable/expensive on older TVs | Crash, no-op, or jank | Gate to API 31+, blur only while a right panel is open, use dim-only fallback, never blur App Library continuously |
| Full-HD wallpapers and picker thumbnails | Bitmap memory pressure/OOM | Decode one full wallpaper at a time and bundle 384 × 216 thumbnails in `drawable-nodpi` |
| Missing Doto/DM Sans font assets | Native output looks unlike the reference and network use may creep in | Use the documented offline Monospace/SansSerif fallback; bundle OFL fonts only as local resources when approved |
| Fixed-height cards with larger font scale | Clipped primary text/focus | Respect font scale, ellipsize secondary text, test 1.15×, auto-scroll focused controls |
| Ordered widget persistence | Sets silently reorder the board | Store a validated comma-separated ordered ID value and test add/remove/relaunch order |
| Trademarked app/media placeholders | Cannot be distributed as production branding | Keep assets private-mock only; replace with licensed artwork before any release |
| “Launcher” interpreted as default Home replacement | Test device Home behavior may be hijacked | V1 deliberately omits `HOME` category; default-home integration is a separate future project |
| Static widgets mistaken for live services | Product expectation mismatch | Keep offline behavior explicit in copy/toasts and do not add fake refresh/loading indicators |

## 14. Suggested implementation order

1. Replace template theme/manifest and import named local resources.
2. Add tokens, fonts/fallbacks, `LauncherCatalog`, models, and stateless static previews.
3. Add DataStore store, clock, ViewModel/actions/effects, and unit tests.
4. Implement focus IDs/controller, dotted modifier, toolbar, Home/Continue, and fixed Dock.
5. Implement planner/custom widget grid and all local widget content.
6. Add OverlayHost, App Library, right panels, Back/return-focus behavior, and hold-Down tracking.
7. Complete Compose UI tests, persistence restart tests, 1080p parity captures, and performance/accessibility checks.

This order keeps content and state testable before animation and focus complexity are introduced, while ensuring every later UI agent consumes the same contracts rather than creating independent local state.

## 15. Extensible runtime backbone (post-v1 integration seams)

**Role recommendation: yes, assign a senior Android architecture/runtime engineer—but to own a thin integration boundary, not to build a general plugin framework.** That engineer owns provider contracts, ordering/failure semantics, and adapter contract tests. The UI engineer consumes only repository-backed `LauncherUiState`; QA owns reusable provider contract suites and runs them against both fakes and future Android TV adapters. This should be a small design/implementation review alongside v1, not a reason to pause or rewrite the native UI.

### 15.1 Boundary and adoption rule

Keep the dependency direction:

```text
Android OS / TV APIs / future services
              ↓
runtime/data adapters + registry + cache
              ↓
runtime/domain models + provider contracts + repository
              ↓
LauncherViewModel → LauncherUiStateMapper → existing Compose UI
```

The existing pure v1 models (`MediaItem`, `InputSource`, `LauncherApp`, `WidgetDefinition`, and their IDs) are the initial domain shapes. When the runtime seam is implemented, move them unchanged to `runtime/domain/model/` and leave temporary `typealias` declarations in `data/LauncherModels.kt` so current UI imports keep compiling. Domain types must not contain `Context`, Compose objects, Android intents, or provider-specific channel/program rows. Resource-based artwork remains valid for local mocks; future URI artwork is mapped behind an `ArtworkRef` rather than persisted as a drawable ID.

**Introduce now, cheaply:** provider result/error types, the v1-used interfaces below, `LocalMock*` adapters over `LauncherCatalog`, a static `DefaultProviderRegistry`, `LauncherRepository`, constructor injection, dispatcher abstraction, and contract fakes. The ViewModel continues to render the same v1 `LauncherContent`, actions, focus behavior, and DataStore preferences. Mock adapters emit immediately and require no loading UI or new permissions.

**Defer until the corresponding product integration:** real Android TV adapters, `SearchProvider`/`RecommendationProvider`/`MediaSessionProvider` implementations, Hilt, Room, WorkManager, remote flags, dynamic plugins, generic middleware, and separate Gradle modules. Packages in the app module are sufficient for v1; split into `:runtime-domain` and `:runtime-data` only when a second real integration benefits from enforced boundaries.

### 15.2 Capability contracts

Place contracts in `com.speedtv.launcher.runtime.domain`. `ContentProvider` here means launcher content and must never be confused with `android.content.ContentProvider`; imports should use the fully qualified Android name if both are ever needed.

```kotlin
interface RuntimeProvider {
  val descriptor: ProviderDescriptor // stable id, priority, displayName
}

interface ContentProvider : RuntimeProvider {
  fun observeContinueWatching(): Flow<AsyncValue<List<MediaItem>>>
}

interface InputProvider : RuntimeProvider {
  fun observeInputs(): Flow<AsyncValue<List<InputSource>>>
  suspend fun selectInput(id: String): ActionResult
}

interface AppCatalog : RuntimeProvider {
  fun observeApps(): Flow<AsyncValue<List<LauncherApp>>>
}

interface AppLauncher {
  suspend fun launch(appId: String): ActionResult
}

interface WidgetDataProvider : RuntimeProvider {
  val supportedWidgets: Set<WidgetId>
  fun observeWidget(id: WidgetId): Flow<AsyncValue<WidgetData>>
}

// Define these contracts with their first use case, not as unused v1 implementations:
interface SearchProvider : RuntimeProvider {
  fun search(query: String): Flow<AsyncValue<List<SearchResult>>>
}

interface RecommendationProvider : RuntimeProvider {
  fun observeRecommendations(): Flow<AsyncValue<List<MediaItem>>>
}

interface MediaSessionProvider : RuntimeProvider {
  fun observeNowPlaying(): Flow<AsyncValue<NowPlaying?>>
  suspend fun dispatch(command: MediaCommand): ActionResult
}
```

Planned adapter mapping, without importing these APIs into domain or UI:

| Contract | V1 adapter in `runtime/data/local` | Later adapter in `runtime/data/androidtv` or `runtime/data/remote` |
|---|---|---|
| `ContentProvider` | `LocalMockContentProvider` | `TvProviderContentProvider` for channels/programs/Continue Watching |
| `InputProvider` | `LocalMockInputProvider` | `TvInputManagerInputProvider`; only expose selection when platform permission/hardware actually supports it |
| `AppCatalog` / `AppLauncher` | `LocalMockAppCatalog` / `LocalMockAppLauncher` (toast result) | `PackageManagerAppCatalog` / `PackageManagerAppLauncher`, filtering `LEANBACK_LAUNCHER` activities |
| `WidgetDataProvider` | `LocalMockWidgetDataProvider` + existing `SystemLauncherClock` | Separate weather, calendar, markets, news, AI, and photo/gallery adapters; one adapter may support several IDs |
| `SearchProvider` | No v1 implementation | Local app search first; federated/network search only as an approved feature |
| `RecommendationProvider` | No v1 implementation | TV recommendations or service-specific recommendations |
| `MediaSessionProvider` | No v1 implementation | User-authorized media-session/notification-listener integration |

`WidgetData` is a sealed domain payload for weather/calendar/markets/news/AI/photo/gallery data. Clock presentation stays local even if another provider supplies other widgets. Do not pass provider-specific JSON, cursors, `MediaController`, or `TvInputInfo` through `WidgetData` or `LauncherUiState`.

### 15.3 Registry, aggregation, and failures

`runtime/domain/ProviderRegistry.kt` exposes `fun <T : RuntimeProvider> providers(type: KClass<T>): List<T>`. `DefaultProviderRegistry` sorts registrations by ascending `priority`, then stable provider `id`; never depend on set/map iteration order. V1 registers only local mocks.

`runtime/data/AggregatingLauncherRepository.kt` implements `LauncherRepository` and follows these rules:

- Isolate each provider with `supervisorScope` and a per-provider `catch`/timeout boundary. One crash, cancellation, permission denial, or malformed row becomes that provider's `Failure`; it cannot cancel sibling flows or the ViewModel.
- Merge provider results in registry order. Preserve provider item order unless the domain supplies an explicit sort key. Deduplicate by stable domain ID, with the highest-priority provider winning and duplicates logged.
- Select one widget source per `WidgetId` by registry priority. Unsupported IDs produce an explicit unsupported failure, not an infinite loading state.
- On refresh failure, retain the last successful value and mark it stale. Never clear healthy sections because another provider failed.
- Keep mock fallback policy explicit in `RuntimeFeatureFlags`; fallback must not silently mix duplicate real/mock content.

Use one async contract in `runtime/domain/AsyncValue.kt`: `NotLoaded`, `Loading(previous)`, `Success(value, sourceId, updatedAt, isStale)`, and `Failure(error, previous)`. `ProviderError` has a stable reason (`UNAVAILABLE`, `PERMISSION_DENIED`, `TIMEOUT`, `OFFLINE`, `MALFORMED_DATA`, `UNKNOWN`) and a safe diagnostic, never credentials or private query text. `ActionResult` is `Success` or `Failure(ProviderError)` for launches/input/media commands.

`LauncherViewModel` observes `LauncherRepository`; `runtime/LauncherUiStateMapper.kt` maps domain/async values into the existing section-based `LauncherUiState`. V1's immediate mock `Success` maps to today's state unchanged. Later, a section with previous data keeps rendering it with stale/error metadata; initial loading affects only that section, and an empty/failed optional section is hidden or shows a lightweight retry action. Do not introduce a whole-launcher spinner or raw exception text.

Add small use cases such as `LaunchApp`, `SelectInput`, and `RefreshContinueWatching` only when those real actions exist. V1 should not accumulate one-method wrappers around every mock call.

### 15.4 Execution, configuration, privacy, and storage

- `runtime/data/RuntimeDispatchers.kt` exposes `io`, `default`, and `main` through an interface. Adapters move blocking cursor/package/file work to `io` with `flowOn`; mapping uses `default` only when measured necessary; ViewModel state updates remain on Main. Never use `GlobalScope`; registry aggregation uses a supervisor tied to ViewModel/lifecycle scope.
- Use manual constructor injection through `RuntimeGraph`/`RuntimeModule` and `LauncherViewModelFactory` in v1. Hilt is optional later, not a prerequisite for testability.
- `RuntimeFeatureFlags` is a local immutable configuration with mock-first defaults. `CapabilityDiscovery` checks SDK level, `PackageManager` features, component availability, permissions, and user grants before registering a real adapter. UI never performs these checks and never treats flag-enabled as permission-granted.
- V1 keeps **no `INTERNET` permission** and no broad package visibility. A later app catalog should prefer targeted `<queries>`/known package intents. `QUERY_ALL_PACKAGES` requires a separately approved core-launcher justification and store-policy/privacy review; it is not the default migration step.
- TV listings, input switching, media sessions, photos, location-aware weather, and AI each require API-specific permission and privacy review. Media-session access must be an explicit user grant; photos use bundled assets until media permission/consent exists; AI/search queries and precise location must never be logged or uploaded by the runtime backbone itself. Unsupported privileged HDMI controls remain mock/unavailable rather than falsely reporting success.
- DataStore remains the source for wallpaper and enabled-widget choices. Add only an in-memory `RuntimeCache` now if needed by adapters. Later persistent provider snapshots belong behind `RuntimeCache` in Room, keyed by provider/content ID with `fetchedAt`/TTL and stale metadata; do not add Room to v1. Cached provider data is separate from user preferences and must be clearable without resetting those preferences.

### 15.5 Contract tests and migration

QA and the runtime engineer share reusable tests in `runtime/testing/`:

- `ProviderContractTest` verifies stable IDs/order, immediate or explicit loading states, cancellation, malformed-data handling, no emission after scope cancellation, and permission/unavailable failures without uncaught exceptions.
- `FakeContentProvider`, `FakeInputProvider`, `FakeAppCatalog`, `FakeAppLauncher`, and `FakeWidgetDataProvider` provide controllable success/delay/error/stale sequences. `FakeProviderRegistry` and test dispatchers make aggregation deterministic.
- Registry/repository tests prove one failing provider does not affect siblings, priority/deduplication is stable, stale data survives refresh failure, and unsupported capabilities terminate explicitly.
- Every future Android TV adapter runs the same contract suite on a TV emulator plus adapter-specific permission/API tests. Existing Compose tests remain unchanged and use local mocks.

Migrate in independently shippable phases:

1. **V1 seam:** add contracts/registry/repository around `LauncherCatalog`; keep only mock adapters and all current acceptance tests green.
2. **Local Android integration:** add PackageManager app catalog/launching behind flags and targeted visibility; then add TvProvider/TvInput/media capabilities individually with emulator-specific permission handling and mock fallback.
3. **Stateful services:** add approved weather/markets/news/photo or AI adapters with caching, explicit consent, stale/error UI, and privacy review; keep calendar/clock local.
4. **Optional expansion:** add search/recommendations and split Gradle modules or introduce Hilt/Room only when real multiplicity justifies them. No dynamic third-party provider loading is implied by these interfaces.

This gives later Android TV integrations stable seams while keeping v1's offline mock path small, deterministic, and fully functional.
