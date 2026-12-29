import { Image as ImageIcon, LayoutGrid, Search, Settings, Wifi } from 'lucide-react';

export function Toolbar({ activeId, activeTab, time, wallpaperOpen, widgetOpen, inert, onTab, onSearch, onWidgets, onWallpaper, onSettings }) {
  const button = (id, label, expanded, onClick, Icon) => (
    <button
      className={`system-button nav-item ${activeId === id ? 'is-active' : ''}`}
      data-nav={id}
      tabIndex={activeId === id ? 0 : -1}
      aria-label={label}
      aria-expanded={expanded}
      onClick={onClick}
    >
      <Icon size={28} strokeWidth={2} strokeDasharray="0.1 2.4" />
    </button>
  );

  return (
    <header className="topbar content-shell" inert={inert}>
      <div className="brand-area">
        <a className="wordmark" href="#" aria-label="Speed TV home" onClick={(event) => event.preventDefault()}>
          <span className="nova-mark">S</span>
          <span>Speed TV</span>
        </a>
        <span className="topbar-divider" />
        <nav className="top-tabs" aria-label="Launcher sections">
          {[['home', 'tab-home', 'Home'], ['watching', 'tab-watching', 'Continue Watching']].map(([tab, id, label]) => (
            <button
              type="button"
              key={tab}
              className={`top-tab nav-item ${activeTab === tab ? 'is-tab-selected' : ''} ${activeId === id ? 'is-active' : ''}`}
              data-nav={id}
              tabIndex={activeId === id ? 0 : -1}
              aria-current={activeTab === tab ? 'page' : undefined}
              onClick={() => onTab(tab)}
            >
              {label}
            </button>
          ))}
        </nav>
      </div>
      <div className="system-area">
        <span className="system-time">{time}</span>
        {button('system-search', 'Search apps', undefined, onSearch, Search)}
        {button('system-widgets', 'Add widgets', widgetOpen, onWidgets, LayoutGrid)}
        {button('system-wallpaper', 'Choose wallpaper', wallpaperOpen, onWallpaper, ImageIcon)}
        <Wifi className="wifi-icon" size={28} strokeWidth={2} strokeDasharray="0.1 2.4" aria-label="Wi-Fi connected" />
        {button('system-settings', 'Launcher settings', undefined, onSettings, Settings)}
      </div>
    </header>
  );
}
