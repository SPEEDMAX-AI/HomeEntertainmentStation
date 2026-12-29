# Nova — Android TV launcher concept

A design-only, interactive mock for a fast, app-first Android TV launcher. This is a React + Vite web prototype, not the Android implementation.

## Run

```sh
npm install
npm run dev
```

Create a production build with `npm run build`.

## Preview controls

- **Arrow keys:** move focus spatially between apps and content.
- **Enter / Space:** simulate opening or resuming the focused item.
- **Mouse / touch:** select tiles directly.

## Design direction

- Minimal graphite surfaces with Nothing-inspired dotted display type and red focus accents.
- A stable app Dock beside HDMI 1 and HDMI 2 input-preview widgets.
- An expandable, remote-navigable app library with Back / Escape support.
- An optional Continue Watching row and compact all-apps preview.
- A physical 16:9 TV frame with a Fullscreen toggle.
- Clear focus using scale, elevation, an outline, and a small indicator—not color alone.
- No promotional hero, autoplay, carousel, or real-time background blur.
- Responsive browser layout for previewing the concept; final Android dimensions will use TV density and overscan guidelines.

## Artwork

The placeholder movie and TV artwork was downloaded from TMDB's image CDN and is stored locally in `public/artwork`. It is used only to make this private design mock realistic. All referenced titles and app brands belong to their respective owners; this concept is not affiliated with or endorsed by them.

Google Fonts supplies DM Sans, with local system-font fallbacks.
