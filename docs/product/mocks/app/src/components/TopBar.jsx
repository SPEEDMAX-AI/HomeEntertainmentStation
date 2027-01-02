import { SearchIcon, SettingsIcon } from './icons.jsx';
import { asset } from '../assets.js';
import { useClock } from '../hooks/useClock.js';

// TopBar - the launcher's top bar: the STATION wordmark, the enabled plugin
// tab(s), the two named entries Search and Settings, the non-focusable network
// status, and the clock.
//
// Props (all optional - the defaults are what 01-home draws)
//   wordmark      the brand wordmark text, 'Station'
//   brandDivider  keeps the design system's hairline divider after the brand. It
//                 separates the wordmark from a plugin tab, so it defaults to true
//                 only when the bar carries tabs: false for every bar with `tabs: []`
//   tabs          [{ label, specTag, active }] - one plugin tab (09-plugin-on);
//                 `specTag` is the light pill on the tab, e.g. 'Plugin tab'
//   search        { active } - the accent dot under Search marks it as the open entry
//   settings      { active } - same shape, for Settings
//   net           { online } - false draws the red dot and 'Offline'
//   clock         'HH:MM'. A fixture pins it because a still frame is the spec;
//                 leave it out and the bar follows the wall clock (useClock.js).
//
// The two named entries stay Search then Settings, in that order: that is the
// bar's contract, not a per-frame choice. The clock's dot-matrix colon is
// design-system markup (`.dcolon`), which is why the clock is not one text node.
export function TopBar({
  wordmark = 'Station',
  brandDivider,
  tabs = [],
  search = {},
  settings = {},
  net = { online: true },
  clock,
}) {
  const divider = brandDivider ?? tabs.length > 0;

  return (
    <header className="tv-top">
      <div className={divider ? 'tv-brand' : 'tv-brand plain'}>
        <img src={asset('assets/logo_avatar.png')} alt="" />
        <span className="wm dot-txt">{wordmark}</span>
      </div>
      {tabs.length ? (
        <div className="tv-tabs">
          {tabs.map((tab) => (
            <span key={tab.label} className={tab.active ? 'tv-tab dot-txt on' : 'tv-tab dot-txt'}>
              {tab.label}
              {tab.active ? <span className="tab-dot" /> : null}
              {tab.specTag ? <span className="spec-tag">{tab.specTag}</span> : null}
            </span>
          ))}
        </div>
      ) : null}
      <div className="tv-right">
        <span className={search.active ? 'tv-search on' : 'tv-search'}>
          <span className="tv-ic"><SearchIcon /></span>
          <span className="label">Search</span>
          {search.active ? <span className="tab-dot" /> : null}
        </span>
        <span className={settings.active ? 'tv-settings on' : 'tv-settings'}>
          <span className="tv-ic"><SettingsIcon /></span>
          <span className="label">Settings</span>
          {settings.active ? <span className="tab-dot" /> : null}
        </span>
        <span className="tv-net">
          <span className={net.online === false ? 'off-dot' : 'ok-dot'} />
          <span className="label">{net.online === false ? 'Offline' : 'Online'}</span>
        </span>
        {clock ? <Clock time={clock} /> : <LiveClock />}
      </div>
    </header>
  );
}

function Clock({ time }) {
  return <DotClock time={time} />;
}

function LiveClock() {
  const { time } = useClock();
  return <DotClock time={time} />;
}

// DotClock - the dot-matrix clock with the design system's two-dot colon
// (`.dcolon`). Exported because the lock screen draws the same clock in its own
// header: `<DotClock time="21:15" className="lock-clock dot-txt" />` (API §9).
// `time` is 'HH:MM'.
export function DotClock({ time, className = 'tv-clock dot-txt' }) {
  const [hours, minutes] = time.split(':');
  return (
    <span className={className}>{hours}<span className="dcolon"><i /><i /></span>{minutes}</span>
  );
}
