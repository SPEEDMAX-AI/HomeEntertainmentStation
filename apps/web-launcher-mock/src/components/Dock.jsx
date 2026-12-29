import { Grid2X2 } from 'lucide-react';
import { favorites, viewAllItem } from '../data/launcher.js';
import { AppTile } from './LauncherCards.jsx';

export function Dock({ activeId, expanded, flying, inert, onActivate, onOpen, onHover }) {
  return (
    <section
      className={`dock-section content-shell ${expanded ? 'is-expanded' : ''} ${flying ? 'is-flying' : ''}`}
      aria-label="Application dock"
      inert={inert}
      onMouseEnter={() => onHover(true)}
      onMouseLeave={() => onHover(false)}
    >
      <div className="dock-shell">
        <div className="favorites-grid">
          {favorites.map((item) => (
            <AppTile key={item.id} item={item} activeId={activeId} onActivate={onActivate} onOpen={onOpen} />
          ))}
          <button
            className={`app-tile dock-library nav-item ${activeId === 'view-all' ? 'is-active' : ''}`}
            data-nav="view-all"
            tabIndex={activeId === 'view-all' ? 0 : -1}
            aria-label="Open app library"
            aria-haspopup="dialog"
            onClick={() => onOpen(viewAllItem)}
          >
            <span className="favorite-icon"><Grid2X2 size={30} strokeWidth={2} strokeDasharray="0.1 2.3" /></span>
            <span className="favorite-name">App library</span>
            <span className="focus-indicator" aria-hidden="true" />
          </button>
        </div>
      </div>
    </section>
  );
}
