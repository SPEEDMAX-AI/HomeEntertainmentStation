// SeasonTabs - the season selector of the series episode page (58).
//
// The manager's ruling (R5 #15 follow-up) is that the season selector is a strip
// of tabs, not a row of chips: switching season switches the page's list, which
// is what the launcher build's own tab strip does (`.tv-tabs` / `.tv-tab` in
// speed.css, the active one carrying the accent dot underneath - the skin
// `TopBar`'s plugin tabs and the build's `render_chip` draw). The markup is that
// strip's, so the two read as the same control.
//
// Props
//   seasons  [{ label, active }] - one tab per season, in order; `active` is the
//            season the episode list under it belongs to
//
// The strip is structure, not an item: the page's one focus ring sits on the
// episode row (API.md §8 A1), so no bracket or flag lives here. Its spacing and
// its control type are src/css/podcast.css `.pod-tabs`.
export function SeasonTabs({ seasons }) {
  return (
    <div className="tv-tabs pod-tabs">
      {(seasons ?? []).map((season) => (
        <span key={season.label} className={season.active ? 'tv-tab on' : 'tv-tab'}>
          {season.label}
          {season.active ? <span className="tab-dot" /> : null}
        </span>
      ))}
    </div>
  );
}
