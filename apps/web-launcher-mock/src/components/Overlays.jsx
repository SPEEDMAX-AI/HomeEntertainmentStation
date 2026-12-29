import { X } from 'lucide-react';
import { drawerApps, wallpapers, widgetOptions } from '../data/launcher.js';
import { DrawerApp } from './LauncherCards.jsx';

export function Backdrop({ onClick }) {
  return <div className="wallpaper-backdrop" aria-hidden="true" onClick={onClick} />;
}

export function AppLibrary({ closing, activeId, onActivate, onOpen, onClose }) {
  return (
    <section className={`app-drawer ${closing ? 'is-closing' : ''}`} role="region" aria-labelledby="drawer-title">
      <div className="drawer-header content-shell">
        <div>
          <span className="drawer-eyebrow">App library</span>
          <h2 id="drawer-title">All apps <span>{drawerApps.length}</span></h2>
        </div>
        <button
          className={`drawer-close nav-item ${activeId === 'drawer-close' ? 'is-active' : ''}`}
          data-nav="drawer-close"
          tabIndex={activeId === 'drawer-close' ? 0 : -1}
          aria-label="Close app library"
          onClick={onClose}
        >
          <X size={20} /> <span>Close</span>
        </button>
      </div>
      <div className="drawer-grid content-shell">
        {drawerApps.map((item, index) => (
          <DrawerApp key={item.id} item={item} index={index} activeId={activeId} onActivate={onActivate} onOpen={onOpen} />
        ))}
      </div>
      <div className="drawer-footer content-shell"><kbd>esc</kbd> Back to Home</div>
    </section>
  );
}

export function WallpaperPanel({ activeId, index, onActivate, onChoose, onClose }) {
  return (
    <aside className="wallpaper-panel" role="dialog" aria-modal="true" aria-labelledby="wallpaper-title">
      <div className="wallpaper-panel-header">
        <div>
          <span className="wallpaper-eyebrow">Personalize</span>
          <h2 id="wallpaper-title">Wallpaper</h2>
        </div>
        <button type="button" className="wallpaper-close" aria-label="Close wallpaper selector" onClick={onClose}>
          <X size={20} />
        </button>
      </div>
      <div className="wallpaper-options">
        {wallpapers.map((item, optionIndex) => (
          <button
            type="button"
            key={item.id}
            className={`wallpaper-option nav-item ${activeId === `wallpaper-${item.id}` ? 'is-active' : ''} ${index === optionIndex ? 'is-selected' : ''}`}
            data-nav={`wallpaper-${item.id}`}
            tabIndex={activeId === `wallpaper-${item.id}` ? 0 : -1}
            aria-pressed={index === optionIndex}
            onFocus={() => onActivate(`wallpaper-${item.id}`)}
            onClick={() => onChoose(optionIndex)}
          >
            <span className={`wallpaper-thumb ${item.image ? '' : 'is-blank'}`} style={item.image ? { backgroundImage: `url(${item.image})` } : undefined}>
              {!item.image && <span>OFF</span>}
            </span>
            <span className="wallpaper-option-name">{item.name}</span>
            <span className="wallpaper-selected-dot" aria-hidden="true" />
          </button>
        ))}
      </div>
      <div className="wallpaper-panel-footer"><kbd>↑</kbd><kbd>↓</kbd> Choose <kbd>esc</kbd> Back</div>
    </aside>
  );
}

export function WidgetPanel({ activeId, enabledWidgets, onActivate, onToggle, onClose }) {
  return (
    <aside className="wallpaper-panel widget-panel" role="dialog" aria-modal="true" aria-labelledby="widget-panel-title">
      <div className="wallpaper-panel-header">
        <div>
          <span className="wallpaper-eyebrow">Home screen</span>
          <h2 id="widget-panel-title">Widgets</h2>
        </div>
        <button type="button" className="wallpaper-close" aria-label="Close widget picker" onClick={onClose}>
          <X size={20} />
        </button>
      </div>
      <div className="widget-choice-list">
        {widgetOptions.map((item) => {
          const added = enabledWidgets.includes(item.id);
          const navId = `widget-choice-${item.id}`;
          return (
            <button
              type="button"
              key={item.id}
              className={`widget-choice nav-item ${activeId === navId ? 'is-active' : ''} ${added ? 'is-added' : ''}`}
              data-nav={navId}
              tabIndex={activeId === navId ? 0 : -1}
              aria-pressed={added}
              onFocus={() => onActivate(navId)}
              onClick={() => onToggle(item.id)}
            >
              <span><strong>{item.name}</strong><small>{item.detail}</small></span>
              <em>{added ? 'Remove' : 'Add'}</em>
            </button>
          );
        })}
      </div>
      <div className="wallpaper-panel-footer"><kbd>↑</kbd><kbd>↓</kbd> Choose <kbd>enter</kbd> Add / remove <kbd>esc</kbd> Back</div>
    </aside>
  );
}
