import { SearchIcon, SettingsIcon } from './icons.jsx';
import { asset } from '../assets.js';
import { useClock } from '../hooks/useClock.js';

// TopBar - the launcher's top bar: the STATION wordmark, the enabled plugin
// tab(s), the two named entries Search and Settings, the non-focusable network
// status, and the clock.
//
// Props (all optional - the defaults are what 01-home draws)
//   wordmark  the brand wordmark text, 'Station'
//   divider   true keeps the design system's hairline divider after the brand
//             (only 09-plugin-on draws it, to set the plugin tab apart)
//   tabs      [{ label, pill, active }] - one plugin tab (09-plugin-on); `pill` is
//             a spec-tag annotation such as 'Plugin tab'
//   search    { active } - the accent dot under Search marks it as the open entry
//   settings  { active } - same shape, for Settings
//   net       { online } - false draws the red dot and 'Offline'
//   clock     'HH:MM'. A fixture pins it because a still frame is the spec;
//             leave it out and the bar follows the wall clock (useClock.js).
//
// The clock's dot-matrix colon is design-system markup (`.dcolon`), which is why
// the clock is not written as one text node.
export function TopBar({
  wordmark = 'Station',
  divider = false,
  tabs = [],
  search = {},
  settings = {},
  net = { online: true },
  clock,
}) {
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
              {tab.pill ? <span className="spec-tag">{tab.pill}</span> : null}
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
  const [hours, minutes] = time.split(':');
  return (
    <span className="tv-clock dot-txt">{hours}<span className="dcolon"><i /><i /></span>{minutes}</span>
  );
}

function LiveClock() {
  const { time } = useClock();
  return <Clock time={time} />;
}
